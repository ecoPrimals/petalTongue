// SPDX-License-Identifier: AGPL-3.0-or-later
//! Yggdrasil — Host-based routing layer.
//!
//! Maps incoming `Host` headers to different content branches of the world tree.
//! Each domain is a branch (node) of Gaia's identity tree:
//!
//! ```text
//!                    ┌─ hud.primals.eco ──── Gaia's face (HUD dashboard)
//!                    ├─ signal.primals.eco ── Defense Observatory
//!                    ├─ detroit.primals.eco ─ Entity network graph
//!    nestgate.io ────┤─ primals.eco ───────── Portal to the Old Web
//!    (null core)     ├─ git.primals.eco ───── Sovereign forge (proxy)
//!                    ├─ sporeprint.primals.eco Science surface
//!                    └─ *.primals.eco ─────── Branch nodes
//! ```
//!
//! The NUCLEUS (nestgate.io) is the null core — the root of the tree.
//! All other domains are branches that serve different facets of identity.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

/// A branch of the Yggdrasil tree — one domain's content configuration.
#[derive(Debug, Clone)]
pub struct Branch {
    /// Display name for logging.
    pub name: String,
    /// Filesystem path to the static content root.
    pub docroot: PathBuf,
    /// Whether to serve as SPA (index.html fallback for missing paths).
    pub spa: bool,
    /// Optional proxy target (e.g., git.primals.eco → eastgate:3000).
    pub proxy: Option<String>,
}

/// The Yggdrasil tree — host-to-branch routing table.
#[derive(Debug, Clone)]
pub struct Yggdrasil {
    /// Map of hostname → branch configuration.
    pub branches: HashMap<String, Branch>,
    /// Default branch for unmatched hosts (the null core).
    pub default_branch: String,
}

impl Yggdrasil {
    /// Discover branches from the Gaia workspace filesystem.
    ///
    /// Looks for known content directories and wires them to their domains.
    pub fn discover(workspace_root: &std::path::Path) -> Self {
        let mut branches = HashMap::new();

        // ── The null core: nestgate.io → petaltongue's built-in HUD ──
        // (No docroot needed — falls through to the API/index handler)

        // ── signal.primals.eco → Sovereign Defense Observatory ──
        let signal_dir = workspace_root.join("signal").join("site").join("public");
        if signal_dir.is_dir() {
            branches.insert(
                "signal.primals.eco".to_string(),
                Branch {
                    name: "signal".to_string(),
                    docroot: signal_dir,
                    spa: false,
                    proxy: None,
                },
            );
        }

        // ── primals.eco → Portal to the Old Web (MySpace of old) ──
        let static_dir = workspace_root.join("static");
        if static_dir.is_dir() {
            branches.insert(
                "primals.eco".to_string(),
                Branch {
                    name: "portal".to_string(),
                    docroot: static_dir.clone(),
                    spa: false,
                    proxy: None,
                },
            );
            // www.primals.eco → same
            branches.insert(
                "www.primals.eco".to_string(),
                Branch {
                    name: "portal".to_string(),
                    docroot: static_dir,
                    spa: false,
                    proxy: None,
                },
            );
        }

        // ── hud.primals.eco → Gaia's face (the HUD/dashboard) ──
        // Same as nestgate.io — uses the built-in petaltongue HUD
        // (No separate docroot — falls through to API/index handler)

        // ── git.primals.eco → Forgejo proxy ──
        branches.insert(
            "git.primals.eco".to_string(),
            Branch {
                name: "forge".to_string(),
                docroot: PathBuf::new(),
                spa: false,
                proxy: Some("http://192.168.4.194:3000".to_string()),
            },
        );

        // ── nestgate.io → null core (default — built-in HUD) ──
        // Also hud.primals.eco, detroit.primals.eco, etc.
        // These all use the built-in petaltongue handler (no docroot override).

        Yggdrasil {
            branches,
            default_branch: "nestgate.io".to_string(),
        }
    }

    /// Look up the branch for a given Host header value.
    ///
    /// Strips port numbers (e.g., "primals.eco:8888" → "primals.eco").
    /// Returns `None` for hosts that should use the default handler.
    pub fn resolve(&self, host: &str) -> Option<&Branch> {
        let hostname = host.split(':').next().unwrap_or(host);
        self.branches.get(hostname)
    }
}

/// Axum middleware that intercepts requests with known Host headers
/// and serves content from the corresponding Yggdrasil branch docroot.
///
/// For hosts not in the tree (or hosts mapped to the null core),
/// the request passes through to the default petaltongue handler.
pub async fn yggdrasil_middleware(
    tree: Arc<Yggdrasil>,
    req: axum::http::Request<axum::body::Body>,
    next: axum::middleware::Next,
) -> axum::response::Response {
    use axum::response::IntoResponse;

    let host = req
        .headers()
        .get(axum::http::header::HOST)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();

    if let Some(branch) = tree.resolve(&host) {
        // Proxy branches — reverse proxy to another service
        if let Some(ref proxy_target) = branch.proxy {
            return proxy_request(proxy_target, req).await;
        }

        // Static content branches — serve from their docroot
        if branch.docroot.is_dir() {
            let uri_path = req.uri().path();

            // Serve index for root
            if uri_path == "/" || uri_path.is_empty() {
                let index = branch.docroot.join("index.html");
                if let Ok(bytes) = tokio::fs::read(&index).await {
                    return (
                        axum::http::StatusCode::OK,
                        [(axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8")],
                        bytes,
                    )
                        .into_response();
                }
                // Try home.html for primals.eco
                let home = branch.docroot.join("home.html");
                if let Ok(bytes) = tokio::fs::read(&home).await {
                    return (
                        axum::http::StatusCode::OK,
                        [(axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8")],
                        bytes,
                    )
                        .into_response();
                }
            }

            // Serve specific files
            let cleaned = uri_path.trim_start_matches('/');
            let safe: std::path::PathBuf = std::path::Path::new(cleaned)
                .components()
                .filter(|c| matches!(c, std::path::Component::Normal(_)))
                .collect();
            let file_path = branch.docroot.join(&safe);
            if file_path.is_file() {
                if let Ok(bytes) = tokio::fs::read(&file_path).await {
                    let mime = mime_from_ext(&file_path);
                    return (
                        axum::http::StatusCode::OK,
                        [(axum::http::header::CONTENT_TYPE, mime)],
                        bytes,
                    )
                        .into_response();
                }
            }

            // SPA fallback
            if branch.spa {
                let index = branch.docroot.join("index.html");
                if let Ok(bytes) = tokio::fs::read(&index).await {
                    return (
                        axum::http::StatusCode::OK,
                        [(axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8")],
                        bytes,
                    )
                        .into_response();
                }
            }

            // 404 for this branch
            let custom_404 = branch.docroot.join("404.html");
            if let Ok(bytes) = tokio::fs::read(&custom_404).await {
                return (
                    axum::http::StatusCode::NOT_FOUND,
                    [(axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8")],
                    bytes,
                )
                    .into_response();
            }

            return (axum::http::StatusCode::NOT_FOUND, "Not Found").into_response();
        }
    }

    // Default: pass through to the null core (petaltongue's built-in HUD)
    next.run(req).await
}

/// Reverse-proxy a request to a backend service (e.g., Forgejo).
///
/// Uses raw TCP + minimal HTTP/1.1 forwarding to avoid extra dependencies.
/// For now, returns a redirect to the backend URL.
async fn proxy_request(
    target: &str,
    req: axum::http::Request<axum::body::Body>,
) -> axum::response::Response {
    use axum::response::IntoResponse;

    let uri = req.uri();
    let path_and_query = uri.path_and_query().map(|pq| pq.as_str()).unwrap_or("/");
    let redirect_url = format!("{target}{path_and_query}");

    axum::response::Redirect::temporary(&redirect_url).into_response()
}

/// Guess MIME type from file extension.
fn mime_from_ext(path: &std::path::Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("html" | "htm") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js" | "mjs") => "application/javascript; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("xml") => "application/xml; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("ico") => "image/x-icon",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        Some("ttf") => "font/ttf",
        Some("txt") => "text/plain; charset=utf-8",
        Some("md") => "text/markdown; charset=utf-8",
        Some("atom") => "application/atom+xml; charset=utf-8",
        Some("rss") => "application/rss+xml; charset=utf-8",
        Some("wasm") => "application/wasm",
        _ => "application/octet-stream",
    }
}
