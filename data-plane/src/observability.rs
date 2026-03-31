use opentelemetry::{global, KeyValue};
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::{runtime, trace, Resource};
use tracing::Level;
use tracing_opentelemetry::OpenTelemetryLayer;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::Layer;
use std::time::Duration;

use crate::config::AppConfig;

#[derive(Debug, Clone, Copy)]
pub enum TracingMode {
    Stdout,
    Otlp,
}

pub fn init_tracing(cfg: &AppConfig) -> Result<TracingMode, Box<dyn std::error::Error>> {
    let level = if cfg.app_env == "production" {
        Level::INFO
    } else {
        Level::DEBUG
    };

    let fmt_layer = tracing_subscriber::fmt::layer()
        .with_target(true)
        .with_thread_ids(true)
        .with_filter(LevelFilter::from_level(level));

    if let Some(endpoint) = &cfg.otel_exporter_otlp_endpoint {
        let tracer = opentelemetry_otlp::new_pipeline()
            .tracing()
            .with_exporter(
                opentelemetry_otlp::new_exporter()
                    .tonic()
                    .with_endpoint(endpoint.clone())
                    .with_timeout(Duration::from_millis(cfg.otel_export_timeout_ms)),
            )
            .with_trace_config(
                trace::config()
                    .with_sampler(trace::Sampler::TraceIdRatioBased(
                        cfg.otel_traces_sampler_ratio,
                    ))
                    .with_resource(Resource::new(vec![KeyValue::new(
                        "service.name",
                        cfg.otel_service_name.clone(),
                    )])),
            )
            .install_batch(runtime::Tokio)?;

        let otel_layer = OpenTelemetryLayer::new(tracer).with_filter(LevelFilter::from_level(level));

        tracing_subscriber::registry()
            .with(fmt_layer)
            .with(otel_layer)
            .init();

        return Ok(TracingMode::Otlp);
    }

    tracing_subscriber::registry().with(fmt_layer).init();
    Ok(TracingMode::Stdout)
}

pub fn shutdown_tracing() {
    global::shutdown_tracer_provider();
}
