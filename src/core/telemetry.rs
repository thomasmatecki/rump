//! Traces and CPU profiles, linked: spans go to an OTLP collector (e.g.
//! Tempo) and profiles to Pyroscope, each sample labelled with the id of
//! the span that was running. Grafana then shows, from a span, the profile
//! of the work done in it ("span profiles").
//!
//! Only with the `profiling` feature, and only for the server. Each half
//! is on when its endpoint is set:
//!
//! - `OTEL_EXPORTER_OTLP_ENDPOINT`, e.g. `http://localhost:4318`: spans,
//!   over OTLP/HTTP.
//! - `PYROSCOPE_SERVER_ADDRESS`, e.g. `http://localhost:4040`: profiles.
//!
//! `OTEL_SERVICE_NAME` names the service in both (default `rump-server`).
//! `OTEL_RESOURCE_ATTRIBUTES`, e.g. `commit=ce47337,run=20261122T1917Z`,
//! tags both: the spans' resource, and every profile sample as a label, so
//! runs can be told apart. A label name has its `.`s turned into `_`s.
//! `.devcontainer/compose.yaml` runs the stack that receives them.

use std::cell::RefCell;
use std::io;

use opentelemetry::KeyValue;
use opentelemetry::trace::{SpanRef, TraceContextExt, TracerProvider as _};
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::resource::{EnvResourceDetector, ResourceDetector};
use opentelemetry_sdk::trace::SdkTracerProvider;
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

/// Keeps the exporters running; dropping it flushes what they hold.
pub struct Telemetry {
    tracer: Option<SdkTracerProvider>,
    profiler: Option<PyroscopeAgent<PyroscopeAgentRunning>>,
}

impl Telemetry {
    /// Starts whichever exporters have an endpoint set, and returns them
    /// with the layers that feed them, for the caller to add to its
    /// subscriber. Without either endpoint, does nothing.
    pub fn start<S>() -> io::Result<(Self, Option<impl Layer<S>>)>
    where
        S: tracing::Subscriber + for<'a> LookupSpan<'a>,
    {
        let service = std::env::var("OTEL_SERVICE_NAME")
            .unwrap_or_else(|_| "rump-server".to_string());

        let tracer = match std::env::var_os("OTEL_EXPORTER_OTLP_ENDPOINT") {
            None => None,
            Some(_) => {
                let exporter = opentelemetry_otlp::SpanExporter::builder()
                    .with_http()
                    .build()
                    .map_err(io::Error::other)?;
                let resource =
                    Resource::builder().with_service_name(service.clone());
                Some(
                    SdkTracerProvider::builder()
                        .with_resource(resource.build())
                        .with_batch_exporter(exporter)
                        .build(),
                )
            }
        };

        let profiler = match std::env::var("PYROSCOPE_SERVER_ADDRESS") {
            Err(_) => None,
            Ok(url) => {
                let backend = pprof_backend(
                    PprofConfig {
                        sample_rate: SAMPLE_RATE,
                    },
                    BackendConfig::default(),
                );
                let tags = run_tags();
                let agent = PyroscopeAgentBuilder::new(
                    url,
                    &service,
                    SAMPLE_RATE,
                    "pyroscope-rs",
                    env!("CARGO_PKG_VERSION"),
                    backend,
                )
                .tags(tags.iter().map(|(k, v)| (&**k, &**v)).collect())
                .build()
                .and_then(PyroscopeAgent::start)
                .map_err(io::Error::other)?;
                Some(agent)
            }
        };

        let layer = tracer.as_ref().map(|provider| {
            let otel = tracing_opentelemetry::layer()
                .with_tracer(provider.tracer("rump"));
            let spans = profiler.as_ref().map(|agent| {
                let (add, remove) = agent.tag_wrapper();
                SpanProfiles {
                    add: Box::new(add),
                    remove: Box::new(remove),
                }
            });
            otel.and_then(spans)
        });
        Ok((Telemetry { tracer, profiler }, layer))
    }
}

impl Drop for Telemetry {
    fn drop(&mut self) {
        if let Some(provider) = self.tracer.take() {
            let _ = provider.shutdown();
        }
        if let Some(agent) = self.profiler.take()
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
    /// The OTel ids of the spans entered on this thread, innermost last,
    /// `None` for one that has none. Its samples carry the innermost id.
    static ENTERED: RefCell<Vec<Option<String>>> =
        const { RefCell::new(Vec::new()) };
}

/// Labels the profiler's samples with the span that's running, by thread:
/// a span's work moves between threads across `.await`s, but each poll
/// enters and exits it on the one thread that runs it. Must come after the
/// `tracing_opentelemetry` layer, which gives each span its OTel id.
struct SpanProfiles {
    add: Tagger,
    remove: Tagger,
}

impl<S> Layer<S> for SpanProfiles
where
    S: tracing::Subscriber + for<'a> LookupSpan<'a>,
{
    /// Marks the span as having a profile, once it has an OTel id.
    fn on_new_span(
        &self,
        _: &span::Attributes<'_>,
        id: &span::Id,
        _: Context<'_, S>,
    ) {
        with_otel_span(id, |span| {
            let span_id = span.span_context().span_id().to_string();
            span.set_attribute(KeyValue::new(PROFILE_ID, span_id));
        });
    }

    fn on_enter(&self, id: &span::Id, _: Context<'_, S>) {
        let span_id = with_otel_span(id, |span| {
            span.span_context().span_id().to_string()
        });
        ENTERED.with_borrow_mut(|entered| {
            if let Some(span_id) = &span_id {
                if let Some(outer) = innermost(entered) {
                    let _ = (self.remove)(SPAN_ID.into(), outer.clone());
                }
                let _ = (self.add)(SPAN_ID.into(), span_id.clone());
            }
            entered.push(span_id);
        });
    }

    fn on_exit(&self, _: &span::Id, _: Context<'_, S>) {
        ENTERED.with_borrow_mut(|entered| {
            let Some(Some(inner)) = entered.pop() else {
                return;
            };
            let _ = (self.remove)(SPAN_ID.into(), inner);
            if let Some(outer) = innermost(entered) {
                let _ = (self.add)(SPAN_ID.into(), outer.clone());
            }
        });
    }
}

/// The OTel id of the innermost span entered that has one.
fn innermost(entered: &[Option<String>]) -> Option<&String> {
    entered.iter().rev().find_map(Option::as_ref)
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
