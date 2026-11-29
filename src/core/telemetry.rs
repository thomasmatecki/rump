//! Traces, and with the `profiling` feature CPU profiles, linked: spans go
//! to an OTLP collector (e.g. Tempo) and profiles to Pyroscope, each sample
//! labelled with the id of the root of the trace that was running: its
//! `request`, or its `conn` between requests. Grafana then shows, from that
//! root, the profile of the work done under it ("span profiles"). See
//! [`profiles`].
//!
//! With the `traces` feature (a default), and only for the server. Each half
//! is on when its endpoint is set:
//!
//! - `OTEL_EXPORTER_OTLP_ENDPOINT`, e.g. `http://localhost:4318`: spans,
//!   over OTLP/HTTP.
//! - `PYROSCOPE_SERVER_ADDRESS`, e.g. `http://localhost:4040`: profiles,
//!   with `profiling` only.
//!
//! `OTEL_SERVICE_NAME` names the service in both (default `rump-server`).
//! `OTEL_RESOURCE_ATTRIBUTES`, e.g. `commit=ce47337,run=20261122T1917Z`,
//! tags both: the spans' resource, and every profile sample as a label, so
//! runs can be told apart. A label name has its `.`s turned into `_`s.
//! `.devcontainer/compose.yaml` runs the stack that receives them.

#[cfg(feature = "profiling")]
mod profiles;

use std::io;

use opentelemetry::KeyValue;
use opentelemetry::trace::{SpanRef, TraceContextExt, TracerProvider as _};
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::trace::SdkTracerProvider;
use tracing::span;
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_subscriber::Layer;
use tracing_subscriber::layer::Context;
use tracing_subscriber::registry::LookupSpan;

/// Keeps the exporters running; dropping it flushes what they hold.
pub struct Telemetry {
    tracer: Option<SdkTracerProvider>,
    #[cfg(feature = "profiling")]
    profiler: Option<profiles::Profiler>,
}

impl Telemetry {
    /// Starts whichever exporters have an endpoint set, and returns them
    /// with the layers that feed them, for the caller to add to its
    /// subscriber. Without either endpoint, does nothing.
    ///
    /// Every span exported carries its `level`, and every root also
    /// `span_level`: `threshold`, the directives that chose which spans to
    /// export, so a trace says what it may be missing.
    pub fn start<S>(
        threshold: &str,
    ) -> io::Result<(Self, Option<impl Layer<S>>)>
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

        #[cfg(feature = "profiling")]
        let profiler = profiles::Profiler::start(&service)?;

        let layer = tracer.as_ref().map(|provider| {
            let otel = tracing_opentelemetry::layer()
                .with_tracer(provider.tracer("rump"))
                .with_level(true)
                .and_then(RootThreshold(threshold.to_string()));
            #[cfg(feature = "profiling")]
            let otel =
                otel.and_then(profiler.as_ref().map(profiles::Profiler::layer));
            otel
        });
        let telemetry = Telemetry {
            tracer,
            #[cfg(feature = "profiling")]
            profiler,
        };
        Ok((telemetry, layer))
    }

    /// Whether spans or profiles are going anywhere, and so whether
    /// `OTEL_RESOURCE_ATTRIBUTES` tags anything.
    fn is_exporting(&self) -> bool {
        self.tracer.is_some() || self.is_profiling()
    }

    fn is_profiling(&self) -> bool {
        #[cfg(feature = "profiling")]
        return self.profiler.is_some();
        #[cfg(not(feature = "profiling"))]
        false
    }

    /// Logs, once the logger is up, where spans and profiles go, and what
    /// tags them, to find this run by.
    pub fn log_started(&self) {
        let endpoint = |on: bool, var: &str| match on {
            true => std::env::var(var).unwrap_or_default(),
            false => "off".to_string(),
        };
        let spans =
            endpoint(self.tracer.is_some(), "OTEL_EXPORTER_OTLP_ENDPOINT");
        let profiles = if cfg!(feature = "profiling") {
            endpoint(self.is_profiling(), "PYROSCOPE_SERVER_ADDRESS")
        } else {
            "off (built without `profiling`)".to_string()
        };
        tracing::info!(spans, profiles, "telemetry");

        // Without an exporter, they tag nothing.
        if self.is_exporting()
            && let Ok(attributes) = std::env::var("OTEL_RESOURCE_ATTRIBUTES")
        {
            tracing::info!(%attributes, "resource attributes");
        }
    }
}

impl Drop for Telemetry {
    fn drop(&mut self) {
        if let Some(provider) = self.tracer.take() {
            let _ = provider.shutdown();
        }
        // The profiler stops when it drops, after this.
    }
}

/// Links `span`, the root of a new trace, to the span that's current: in
/// Grafana, the request's trace leads to its connection's.
pub fn link_to_current(span: &tracing::Span) {
    let current = tracing::Span::current().context();
    let current = current.span().span_context().clone();
    if current.is_valid() {
        span.add_link(current);
    }
}

/// The attribute on a root span with the directives spans were exported at.
const SPAN_LEVEL: &str = "span_level";

/// Sets [`SPAN_LEVEL`] on each root span, a `request` or a `conn`. Must
/// come after the `tracing_opentelemetry` layer, which makes the OTel span
/// it's set on.
struct RootThreshold(String);

impl<S> Layer<S> for RootThreshold
where
    S: tracing::Subscriber + for<'a> LookupSpan<'a>,
{
    fn on_new_span(
        &self,
        _: &span::Attributes<'_>,
        id: &span::Id,
        ctx: Context<'_, S>,
    ) {
        if ctx.span(id).is_some_and(|span| span.parent().is_none()) {
            with_otel_span(id, |otel| {
                otel.set_attribute(KeyValue::new(SPAN_LEVEL, self.0.clone()));
            });
        }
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
