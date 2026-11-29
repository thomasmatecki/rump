//! CPU profiles, sent to Pyroscope, with the `profiling` feature. Each
//! sample is labelled with the trace root that was running on its thread,
//! for Grafana's span profiles.

use std::cell::RefCell;
use std::io;

use opentelemetry::KeyValue;
use opentelemetry::trace::{SpanRef, TraceContextExt};
use opentelemetry_sdk::resource::{EnvResourceDetector, ResourceDetector};
use pyroscope::PyroscopeAgent;
use pyroscope::backend::{BackendConfig, PprofConfig, pprof_backend};
use pyroscope::pyroscope::{PyroscopeAgentBuilder, PyroscopeAgentRunning};
use tracing::span;
use tracing_subscriber::Layer;
use tracing_subscriber::layer::Context;
use tracing_subscriber::registry::LookupSpan;

/// Samples per second: Pyroscope's default.
const SAMPLE_RATE: u32 = 100;

/// The pprof label Pyroscope reads a sample's span from, and the span
/// attribute that tells Grafana the span has a profile.
const SPAN_ID: &str = "span_id";
const PROFILE_ID: &str = "pyroscope.profile.id";

/// Adds or removes a label on the calling thread's samples.
type Tagger =
    Box<dyn Fn(String, String) -> pyroscope::Result<()> + Send + Sync>;

/// The running profiler; dropping it stops it, flushing what it holds.
pub(super) struct Profiler(Option<PyroscopeAgent<PyroscopeAgentRunning>>);

impl Profiler {
    /// Starts profiling if `PYROSCOPE_SERVER_ADDRESS` is set, reporting as
    /// `service`.
    pub(super) fn start(service: &str) -> io::Result<Option<Self>> {
        let Ok(url) = std::env::var("PYROSCOPE_SERVER_ADDRESS") else {
            return Ok(None);
        };
        let backend = pprof_backend(
            PprofConfig {
                sample_rate: SAMPLE_RATE,
            },
            BackendConfig::default(),
        );
        let tags = run_tags();
        let agent = PyroscopeAgentBuilder::new(
            url,
            service,
            SAMPLE_RATE,
            "pyroscope-rs",
            env!("CARGO_PKG_VERSION"),
            backend,
        )
        .tags(tags.iter().map(|(k, v)| (&**k, &**v)).collect())
        .build()
        .and_then(PyroscopeAgent::start)
        .map_err(io::Error::other)?;
        Ok(Some(Self(Some(agent))))
    }

    /// The layer that labels samples with their trace root. Goes after the
    /// `tracing_opentelemetry` layer.
    pub(super) fn layer(&self) -> SpanProfiles {
        let agent = self.0.as_ref().expect("running until dropped");
        let (add, remove) = agent.tag_wrapper();
        SpanProfiles {
            add: Box::new(add),
            remove: Box::new(remove),
        }
    }
}

impl Drop for Profiler {
    fn drop(&mut self) {
        if let Some(agent) = self.0.take()
            && let Ok(agent) = agent.stop()
        {
            agent.shutdown();
        }
    }
}

/// `OTEL_RESOURCE_ATTRIBUTES`, as profile labels: Pyroscope's label names
/// can't have `.`s, which OTel's attribute names often do.
fn run_tags() -> Vec<(String, String)> {
    EnvResourceDetector::new()
        .detect()
        .iter()
        .map(|(key, value)| (key.as_str().replace('.', "_"), value.to_string()))
        .collect()
}

thread_local! {
    /// The OTel ids of the trace roots entered on this thread, innermost
    /// last. Its samples carry the innermost's.
    static ENTERED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Labels the profiler's samples with the root of the trace that's running,
/// by thread: a span's work moves between threads across `.await`s, but
/// each poll enters and exits it on the one thread that runs it. Must come
/// after the `tracing_opentelemetry` layer, which gives each span its OTel
/// id.
///
/// Only roots, a `request` or a `conn`, as in Grafana's own span profiles:
/// a root's profile covers the work of all its spans. Telling the profiler
/// a sample's span costs it a report, under a lock every thread shares, so
/// doing it on every span's enter and exit made the load run about 75%
/// slower. Most spans last microseconds anyway, far shorter than the 10 ms
/// between samples, so their own profiles were almost always empty.
pub(super) struct SpanProfiles {
    add: Tagger,
    remove: Tagger,
}

/// On a root span: the OTel id its samples are labelled with.
struct ProfiledRoot(String);

impl<S> Layer<S> for SpanProfiles
where
    S: tracing::Subscriber + for<'a> LookupSpan<'a>,
{
    /// Marks a root as having a profile, once it has an OTel id.
    fn on_new_span(
        &self,
        _: &span::Attributes<'_>,
        id: &span::Id,
        ctx: Context<'_, S>,
    ) {
        let Some(span) = ctx.span(id) else { return };
        if span.parent().is_some() {
            return;
        }
        let span_id = with_otel_span(id, |otel| {
            let span_id = otel.span_context().span_id().to_string();
            otel.set_attribute(KeyValue::new(PROFILE_ID, span_id.clone()));
            span_id
        });
        if let Some(span_id) = span_id {
            span.extensions_mut().insert(ProfiledRoot(span_id));
        }
    }

    fn on_enter(&self, id: &span::Id, ctx: Context<'_, S>) {
        let Some(span) = ctx.span(id) else { return };
        let extensions = span.extensions();
        let Some(ProfiledRoot(span_id)) = extensions.get() else {
            return;
        };
        ENTERED.with_borrow_mut(|entered| {
            if let Some(outer) = entered.last() {
                let _ = (self.remove)(SPAN_ID.into(), outer.clone());
            }
            let _ = (self.add)(SPAN_ID.into(), span_id.clone());
            entered.push(span_id.clone());
        });
    }

    fn on_exit(&self, id: &span::Id, ctx: Context<'_, S>) {
        let Some(span) = ctx.span(id) else { return };
        if span.extensions().get::<ProfiledRoot>().is_none() {
            return;
        }
        ENTERED.with_borrow_mut(|entered| {
            let Some(inner) = entered.pop() else { return };
            let _ = (self.remove)(SPAN_ID.into(), inner);
            if let Some(outer) = entered.last() {
                let _ = (self.add)(SPAN_ID.into(), outer.clone());
            }
        });
    }
}

/// Runs `f` on span `id`'s OTel span, if it has one.
fn with_otel_span<T>(
    id: &span::Id,
    f: impl FnOnce(SpanRef<'_>) -> T,
) -> Option<T> {
    let cx = tracing::dispatcher::get_default(|dispatch| {
        tracing_opentelemetry::get_otel_context(id, dispatch)
    })?;
    Some(f(cx.span()))
}
