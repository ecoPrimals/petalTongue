// SPDX-License-Identifier: AGPL-3.0-or-later
//! Web mode - HTTP server with SSE push
//!
//! Pure Rust! Dependencies: axum, tower-http (100% Pure Rust)
//!
//! **IPC / PT-06:** This mode does not start the JSON-RPC Unix socket server
//! ([`petal_tongue_ipc::UnixSocketServer`]). Live updates use HTTP SSE only, not
//! `callback_tx` push over UDS.

pub mod content_backend;
pub mod content_direct;
mod coord_handlers;
mod handlers;
pub mod scene_stream;
#[cfg(test)]
mod tests;
pub mod webgl_bridge;
pub mod ws_handler;
pub mod yggdrasil;

pub use handlers::{build_response, is_ipynb};

use crate::data_service::DataService;
use crate::error::AppError;
use coord_handlers::{
    coord_blurbs_handler, coord_depot_handler, coord_fragos_handler, coord_heads_handler,
    coord_topology_handler, coord_waves_handler,
};
use handlers::{
    compliance_handler, content_federation_handler, content_stats_handler, docroot_fallback,
    ecosystem_handler, events_sse_handler, gate_mesh_handler, health_handler, index_handler,
    live_topology_handler, liveness_handler, mesh_peers_handler, physical_topology_handler,
    primal_health_handler, titration_metrics_handler, primals_handler, pseudospore_bundles_handler,
    public_record_network_handler, public_record_timeline_handler, readiness_handler,
    snapshot_handler, sporeprint_handler, status_handler, topology_layers_handler, viz_handler,
};

use std::sync::Arc;

use axum::{Router, routing::{get, post}};
use tokio::sync::RwLock;
use tower_http::compression::CompressionLayer;
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;

/// Static assets directory for the web UI.
const WEB_STATIC_DIR: &str = "web/static";

/// Web server configuration for [`run`].
pub struct WebConfig<'a> {
    /// Bind address (`host:port`).
    pub bind: &'a str,
    /// Scenario JSON file to load (currently logged only).
    pub scenario: Option<String>,
    /// Static file document root for catch-all serving (`--docroot`).
    pub docroot: Option<String>,
    /// Content backend: `"filesystem"` or `"content-provider"` (capability-based).
    pub backend: &'a str,
    /// Number of tokio worker threads (wired to runtime in `main`).
    pub workers: usize,
    /// Hide code input cells when rendering `.ipynb` notebooks.
    pub strip_sources: bool,
    /// `Cache-Control: max-age=<n>` seconds for static assets.
    pub cache_ttl_secs: u64,
    /// Enable SPA mode: missing paths serve `index.html` instead of 404.
    pub spa: bool,
    /// Allowed CORS origins (empty = no CORS layer, `["*"]` = wildcard).
    pub allowed_origins: Vec<String>,
    /// Works only (`--static-only`): serve the docroot and a liveness answer,
    /// none of the API, depot, WebSocket or built-in page routes.
    pub static_only: bool,
    /// Follow symlinks that lead out of the docroot (`--follow-links`).
    pub follow_links: bool,
    /// Composition mount points: each entry maps a URL prefix to a static directory.
    /// Discovered via `PETALTONGUE_COMPOSITIONS` env (comma-separated `name=path` pairs)
    /// or by the `--composition` CLI flag.
    pub compositions: Vec<CompositionMount>,
}

/// A composition target mounted at a URL prefix.
///
/// Compositions are products that primals compose into (e.g., footPrint).
/// They serve static web bundles from Axum with SPA fallback.
pub struct CompositionMount {
    /// URL-safe name (e.g., "footprint"). Mounted at `/app/{name}/`.
    pub name: String,
    /// Filesystem path to the `dist/client/` (or equivalent) directory.
    pub path: std::path::PathBuf,
}

/// Start the web server with the given configuration and shared data service.
#[expect(
    clippy::too_many_lines,
    reason = "sequential router setup with all middleware layers"
)]
pub async fn run(cfg: WebConfig<'_>, data_service: Arc<DataService>) -> Result<(), AppError> {
    tracing::info!(
        bind = cfg.bind,
        scenario = ?cfg.scenario,
        docroot = ?cfg.docroot,
        backend = cfg.backend,
        workers = cfg.workers,
        strip_sources = cfg.strip_sources,
        cache_ttl_secs = cfg.cache_ttl_secs,
        spa = cfg.spa,
        allowed_origins = ?cfg.allowed_origins,
        "Starting web UI server (Pure Rust!)"
    );

    let addr: std::net::SocketAddr = cfg.bind.parse()?;

    let nb_config = Arc::new(crate::notebook_render::NotebookRenderConfig {
        strip_sources: cfg.strip_sources,
    });
    let cache_ttl = cfg.cache_ttl_secs;
    let spa = cfg.spa;
    let follow_links = cfg.follow_links;

    if cfg.static_only {
        return run_static_only(&cfg, addr, nb_config).await;
    }

    let mut app = Router::new()
        .route("/health", get(health_handler))
        .route("/health/liveness", get(liveness_handler))
        .route("/health/readiness", get(readiness_handler))
        .route("/api/status", get(status_handler))
        .route("/api/primals", get(primals_handler))
        .route("/api/snapshot", get(snapshot_handler))
        .route("/api/gate-mesh", get(gate_mesh_handler))
        .route("/api/ecosystem", get(ecosystem_handler))
        .route("/api/physical-topology", get(physical_topology_handler))
        .route("/api/mesh-peers", get(mesh_peers_handler))
        .route("/api/primal-health", get(primal_health_handler))
        .route("/api/titration", get(titration_metrics_handler))
        .route("/api/compliance", get(compliance_handler))
        .route("/api/sporeprint", get(sporeprint_handler))
        .route("/api/content/stats", get(content_stats_handler))
        .route("/api/content/federation", get(content_federation_handler))
        .route("/api/pseudospore/bundles", get(pseudospore_bundles_handler))
        .route("/api/topology-layers", get(topology_layers_handler))
        .route("/api/topology/live", get(live_topology_handler))
        .route("/api/public-record/network", get(public_record_network_handler))
        .route("/api/public-record/timeline", get(public_record_timeline_handler))
        .route("/api/coord/blurbs", get(coord_blurbs_handler))
        .route("/api/coord/waves", get(coord_waves_handler))
        .route("/api/coord/heads", get(coord_heads_handler))
        .route("/api/coord/fragos", get(coord_fragos_handler))
        .route("/api/coord/topology", get(coord_topology_handler))
        .route("/api/coord/depot", get(coord_depot_handler))
        .route("/api/events", get(events_sse_handler))
        .route("/viz/{slug}", get(viz_handler))
        // Compute API — physics_bridge math operations (CPU fallback + GPU when available)
        .route("/api/compute/status", get(handlers::compute::compute_status_handler))
        .route("/api/compute/stat", post(handlers::compute::compute_stat_handler))
        .route("/api/compute/tessellate", post(handlers::compute::compute_tessellate_handler))
        .route("/api/compute/project", post(handlers::compute::compute_project_handler))
        // nestgate.io Phase 2 — peptidoglycan depot + provenance routes
        .route("/depot/", get(handlers::peptidoglycan::depot_index_handler))
        .route("/depot/{arch}", get(handlers::peptidoglycan::depot_arch_handler))
        .route("/depot/{arch}/{name}", get(handlers::peptidoglycan::depot_binary_handler))
        .route("/provenance/", get(handlers::peptidoglycan::provenance_index_handler))
        .route("/provenance/{hash}", get(handlers::peptidoglycan::provenance_hash_handler))
        // nestgate.io Phase 3 — CAS content retrieval + federated provenance
        .route("/cas/{hash}", get(handlers::peptidoglycan::cas_content_handler))
        .route("/cas/{hash}/provenance", get(handlers::peptidoglycan::cas_provenance_handler))
        .nest_service("/static", ServeDir::new(WEB_STATIC_DIR));

    // Serve pseudoSpore bundles as downloadable files
    let pseudospore_dir = crate::web_mode::handlers::resolve_pseudospore_dir();
    if pseudospore_dir.is_dir() {
        tracing::info!(dir = ?pseudospore_dir, "Mounting /pseudospore/ bundle serving");
        app = app.nest_service("/pseudospore", ServeDir::new(&pseudospore_dir));
    }

    // WebSocket JSON-RPC bridge — enables footPrint composition wiring (`/ws` → petalTongue)
    let ws_runtime = {
        use petal_tongue_platform::EmbeddedRuntime;
        use petal_tongue_platform::config::{EmbedConfig, Platform};

        let config = EmbedConfig::new(Platform::Desktop);
        match EmbeddedRuntime::new(config) {
            Ok(mut rt) => {
                if let Err(e) = rt.start() {
                    tracing::warn!("WS bridge runtime start failed: {e} — /ws disabled");
                    None
                } else {
                    tracing::info!("WebSocket JSON-RPC bridge active at /ws");
                    Some(Arc::new(RwLock::new(rt)))
                }
            }
            Err(e) => {
                tracing::warn!("WS bridge runtime init failed: {e} — /ws disabled");
                None
            }
        }
    };

    if let Some(ws_state) = ws_runtime {
        let ws_router = Router::new()
            .route("/ws", get(ws_handler::ws_upgrade_handler))
            .with_state(ws_state);
        app = app.merge(ws_router);
    }

    // G19: WebGL scene streaming via WebSocket push
    let (scene_tx, _) = tokio::sync::broadcast::channel::<scene_stream::SceneFrame>(64);
    let scene_state = scene_stream::SceneStreamState {
        data_service: Arc::clone(&data_service),
        scene_tx,
    };
    let scene_ws_router = Router::new()
        .route("/ws/scene", get(scene_stream::scene_stream_handler))
        .with_state(scene_state);
    app = app.merge(scene_ws_router);

    for comp in &cfg.compositions {
        if comp.path.is_dir() {
            let prefix = format!("/app/{}", comp.name);
            let serve = ServeDir::new(&comp.path)
                .append_index_html_on_directories(true)
                .fallback(tower_http::services::ServeFile::new(
                    comp.path.join("index.html"),
                ));
            tracing::info!(
                name = %comp.name,
                path = %comp.path.display(),
                prefix = %prefix,
                "Mounting composition (SPA static serving)"
            );
            app = app.nest_service(&prefix, serve);
        } else {
            tracing::warn!(
                name = %comp.name,
                path = %comp.path.display(),
                "Composition path not found — skipping"
            );
        }
    }

    if cfg.backend == "content-provider" {
        let client = Arc::new(content_backend::ContentBackendClient::from_env().await);
        tracing::info!(
            endpoint = %client.endpoint,
            "Content backend active (capability: content.resolve)"
        );
        let index_client = Arc::clone(&client);
        app = app.route(
            "/",
            get(move || content_backend::content_index(Arc::clone(&index_client))),
        );
        let nb = Arc::clone(&nb_config);
        app = app.fallback(move |req: axum::extract::Request| {
            content_backend::content_fallback(req, Arc::clone(&client), Arc::clone(&nb), cache_ttl)
        });
    } else if cfg.backend == "content-direct" {
        let docroot = cfg.docroot.as_deref().unwrap_or("content");
        let content_dir = std::path::PathBuf::from(docroot);
        if !content_dir.is_dir() {
            return Err(AppError::WebConfig(format!(
                "content-direct backend requires a valid --docroot: {docroot}"
            )));
        }
        let state = Arc::new(content_direct::ContentDirectState::new(content_dir));
        tracing::info!(
            docroot,
            "Content-direct backend active (filesystem → DocumentNode pipeline)"
        );
        let index_state = Arc::clone(&state);
        let nav_state = Arc::clone(&state);
        let viz_list_state = Arc::clone(&state);
        app = app
            .route(
                "/",
                get(move || content_direct::content_direct_index(Arc::clone(&index_state))),
            )
            .route(
                "/api/nav",
                get(move || content_direct::content_direct_nav(Arc::clone(&nav_state))),
            )
            .route(
                "/api/viz",
                get(move || content_direct::content_direct_viz_list(Arc::clone(&viz_list_state))),
            );
        app = app.fallback(move |req: axum::extract::Request| {
            content_direct::content_direct_fallback(req, Arc::clone(&state), cache_ttl)
        });
    } else {
        // SPA + docroot: `/` is the composition index (FootPrint etc.), not the PT dashboard.
        if !(spa && cfg.docroot.is_some()) {
            app = app.route("/", get(index_handler));
        }
        if let Some(ref docroot) = cfg.docroot {
            let docroot_path = std::path::Path::new(docroot);
            if !docroot_path.is_dir() {
                return Err(AppError::WebConfig(format!(
                    "--docroot path does not exist or is not a directory: {docroot}"
                )));
            }
            tracing::info!(
                docroot,
                spa,
                "Serving static files from docroot (PT-1 catch-all)"
            );
            let docroot_owned = docroot.clone();
            let nb = Arc::clone(&nb_config);
            if spa {
                // Explicit `/` → docroot/index.html so composition owns the root.
                let index_file = docroot_path.join("index.html");
                app = app.route_service(
                    "/",
                    tower_http::services::ServeFile::new(index_file),
                );
            }
            app = app.fallback(move |req: axum::extract::Request| {
                docroot_fallback(
                    req,
                    docroot_owned,
                    Arc::clone(&nb),
                    cache_ttl,
                    spa,
                    follow_links,
                )
            });
        }
    }

    // ── Yggdrasil: host-based routing tree ──
    // Discover content branches from the workspace filesystem.
    // Each domain is a node in the identity tree.
    let workspace_root = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
    let tree = Arc::new(yggdrasil::Yggdrasil::discover(&workspace_root));
    for (host, branch) in &tree.branches {
        if branch.proxy.is_some() {
            tracing::info!(host, branch = %branch.name, "Yggdrasil branch (proxy)");
        } else {
            tracing::info!(host, branch = %branch.name, docroot = %branch.docroot.display(), "Yggdrasil branch");
        }
    }
    let tree_layer = tree;
    app = app.layer(axum::middleware::from_fn(move |req, next| {
        yggdrasil::yggdrasil_middleware(Arc::clone(&tree_layer), req, next)
    }));

    app = app
        .layer(CompressionLayer::new())
        .layer(axum::middleware::from_fn(security_headers_middleware))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(|req: &axum::http::Request<_>| {
                    tracing::info_span!(
                        "http",
                        method = %req.method(),
                        uri = %req.uri(),
                    )
                })
                .on_response(
                    |resp: &axum::http::Response<_>,
                     latency: std::time::Duration,
                     _span: &tracing::Span| {
                        #[expect(
                            clippy::cast_possible_truncation,
                            reason = "latency ms fits in u64"
                        )]
                        let latency_ms = latency.as_millis() as u64;
                        tracing::info!(status = resp.status().as_u16(), latency_ms, "response");
                    },
                ),
        );

    // Clone for the refresh loop before moving data_service into router state
    let refresh_service = Arc::clone(&data_service);

    let app = if cfg.allowed_origins.is_empty() {
        app.with_state(data_service)
    } else {
        let cors = build_cors_layer(&cfg.allowed_origins);
        tracing::info!(origins = ?cfg.allowed_origins, "CORS enabled");
        app.layer(cors).with_state(data_service)
    };

    tracing::info!("Web UI server listening on http://{}", addr);

    // Periodic DataService refresh — keeps SSE topology up to date even in web-only mode
    tokio::spawn(async move {
        let mut interval =
            tokio::time::interval(petal_tongue_core::constants::default_heartbeat_interval());
        loop {
            interval.tick().await;
            if let Err(e) = refresh_service.refresh().await {
                tracing::debug!("web mode periodic refresh: {e}");
            }
        }
    });

    let listener = tokio::net::TcpListener::bind(&addr).await?;

    // Gossip injection: announce web surface availability to the mesh
    let bind_str = cfg.bind.to_owned();
    tokio::spawn(async move {
        let gate = std::env::var("GATE_NAME").unwrap_or_else(|_| "unknown".to_owned());
        let entry = petal_tongue_core::gossip_injection::surface_web_live(&gate, &bind_str);
        if let Err(e) = petal_tongue_core::gossip_injection::inject_gossip(&entry).await {
            tracing::debug!("gossip inject (surface.web.live): {e}");
        }
    });
    axum::serve(listener, app)
        .with_graceful_shutdown(crate::signal::shutdown_signal())
        .await?;

    tracing::info!("Web server shut down gracefully");
    Ok(())
}

/// Works-only server (`--static-only`): the docroot and a liveness answer.
///
/// None of the API, depot, WebSocket or built-in page routes are mounted, so the
/// docroot owns every path, `/` and `/static/` included. This is the shape for a
/// public face: the data routes stay with the instance that runs behind the gate.
async fn run_static_only(
    cfg: &WebConfig<'_>,
    addr: std::net::SocketAddr,
    nb_config: Arc<crate::notebook_render::NotebookRenderConfig>,
) -> Result<(), AppError> {
    if cfg.backend != "filesystem" {
        return Err(AppError::WebConfig(format!(
            "--static-only serves files from the docroot; it does not go with the {} backend",
            cfg.backend
        )));
    }
    let Some(docroot) = cfg.docroot.clone() else {
        return Err(AppError::WebConfig(
            "--static-only needs a --docroot to serve".to_owned(),
        ));
    };
    if !std::path::Path::new(&docroot).is_dir() {
        return Err(AppError::WebConfig(format!(
            "--docroot path does not exist or is not a directory: {docroot}"
        )));
    }
    let (cache_ttl, spa, follow_links) = (cfg.cache_ttl_secs, cfg.spa, cfg.follow_links);
    tracing::info!(
        docroot = %docroot,
        spa,
        follow_links,
        "Works only: serving the docroot and nothing else"
    );

    let mut app = Router::new()
        .route("/health/liveness", get(liveness_handler))
        .fallback(move |req: axum::extract::Request| {
            docroot_fallback(req, docroot, nb_config, cache_ttl, spa, follow_links)
        })
        .layer(CompressionLayer::new())
        .layer(axum::middleware::from_fn(security_headers_middleware))
        .layer(TraceLayer::new_for_http());
    if !cfg.allowed_origins.is_empty() {
        app = app.layer(build_cors_layer(&cfg.allowed_origins));
    }

    tracing::info!("Web server (works only) listening on http://{}", addr);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(crate::signal::shutdown_signal())
        .await?;

    tracing::info!("Web server shut down gracefully");
    Ok(())
}

// ── Middleware ───────────────────────────────────────────────────────────

fn build_cors_layer(origins: &[String]) -> tower_http::cors::CorsLayer {
    use tower_http::cors::{AllowOrigin, CorsLayer};

    let cors = CorsLayer::new()
        .allow_methods([
            axum::http::Method::GET,
            axum::http::Method::POST,
            axum::http::Method::OPTIONS,
        ])
        .allow_headers([
            axum::http::header::CONTENT_TYPE,
            axum::http::header::AUTHORIZATION,
        ]);

    if origins.len() == 1 && origins[0] == "*" {
        cors.allow_origin(AllowOrigin::any())
    } else {
        let parsed: Vec<axum::http::HeaderValue> =
            origins.iter().filter_map(|o| o.parse().ok()).collect();
        cors.allow_origin(parsed)
    }
}

/// Security response headers for GitHub Pages parity (S3 shadow run).
async fn security_headers_middleware(
    req: axum::http::Request<axum::body::Body>,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let mut resp = next.run(req).await;
    let headers = resp.headers_mut();
    headers.insert(
        axum::http::header::X_CONTENT_TYPE_OPTIONS,
        axum::http::HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        axum::http::header::X_FRAME_OPTIONS,
        axum::http::HeaderValue::from_static("DENY"),
    );
    headers.insert(
        axum::http::HeaderName::from_static("referrer-policy"),
        axum::http::HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    headers.insert(
        axum::http::HeaderName::from_static("permissions-policy"),
        axum::http::HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
    );
    resp
}
