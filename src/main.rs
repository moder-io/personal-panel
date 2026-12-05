mod config;
mod metrics;

use axum::{
    Json, Router,
    extract::{Request, State},
    http::{StatusCode, header},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use clap::Parser;
use config::{Config, Widget};
use metrics::Metrics;
use std::{error::Error, net::Ipv4Addr, path::PathBuf, sync::Arc};

#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Read settings from this JSON file.
    #[arg(long)]
    config: Option<PathBuf>,
    /// Local HTTP port.
    #[arg(long, default_value_t = 8765, value_parser = clap::value_parser!(u16).range(1..))]
    port: u16,
    /// Validate settings and exit.
    #[arg(long)]
    check_config: bool,
}

struct App {
    config: Config,
    metrics: Metrics,
    port: u16,
}

async fn local_only(State(app): State<Arc<App>>, request: Request, next: Next) -> Response {
    let host = request
        .headers()
        .get(header::HOST)
        .and_then(|value| value.to_str().ok());
    if host != Some(&format!("127.0.0.1:{}", app.port))
        && host != Some(&format!("localhost:{}", app.port))
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    for (name, value) in [
        ("cache-control", "no-store"),
        ("referrer-policy", "no-referrer"),
        ("x-content-type-options", "nosniff"),
        (
            "content-security-policy",
            "default-src 'self'; style-src 'self'; object-src 'none'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'",
        ),
    ] {
        headers.insert(name, axum::http::HeaderValue::from_static(value));
    }
    response
}

fn stylesheet(content: impl IntoResponse) -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "text/css; charset=utf-8")], content)
}

fn router(app: Arc<App>) -> Router {
    Router::new()
        .route(
            "/",
            get(|| async { Html(include_str!("../web/index.html")) }),
        )
        .route(
            "/style.css",
            get(|| async { stylesheet(include_str!("../web/style.css")) }),
        )
        .route(
            "/app.js",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
                    include_str!("../web/app.js"),
                )
            }),
        )
        .route(
            "/accent.css",
            get(|State(app): State<Arc<App>>| async move {
                stylesheet(format!(":root {{ --accent: {}; }}", app.config.accent))
            }),
        )
        .route(
            "/api/config",
            get(|State(app): State<Arc<App>>| async move { Json(&app.config).into_response() }),
        )
        .route(
            "/api/metrics",
            get(|State(app): State<Arc<App>>| async move {
                match tokio::task::spawn_blocking(move || app.metrics.snapshot(&app.config)).await {
                    Ok(snapshot) => Json(snapshot).into_response(),
                    Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
                }
            }),
        )
        .layer(middleware::from_fn_with_state(app.clone(), local_only))
        .with_state(app)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    let config = Config::load(args.config.as_deref())?;
    if args.check_config {
        println!("Configuration valid");
        return Ok(());
    }

    let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, args.port)).await?;
    let app = Arc::new(App {
        config,
        metrics: Metrics::default(),
        port: args.port,
    });
    if app.config.widgets.contains(&Widget::Cpu) {
        app.metrics.cpu();
    }
    println!("Personal Panel: http://{}", listener.local_addr()?);
    axum::serve(listener, router(app))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
