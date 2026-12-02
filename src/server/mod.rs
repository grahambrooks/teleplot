//! HTTP server: the JSON API, Leptos SSR routes, and the embedded site assets.

mod api;
mod assets;
mod catalog;
mod traced;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use axum::Router;
use axum::extract::FromRef;
use axum::routing::{get, post};
use leptos::prelude::*;
use leptos_axum::{LeptosRoutes, generate_route_list};

pub use catalog::{AGENTS_DIR, Catalog, Entry, Source};

use crate::config::Config;
use crate::engine::Engine;
use crate::ui::{App, shell};

/// Name cargo-leptos gives the client bundle (`pkg/<name>.js`, `.wasm`, `.css`).
const OUTPUT_NAME: &str = "teleplot";

/// What the server works with.
pub struct Teleplot {
    pub catalog: Arc<Catalog>,
    /// `Err` explains why queries cannot run (e.g. no Elasticsearch configured);
    /// dashboards still list and render their layout.
    pub engine: Result<Engine, String>,
    /// Agents may edit the YAML dashboards in the dashboards directory.
    pub edit_dashboards: bool,
    /// Report each request to habit as a trace, when habit's endpoint is
    /// configured (see [`crate::telemetry`]). On by default; tests turn it
    /// off, since `~/.config/habit/client.toml` enables every process.
    pub telemetry: bool,
}

impl Teleplot {
    pub fn new(config: Result<Config, String>, dashboards: Option<PathBuf>) -> Self {
        let dir = dashboards
            .or_else(|| config.as_ref().ok().map(|c| c.dashboards.clone()))
            .unwrap_or_else(|| PathBuf::from("dashboards"));
        let edit_dashboards = config.as_ref().is_ok_and(|c| c.mcp.edit_dashboards);
        let engine = config.and_then(|c| Engine::new(&c));
        Teleplot {
            catalog: Catalog::load(dir),
            engine,
            edit_dashboards,
            telemetry: true,
        }
    }
}

#[derive(Clone)]
pub struct AppState {
    pub leptos: LeptosOptions,
    pub app: Arc<Teleplot>,
}

impl FromRef<AppState> for LeptosOptions {
    fn from_ref(state: &AppState) -> Self {
        state.leptos.clone()
    }
}

/// Builds the application router. Assets are served from the binary, so the
/// result needs no files on disk.
pub fn router(addr: SocketAddr, app: Arc<Teleplot>) -> Router {
    let leptos = LeptosOptions::builder()
        .output_name(OUTPUT_NAME)
        .site_root("target/site")
        .site_pkg_dir("pkg")
        .site_addr(addr)
        .build();
    let routes = generate_route_list(App);
    let mcp = mcp_service(addr, app.clone());
    let telemetry = app.telemetry;
    let state = AppState {
        leptos: leptos.clone(),
        app,
    };

    let router = Router::new()
        .nest_service("/mcp", mcp)
        .route("/api/dashboards", get(api::list))
        .route("/api/dashboards/{id}", get(api::dashboard))
        .route("/api/dashboards/{id}/data", post(api::data))
        .route(
            "/api/dashboards/{id}/panels/{panel}/inspect",
            post(api::inspect),
        )
        .route(
            "/api/dashboards/{id}/controls/{control}",
            post(api::control_values),
        )
        .route(
            "/api/dashboards/{id}/panels/{panel}/compare",
            post(api::compare),
        )
        .route("/api/dashboards/{id}/fields", get(api::fields))
        .route(
            "/api/dashboards/{id}/fields/{field}/values",
            post(api::field_values),
        )
        .leptos_routes(&state, routes, {
            let leptos = leptos.clone();
            move || shell(leptos.clone())
        });
    // Routed requests only: the asset fallback below is not traced.
    let router = if telemetry {
        router.route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            traced::traced,
        ))
    } else {
        router
    };
    router.fallback(assets::serve).with_state(state)
}

/// The MCP endpoint. Agents may save dashboards only while Teleplot is bound
/// to a loopback address; browsers from other origins are refused (rmcp also
/// accepts only loopback `Host` names), which blocks DNS-rebinding attacks.
fn mcp_service(
    addr: SocketAddr,
    app: Arc<Teleplot>,
) -> rmcp::transport::streamable_http_server::StreamableHttpService<
    crate::mcp::TeleplotMcp,
    rmcp::transport::streamable_http_server::session::local::LocalSessionManager,
> {
    use rmcp::transport::streamable_http_server::{
        StreamableHttpServerConfig, StreamableHttpService,
    };
    let writes = addr.ip().is_loopback();
    let base_url = format!("http://{addr}");
    let port = addr.port();
    let config = StreamableHttpServerConfig::default()
        .with_json_response(true)
        .with_allowed_origins([
            format!("http://{addr}"),
            format!("http://localhost:{port}"),
            format!("http://127.0.0.1:{port}"),
        ]);
    StreamableHttpService::new(
        move || {
            Ok(crate::mcp::TeleplotMcp::new(
                app.clone(),
                writes,
                base_url.clone(),
            ))
        },
        Default::default(),
        config,
    )
}

/// Whether this binary embeds the WASM client. Without it the UI renders but
/// never becomes interactive.
pub fn client_bundle_present() -> bool {
    assets::client_bundle_present(OUTPUT_NAME)
}

/// Serves until Ctrl-C.
pub async fn serve(addr: SocketAddr, app: Teleplot) -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind(addr).await?;
    serve_on(listener, app, async {
        let _ = tokio::signal::ctrl_c().await;
    })
    .await
}

/// Serves on a listener the caller bound, until `shutdown` completes. For
/// programs that embed Teleplot beside their own servers (habit does).
pub async fn serve_on(
    listener: tokio::net::TcpListener,
    app: Teleplot,
    shutdown: impl std::future::Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    let addr = listener.local_addr()?;
    if !client_bundle_present() {
        tracing::warn!(
            "client bundle not found; the UI will not be interactive. \
             Build it with `cargo leptos build` (or use `make dev`)"
        );
    }
    if let Err(problem) = &app.engine {
        tracing::warn!("queries will not run: {problem}");
    }
    let app = Arc::new(app);
    app.catalog.clone().watch();
    if addr.ip().is_loopback() {
        tracing::info!("MCP endpoint at http://{addr}/mcp (agents may save dashboards)");
    } else {
        tracing::info!(
            "MCP endpoint at http://{addr}/mcp is read-only: Teleplot is not bound to localhost"
        );
    }
    tracing::info!("Teleplot listening on http://{addr}");
    axum::serve(listener, router(addr, app))
        .with_graceful_shutdown(shutdown)
        .await
}
