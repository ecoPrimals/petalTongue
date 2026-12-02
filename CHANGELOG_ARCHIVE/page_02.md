RwLock poison logging, doc/code alignment.

#### Fixed
- **`/tmp` literal** in `main.rs` `announce_to_neural_api()` → uses
  `LEGACY_TMP_PREFIX` constant. petalTongue now has zero raw `/tmp` literals
  in production code.
- **Capabilities doc/code mismatch** — `get_status()` documented "Panics on
  poison" but actually returned `None`. Doc corrected.

#### Changed
- **GPU compute re-discovery** (`initialize()`) — `.ok()` now logs error
  via `inspect_err()` before discarding.
- **Socket dir iteration** (`unix_socket_provider`) — `next_entry().await`
  errors now logged and break cleanly instead of silently ending iteration.
- **5 RwLock `.read().ok()` sites** now log poison via `inspect_err()`:
  `data_service`, `adapter_registry`, `audio_sonification`, `capabilities`,
  `app/mod.rs` visualization state.
- **UDS server `start()` function** — added `#[expect(clippy::too_many_lines)]`
  for the bind+fallback+accept loop (131 lines, from Wave 107 UDS→TCP fallback).

#### Verified
- **6,454 tests pass**, zero Clippy warnings.
- **Zero `/tmp` literals** in production code (verified via audit).
- **Zero TODO/FIXME/HACK** comments in codebase.

### Wave 102: Deep Debt Modernization + Coverage Sprint (June 9, 2026)

Error observability, idiomatic Rust patterns, smart module refactor, and
coverage expansion across 4 previously-untested production modules.

#### Added
- **+52 new tests** across 4 production modules:
  - `sensor/types.rs` (13 tests): SensorError display, capabilities, event
    classification, modifier constructors
  - `tufte/constraints.rs` (12 tests): DataInkRatio, ChartjunkDetection,
    ColorAccessibility, DataDensity, SmallestEffectiveDifference,
    SmallMultiplesPreference
  - `dynamic_schema/types.rs` (15 tests): SchemaVersion parsing/compat,
    DynamicValue accessors/roundtrip, DynamicData merge/serde,
    deserialize_version string+struct formats
  - `content_direct.rs` (12 tests): MIME detection, response builder,
    content/static path resolution, fallback index

#### Changed
- **`.ok()` error logging** — 8 high-priority broadcast/discovery paths now
  surface errors via `inspect_err()` before discarding: awakening coordinator
  (6 event broadcasts), engine modality stop, biomeOS UI manager discovery,
  audio network backend discovery.
- **`unwrap_or("")` → `unwrap_or_default()`** — 20+ sites modernized across
  `content_render`, `content_direct`, BTSP handshake, `system_info`,
  `gpu_compute_provider`, `agent_adapter`, scene compiler/data-binding,
  chart renderers. Semantically identical (Default for `&str` is `""`),
  more idiomatic.

#### Refactored
- **`content_render/mod.rs`** (887L → 361L): Smart-split into cohesive
  submodules — `front_matter.rs` (85L, TOML parsing), `markdown.rs` (379L,
  pulldown-cmark compiler), `shortcodes.rs` (87L, entity resolution).
  Public API and all 22 tests preserved.

#### Verified
- **6,454 tests pass**, zero Clippy warnings.

### Wave 100: Transport Evolution (June 8, 2026)

sourDough canonical transport standard adoption — `TRANSPORT_ENDPOINT`
env var, `TransportEndpoint` type, `connect_transport()` function.

#### Added
- **`TransportEndpoint` type** (`petal-tongue-core::transport`): Serde-tagged
  enum matching sourDough Wire 100 canonical format (`uds`, `tcp`, `mesh_relay`).
  Includes `from_env()`, `connect_transport()`, and `TransportStream` enum
  with `AsyncRead`+`AsyncWrite` delegation.
- **`TRANSPORT_ENDPOINT` env var** accepted in `main.rs`: When set by the
  launcher/Tower Atomic, it supersedes CLI `--port`/`--socket`/`--bind` for
  IPC server transport. Logged at startup.
- **`resolve_server_transport()`**: Centralized transport resolution for
  `server` and `live` modes — prioritizes `TRANSPORT_ENDPOINT` over CLI args.
- **13 new tests**: Serde roundtrip (UDS/TCP/mesh_relay), `from_env()` (unset,
  valid, invalid), `connect_transport()` mesh_relay error, display format,
  `is_local()` predicate.

#### Changed
- **Content backend**: Unified `rpc_unix()` + `rpc_tcp()` into single
  `rpc_transport()` using `connect_transport()`. `ContentEndpoint` now
  converts to `TransportEndpoint` via `to_transport_endpoint()`.
- **Push delivery** (PT-06): Replaced raw `UnixStream::connect` /
  `TcpStream::connect` dispatch with `connect_transport()`.

#### Verified
- `--port` remains Tier 5 fallback (debug/standalone only).
- **Zero self-binding anti-patterns** — all TCP bind is opt-in or user-facing.
- **6,347 tests pass**, zero Clippy warnings.

### Wave 86: Health Liveness Parity (June 6, 2026)

P2 closure: confirm `health.liveness` returns `{"status":"alive"}` unauthenticated
on UDS — ecosystem standard for 13/13 health parity.

#### Verified
- Wave 82c fix (`UdsHandshakeOutcome::PlainJsonRpc` → `handle_connection_split`)
  already serves `health.liveness` on UDS without BTSP auth.
- Method gate classifies `health.*` as **Public** (no token required).
- Handler returns exactly `{"status":"alive"}` per `DEPLOYMENT_BEHAVIOR_STANDARD`.

#### Added
- Integration test: full UDS round-trip for `health.liveness` (connect → send →
  receive `{"status":"alive"}`).
- Integration test: sequential health sweep (liveness + check + readiness) on
  single persistent UDS connection.
- Unit test: `handle_connection_split` serves `health.liveness` via buffered
  reader (post-BTSP-peek path).
- **6,334 tests pass**, zero Clippy warnings.

### Wave 82c: UDS Health Probe Fix (June 6, 2026)

P1 fix: `health.liveness` returning empty response on UDS while TCP worked.

#### Fixed
- **UDS plain JSON-RPC serving**: When BTSP Phase 2 is active (production
  `FAMILY_ID`), plain JSON-RPC on UDS was classified as `PlainJsonRpc` and
  returned `Ok(None)` from `run_uds_handshake`. The parent gate treated `None`
  as a PT-09 rejection, silently dropping the connection — zero bytes written.
  Introduced `UdsHandshakeOutcome` enum to distinguish `PlainJsonRpc` (serve via
  filesystem auth) from `Reject` (EOF, peek error, failed handshake). UDS
  connections sending plain JSON-RPC now route through `handle_connection_split`,
  since UDS is filesystem-authenticated. TCP plain JSON-RPC rejection unchanged.

#### Added
- `has_tcp_port()` accessor on `UnixSocketServer`.
- 2 new tests: BTSP classification for `health.liveness`, `has_tcp_port` builder.

#### Verified
- **6,292 tests pass**, zero Clippy warnings.

### Wave 79: Transport Compliance + Coverage Sprint (June 5, 2026)

Transport compliance verification and coverage push.

#### Added
- **Transport compliance tests**: `test_uds_only_no_tcp_port_configured` and
  `test_dual_transport_has_tcp_port` prove `server --socket` without `--port`
  does not configure TCP.
- **Content render tests** (+16): tables, ordered/unordered lists, links, images,
  emphasis, bold, strikethrough, thematic break, inline code, blockquotes,
  date/extra front matter, invalid TOML, unclosed front matter, unknown entity
  shortcode fallback, `resolve_shortcodes` integration.
- **Notebook render tests** (+10): JPEG output, SVG output, text/plain-only,
  `language_info` fallback, unknown cell type, raw cell, invalid JSON,
  nbformat v3 rejection.
- **Discovery parse tests** (+5): `parse_primal` minimal + defaults,
  `parse_topology_edges` success/error/empty.

#### Changed
- **Transport log clarity**: `server_mode::run` now logs `"UDS-only, no TCP bind"`
  or `"UDS + TCP dual transport"` at startup (replaces generic message).

#### Verified
- **6,290 tests pass**, zero Clippy warnings.

### Deep Debt Pass 5: Tokio Narrowing + Anyhow Demotion + Discovery Logging (June 5, 2026)

Structural evolution: dependency scoping, error visibility.

#### Changed
- **Tokio feature narrowing**: `petal-tongue-core`, `petal-tongue-discovery`,
  `petal-tongue-ui`, `petal-tongue-tui` now declare only the `tokio` features
  they actually use (e.g. `["rt", "sync", "time", "net", "io-util", "macros"]`).
- **Anyhow demotion**: Removed from `[workspace.dependencies]`, now per-crate
  `[dev-dependencies]` only — clarifies non-production status.
- **Discovery error logging**: 4 critical `.ok()` sites (proprioception panel,
  metrics panel, GPU compute, content backend) now log errors via
  `tracing::warn!`/`tracing::debug!` before discarding to `Option`.
- **Test rename**: `test_ui_mode_error_is_anyhow` → `test_ui_mode_error_display`.

### Deep Debt Pass 4: Format Idiom + Dead Feature + `.to_owned()` Sweep (June 5, 2026)

#### Changed
- Replaced 6 `format!("{x}")` sites with `x.to_string()`.
- Removed dead `window` feature from `petal-tongue-ui` (`Cargo.toml`, enum
  variant, `check_window()` function, all match arms).
- Converted 13 `unwrap_or("literal").to_string()` sites to `.to_owned()`.

### Wave 78: Coverage Sprint (June 5, 2026)

Coverage push: +42 new tests targeting content-backend integration paths.

#### Added
- 42 new tests across `content_direct.rs`, `viz_data/`, `content_render/site.rs`,
  `content_backend.rs`, and web handlers.

#### Verified
- **6,259 tests pass**, zero Clippy warnings.

### Wave 77d: NestGate Integration Readiness (June 4, 2026)

Typed errors, MIME-based notebook detection, audio decode evolution.

#### Changed
- **Typed docroot validation**: `AppError::Other` for docroot path errors replaced
  with `AppError::DocrootValidation`.
- **MIME-based notebook detection**: Hash-based URLs now detected via content MIME
  type, enabling `.ipynb` rendering for content-addressable URLs.
- **Audio decode evolution**: `StartupAudioError::Decode` evolved from
  `Box<dyn Error>` to `String` — eliminates last `Box<dyn Error>` in codebase.
- **Sandbox tokio narrowing**: `sandbox/mock-biomeos` tokio features narrowed
  to exact usage.

### Deep Debt Pass 3: TRUE PRIMAL TLS + NESTGATE Removal + Complete Idiom Sweep (June 3, 2026)

Third and final deep debt pass: sovereignty sweep, dead constant removal,
complete idiom migration.

#### Changed
- **TRUE PRIMAL TLS labels**: `viz_data/nucleus.rs` TLS handshake visualization
  evolved from hardcoded `Songbird`/`BearDog` names to protocol-based labels
  (`TLS provider`, `X.509`, `X25519`, `HMAC verify`).
- **NESTGATE_SOCKET removed**: Deprecated constant fully deleted (zero
  references remained after Wave 69 migration to `CONTENT_BACKEND_SOCKET`).
- **Complete idiom sweep**: ALL remaining `"literal".to_string()` in production
  code replaced with `.to_owned()` — 600+ replacements across 195 files.
  Zero instances remain in non-test code.
- **Clippy `assigning_clones`**: All `clone_into` patterns fixed.

### Wave 76 Consolidation: S3 Cutover Readiness (June 3, 2026)

Content backend mesh-aware 4-tier resolution audit and fixes for DNS cutover.

#### Changed
- **FAMILY_ID alignment**: Content backend and `announce_to_neural_api` defaults
  changed from `"default"` to `"nat0"` (ecosystem standard), matching
  `DiscoveryServiceClient::discover()` and `socket_path::get_family_id()`.
- **DISCOVERY_SOCKET wired into Tier 4**: `DiscoveryServiceClient::discover()`
  now honors `DISCOVERY_SOCKET` env var as highest-priority override, aligning
  with NUCLEUS composition pattern where both registration and discovery use
  the same Songbird socket.
- **AppError::TracingInit**: New typed variant for tracing/logging initialization
  errors, eliminating 4 `AppError::Other(format!())` sites in `init_tracing()`.
- **Stale doc cleanup**: Removed duplicate `resolve()` doc comment, stale
  `content.get` module reference.
- **Idiom sweep**: 300+ additional `.to_string()` → `.to_owned()` across 27 files.

#### Verified
- 4-tier content backend resolution chain architecturally complete.
- Tiers 1–3 have integration tests; Tier 4 structurally sound.
- **6,217+ tests pass**, zero Clippy warnings, `unsafe_code = "forbid"` enforced.

### Deep Debt Pass 2: AppError Evolution + Async Safety + Idiom Sweep (June 3, 2026)

Second deep debt pass: evolving error types, fixing async-safety, broad idiom sweep.

#### Changed
- **AppError typed sources**: Added `#[from]` conversions for `ConfigError`,
  `IpcServerError`, `AddrParseError`, `serde_json::Error`, and
  `tokio::task::JoinError`. Eliminated 11 `AppError::Other(format!())`
  call sites in `main.rs`, `web_mode/mod.rs`, `server_mode.rs`,
  `live_mode.rs`, `cli_mode/mod.rs`, and `cli_mode/gather.rs`.
- **Async-safe file I/O**: `content_direct.rs` index and fallback handlers
  migrated from blocking `std::fs::read_to_string` to `tokio::fs::read_to_string`.
- **Idiomatic Rust sweep**: Replaced 220+ additional `"literal".to_string()`
  with `.to_owned()` across 7 more files: `gather.rs`, `scenario/convert.rs`,
  `tutorial_mode.rs`, `trust.rs`, `ai_adapter.rs`, `status_reporter.rs`,
  `jsonrpc_provider.rs`.
- **Clippy cleanup**: Removed unfulfilled `too_many_lines` expectation from
  `main()` (function simplified by typed error evolution); fixed
  `clone_into` pattern in `status_reporter`.

#### Verified
- Telemetry paths follow DH-1 tiered resolution (`PETALTONGUE_TELEMETRY_DIR`
  > `XDG_DATA_HOME` > `/var/lib` > `/tmp` last resort) — not hardcoding debt.
- All `localhost:8080` references are test-only fixtures.
- Clone hotspots in `demo_device_provider` / `status_reporter` are
  trait-mandated or lock-safety patterns — acceptable.
- **6,217 tests pass**, zero Clippy warnings, `unsafe_code = "forbid"` enforced.

### Deep Debt Pass 1: TRUE PRIMAL + Typed Errors + Idiom Sweep (June 3, 2026)

Comprehensive deep debt audit and resolution pass.

#### Changed
- **TRUE PRIMAL compliance**: Removed hardcoded primal names from
  `config/capability_registry.toml` — content owner is now `content-provider`
  (not `nestgate`), discovery owner is `discovery-service` (not `songbird`).
- **Viz data agnostic labels**: `viz_data/nucleus.rs` and `viz_data/kderm.rs`
  now use capability-based labels (e.g., "AI inference", "Content storage",
  "inner-proxy", "gate-user") instead of hardcoded primal names.
- **Typed content backend errors**: `content_backend.rs` RPC helpers evolved
  from `Result<String, String>` to `Result<_, ContentBackendError>` with
  `thiserror`-derived variants: `Connect`, `Write`, `Serialize`, `Base64`,
  `Protocol`.
- **Idiomatic Rust**: Replaced 220+ `"literal".to_string()` calls with
  `.to_owned()` across `network.rs`, `shader_lineage.rs`,
  `gpu_compute_provider.rs`, `demo_device_provider.rs`, and audio backends.
- **CLI doc cleanup**: Removed stale `nestgate` backend alias from `--backend`
  help text.

#### Verified
- Audio stubs (`direct.rs`, `socket.rs`) properly feature-gated behind
  `audio-direct` / `audio-socket` — not compiled into default builds.
- `DemoDeviceProvider` correctly gated behind `#[cfg(feature = "mock")]`.
- Texture attach handler is a valid partial implementation, not a mock leak.
- **6,217 tests pass**, zero warnings, `unsafe_code = "forbid"` enforced.

### Wave 74 Sovereign Verify + Mesh Testing + Coverage (June 3, 2026)

Wave 74 — sovereign rendering verification, mesh content routing integration
tests, WASM bundle profiling, content backend test coverage, security hardening.

#### Changed
- **Path traversal hardening**: `resolve_docroot_path` now filters to
  `Component::Normal` only, stripping `..`, `.`, and root segments. Prevents
  directory escape from docroot.
- **Upstream merge resolution**: Restored `resolve_biomeos_socket_dir()` removed
  by upstream; resolved conflict markers in `content_backend.rs`.

#### Added
- **Content backend integration tests**: 8 new tests covering all 4 discovery
  tiers (socket override, TCP override, convention socket, fallback), tier
  priority (socket beats TCP), `ContentEndpoint` display format, successful
  resolve via UDS mock, JSON-RPC error handling, TCP transport integration test,
  TCP connect failure, `content_index` dashboard fallback.
- **Path traversal test**: Verifies `..` components are stripped from docroot
  resolution.

#### Profiled
- **WASM bundle**: 610K raw, 191K gzipped (release build, wasm32-unknown-unknown)
  - Dep tree: 6 direct deps (wasm-bindgen, console_error_panic_hook, serde,
    serde_json, petal-tongue-types, petal-tongue-scene)
  - `toml` + `tracing` elimination from Wave 73 confirmed effective
  - Next trim targets: feature-gate `petal-tongue-scene` modules unused by WASM,
    slim `bytes` serde feature, consider `serde-wasm-bindgen` for zero-copy

#### Verified
- Sovereign rendering: all 5 components (index.html, WASM, web_mode, handlers,
  content_direct) confirmed origin-agnostic with zero external dependencies.
- `cargo fmt --check`: clean
- `cargo clippy --workspace`: 0 warnings
- `cargo test --workspace`: 6,217 passed, 0 failed

### Wave 73 Sovereign + Mesh + Optimization (June 3, 2026)

Wave 73 — sovereign rendering verification, mesh-aware content routing,
WASM bundle trimming, continued tokio scope reduction.

#### Changed
- **Mesh-aware content routing**: `ContentBackendClient` evolved from Unix-only
  to multi-transport (`ContentEndpoint::Unix` | `Tcp`). New 4-tier resolution:
  `CONTENT_BACKEND_SOCKET` → `CONTENT_BACKEND_ENDPOINT` (TCP) → socket-dir
  convention → `discovery.query("content")` mesh fallback. Cross-gate content
  rendering (e.g. flockGate → NestGate on eastGate) now possible via TCP
  JSON-RPC or discovery service.
- **WASM bundle trim**: Removed `toml` and `tracing` from `petal-tongue-scene`
  deps (zero usage in scene sources). `PageMeta.extra` type changed from
  `HashMap<String, toml::Value>` to `HashMap<String, serde_json::Value>`,
  eliminating the `toml`+`winnow` parser chain from WASM builds. `PageMeta`
  gained `Eq` derive (now possible without `toml::Value`).
- **Tokio scope reduction (9→6 production crates)**: Removed dead `tokio` from
  `petal-tongue-ui-core` and `petal-tongue-headless`. Removed dead
  `petal-tongue-discovery` from headless (eliminates transitive ipc/tokio from
  headless binary). Removed dead `tokio-util` from `petal-tongue-tui`.

#### Added
- `CONTENT_BACKEND_ENDPOINT` env var for explicit TCP cross-gate content routing.
- Discovery-based content resolution via `discovery.query("content")` capability.

#### Verified
- Sovereign rendering: zero hardcoded GitHub Pages URLs, zero CDN deps.
  WASM exports are synchronous and origin-agnostic. `web/index.html` uses
  only relative `/api/` paths. Ready for Caddy-served sovereign infrastructure.
- `cargo fmt --check`: clean
- `cargo clippy --workspace`: 0 warnings
- `cargo test --workspace`: 6,209 passed, 0 failed

### Wave 69 Deep Debt + Modernization Pass (June 2, 2026)

Wave 69 — error typing evolution, dependency narrowing, dead code elimination,
idiomatic Rust modernization.

#### Changed
- **Error typing**: `DirError` manual `Display`/`Error` → `thiserror` derive.
  `HeadlessError::IoError(String)` → `Io(#[from] std::io::Error)` with typed
  `ScenarioLoad` variant for JSON parse errors. `AppError` gained typed `Io`
  variant, manual `From<io::Error>` removed.
- **Tokio dep narrowing**: Removed tokio from 4 crates that didn't use it in
  production (graph, animation, adapters, telemetry). Moved to dev-deps for 2
  test-only crates (entropy, cli). Narrowed features for api to
  `[net, io-util, time, rt]`.
- **Dead code elimination**: `VizEntry` gained `Serialize`, `slug`/`title`/
  `description` fields now live (API response type). `VizRegistry::get()` wired
  into `build_scene`/`build_animation`. New `list()` method. `ContentDirectState.nav`
  wired to `/api/nav` endpoint. New `/api/viz` listing endpoint.
- **ProcStats non-Linux**: `cpu_count()` uses `std::thread::available_parallelism()`
  instead of hardcoded `1`. `total_memory()` reads `PETALTONGUE_TOTAL_MEMORY_BYTES`
  env fallback.
- **Idiomatic Rust**: `.to_string()` on string literals → `.to_owned()` across
  viz_data, IPC handlers, WASM compilers, headless graph_loader, socket_path.
- **TRUE PRIMAL (Wave 69)**: Removed `nestgate` backend alias from `web_mode`,
  removed env fallback from `content_backend`, deprecated `NESTGATE_SOCKET`
  constant. Dep trim: `tarpc/unix`, `egui_extras`, `rustix` 0.38→1.x. IPC
  evolution: `grammar_placeholder` → `identity_grammar`, texture attach slot
  registration semantics.

#### Verified
- `cargo fmt --check`: clean
- `cargo clippy --workspace`: 0 warnings
- `cargo test --workspace`: 6,208 passed, 0 failed

### flockGate W67/W68 Review + Content Pipeline Wiring (June 1, 2026)

Wave 67 — reviewed and integrated flockGate deliverables: content rendering pipeline,
VizRegistry pattern, and document scene graph types.

#### Added
- **Module wiring**: `content_render`, `viz_data/`, and `web_mode/content_direct`
  modules are now compiled into the binary (previously orphaned dead code).
- **Inline variants**: `Inline::Strikethrough` and `Inline::Image` added to document
  scene graph and handled by both `compile_markdown` and modality compilers (HTML +
  description). Closes gap where pulldown-cmark parsed them but they were silently dropped.
- **Table shortcode resolution**: `resolve_shortcodes` now walks `DocumentNode::Table` cells.

#### Changed
- **TRUE PRIMAL fix**: Removed hardcoded `/primals/{key}/` and `/springs/{key}/` URL
  fallbacks from `expand_entity_shortcodes`. Entity href now comes from registry `page`
  field only — no ecosystem layout assumptions baked into petalTongue.
- **Serde robustness**: `PageMeta`, `EntityRegistryEntry`, `SiteContent` gained
  `#[serde(default)]` for safe partial deserialization.
- **Type quality**: All document types gained `PartialEq` (+ `Eq` where `toml::Value`
  absence allows). Enables `assert_eq!` in downstream tests.
- **Doc coupling cleanup**: Removed sporePrint/NestGate name coupling from module docs
  and HTML output in `content_render.rs` and `content_direct.rs`.

#### Fixed
- `toml` workspace dependency added to root binary crate (was missing, blocked compilation
  of `content_render`).

### Deep Debt Cleanup + DH-1 Compliance (May 29, 2026)

Wave 61 ecosystem tightening — dep trim, TRUE PRIMAL fix, mock isolation, DH-1 /tmp cleanup.

#### Changed
- **DH-1 /tmp cleanup**: All production socket and data writes now resolve through
  the tiered chain: `BIOMEOS_SOCKET_DIR` > `XDG_RUNTIME_DIR` > `/run/user/{uid}` > `/tmp`.
  `resolve_biomeos_socket_dir()` is the canonical resolver. Unblocks `ProtectSystem=strict`.
- **Dependency trim**: Removed dead `mdns-sd`, trimmed `tokio/full` → explicit 8-feature set,
  dropped unused `serde/rc`, `clap/cargo`, `tower-http/set-header`. Bumped `tower` 0.4 → 0.5.
- **TRUE PRIMAL**: `content_backend.rs` default provider changed from `"nestgate"` to
  `"content-provider"` (capability-based, not primal-coupled).
- **Mock leak isolation**: UI auto-fallback no longer injects fake primals on empty discovery.
  Headless binary demo topology now requires `--demo` or `SHOWCASE_MODE=true`.
  Sensory discovery probes Linux audio subsystems before reporting capabilities.
- **Global CLI flags**: `--socket`, `--port`, `--family-id` accepted before subcommands (Wave 54).

#### Removed
- `mdns-sd` workspace dependency (never imported; custom mDNS in `mdns_provider/`)
- `mdns_discovery.rs` module and `mdns` feature from `petal-tongue-discovery`
- Unconditional demo topology from headless binary default path

### Deep Debt Resolution + TRUE PRIMAL Evolution (May 24, 2026)

Wave 47 behavioral convergence + capability-based discovery rewiring.

#### Changed
- **web_mode/mod.rs smart refactor** (1136L → 3 focused files):
  `mod.rs` (185L orchestrator), `handlers.rs` (263L HTTP + SSE + fallback),
  `tests.rs` (652L). No file over 800 lines in the workspace.
- **NestGate → capability-based content_backend**: `nestgate.rs` replaced by
  `content_backend.rs`. `NestGateContentClient` → `ContentBackendClient`.
  Socket discovery: `CONTENT_BACKEND_SOCKET` > `NESTGATE_SOCKET` (compat) >
  `CONTENT_BACKEND_PROVIDER`-based convention. CLI accepts both `"nestgate"`
  (compat) and `"content-provider"` as `--backend` values.
- **BTSP overstep removed**: `BEARDOG_SOCKET` and `BEARDOG_FAMILY_SEED`
  replaced with role-based `BTSP_PROVIDER_SOCKET` / `SECURITY_PROVIDER_SOCKET` /
  `BTSP_FAMILY_SEED` / `FAMILY_SEED`. No production code references another
  primal by name.
- **Display V1 discovery**: Added `DISPLAY_BACKEND_SOCKET` role-based env
  override (was orchestrator-only `BIOMEOS_SOCKET`).
- **Provenance trio discovery**: Refactored hardcoded match arms to generic
  domain-prefix extraction with well-known aliases. Added
  `PROVENANCE_TRIO_SOCKET` shared env override.
- **Stale references cleaned**: Removed "rodio" from audio log messages
  (replaced with "hound" / "pure Rust audio"), removed "cpal" comments,
  removed cross-primal port comment (rhizoCrypt 9600) from network constants.

#### Added
- **Graceful shutdown (SIGTERM + SIGINT)**: Shared `signal.rs` module used by
  all three long-running modes (web via `with_graceful_shutdown`, server via
  `tokio::select!`, live via spawned signal task). Per
  `DEPLOYMENT_BEHAVIOR_STANDARD.md`.
- **`health.liveness` normalized**: Returns exactly `{"status":"alive"}` on
  both HTTP (`/health/liveness`) and IPC (`health.liveness`). Removed legacy
  `"alive":true` field.

### S3 Shadow Parity: GitHub Pages Equivalence (May 19, 2026)

Wave 24 content hosting shadow run (S3) — proving sovereign petalTongue +
NestGate can replace GitHub Pages without regression.

#### Added
- **Gzip + Brotli compression**: `tower_http::compression::CompressionLayer`
  on all HTTP responses. Automatic content negotiation via `Accept-Encoding`.
  Enabled `compression-gzip` and `compression-br` tower-http features.
- **Security headers**: `X-Content-Type-Options: nosniff`,
  `X-Frame-Options: DENY`, `Referrer-Policy: strict-origin-when-cross-origin`,
  `Permissions-Policy: camera=(), microphone=(), geolocation=()` on all
  responses via axum middleware. Matches GitHub Pages security posture.
- **HTTP request tracing**: `tower_http::trace::TraceLayer` with structured
  spans (`method`, `uri`) and response logging (`status`, `latency_ms`).
  Feeds shadow run TTFB and 404 rate metrics via tracing subscriber.
- **Custom 404 pages**: `{docroot}/404.html` served with status 404 when
  present (GitHub Pages / Jekyll convention). Falls back to plain text if
  no custom page exists. `Cache-Control: no-cache` on error pages.
- tower-http features: `set-header`, `compression-gzip`, `compression-br`.

### Stale Socket Cleanup + PID File (May 18, 2026)

#### Changed
- **Socket startup**: Replaced `exists()` + conditional remove with
  unconditional `remove_file()` ignoring `NotFound`. Eliminates TOCTOU race
  between existence check and removal. Both `unix_socket_server.rs` and
  `server.rs` paths hardened.
- **Socket shutdown (Drop)**: Simplified to unconditional `remove_file` with
  `is_dir` fallback (for edge cases). PID file cleaned up alongside socket.

#### Added
- **PID file**: `petaltongue.pid` written alongside `petaltongue.sock` on
  startup, containing the server PID. Enables instant `kill(pid, 0)` liveness
  checks by consumer primals without connect overhead. Removed on shutdown.
  Per `DEPLOYMENT_VALIDATION_STANDARD.md` §stale-socket-cleanup.

### Stadial Gate Readiness (May 17, 2026)

#### Added
- **`btsp.capabilities` JSON-RPC method**: Returns supported BTSP protocol
  version, cipher suite (chacha20-poly1305), key derivation (hkdf-sha256),
  and active BTSP status. Classified Public in MethodGate.
- **`primal.announce` dispatch alias**: Routes to `capability.announce` per
  stadial gate requirement. Classified Public in MethodGate.
- **`/health/liveness` + `/health/readiness` HTTP routes**: Web mode now
  exposes the health triad as HTTP endpoints matching the JSON-RPC shape.
- **`count` field in `capabilities.list` response**: Method count is computed
  from the actual methods vec (stadial wire standard compliance).
- **`proprioception.get` + `btsp.capabilities`** added to capabilities methods list.
- **`checksums.toml`**: BLAKE3 hashes for Cargo.toml, Cargo.lock, manifest.toml,
  src/main.rs per PLASMIDBIN_PUSH_AUTOMATION_STANDARD.
- **`seed_fingerprint`** in manifest.toml: BLAKE3 hash of source identity.
- **Manifest method registry**: Updated from 12 to 55 methods to match the
  full dispatch table (was missing health triad, auth, visualization session,
  motor, interaction, and system methods).
- **Stability tiers**: All methods annotated as Stable or Evolving in CONTEXT.md.
- **Degradation documentation**: What happens when petalTongue is down.
- **Downstream pairing**: esotericWebb, lithoSpore, projectNUCLEUS, wetSpring.
- **Platform audio documentation**: Per-crate audio dependency breakdown.

#### Changed
- **Web `/health` response enriched**: Now returns `primal`, `version`, `mode`
  alongside `status` (was bare `{"status":"ok"}`).
- **README.md**: Added version (v1.6.6) to header.
- **START_HERE.md**: Updated date to May 17, 2026.

#### Fixed
- **Pre-existing clippy lints** (petal-tongue-scene, petal-tongue-graph):
  `cast_sign_loss`, `manual_midpoint`, `too_many_lines`, `redundant_closure`,
  `let_else`, `long_literal_lacking_separators`, `manual_clamp`,
  `expect_used` in tests, `format_args`, `match_same_arms`, `const_fn`.

### Live Dashboard + NestGate Index Routing (May 13, 2026)

#### Changed
- **`web/index.html` live dashboard**: Rewrote the embedded dashboard from a
  static status dump to a live ecosystem view.  Subscribes to `/api/events`
  (SSE) for real-time `DataSnapshot` updates, fetches `/api/snapshot` on load,
  renders discovered primals (health pill, type, capabilities, endpoint) and
  topology edges.  Dark/light mode via `prefers-color-scheme`.  Status bar
  shows mode, backend, and event counter.
- **NestGate-aware `GET /`**: When `backend=nestgate`, the root route tries
  `content.resolve("/")` from NestGate first, falling back to the compiled-in
  dashboard if NestGate has no published root document.  Filesystem backend
  continues to serve the embedded dashboard directly.
- **Stale doc cleanup**: `CONTEXT.md` updated — `backend=nestgate` is
  UNBLOCKED (NestGate Session 60 shipped `content.*` transport parity).

### SPA Catch-All + CORS Production Config (May 11, 2026)

#### Added
- **`--spa` / `PETALTONGUE_SPA`**: SPA (single-page application) mode. When
  enabled, missing paths serve `{docroot}/index.html` instead of 404, enabling
  client-side routing for React/Vue/Svelte/etc. SPAs.
- **`--allowed-origins` / `PETALTONGUE_ALLOWED_ORIGINS`**: CORS configuration
  via `tower_http::cors::CorsLayer`. Comma-separated origins, or `"*"` for
  permissive. Allows GET/POST/OPTIONS with Content-Type + Authorization headers.
- `WebServeConfig.spa` and `WebServeConfig.allowed_origins` fields with
  TOML, env, and CLI override support.
- `build_cors_layer()` — constructs tower-http CORS middleware from config.
- `serve_spa_index()` — serves docroot `index.html` for SPA catch-all.
- `tower-http` `"cors"` feature enabled.
- 5 new tests: SPA routing, non-SPA 404, CORS wildcard, CORS specific origins,
  CORS preflight response.

### Notebook Rendering + PT-3 Completion (May 10, 2026)

#### Added
- **Jupyter notebook renderer** (`src/notebook_render.rs`, 553 LOC).
  `.ipynb` files served via docroot or NestGate are rendered to complete HTML
  documents with responsive styling and dark-mode support.
- **`metadata.title`** → `<title>` + `<h1>` page header; falls back to "Notebook".
- **`--strip-sources` / `PETALTONGUE_STRIP_SOURCES`**: hides code input cells,
  showing only outputs (for documentation/presentation mode).
- **`--cache-ttl` / `PETALTONGUE_CACHE_TTL`**: `Cache-Control: max-age` header
  on all served static content (wires `WebServeConfig.cache_ttl_secs`).
- Markdown cells rendered via `pulldown-cmark` (CommonMark + tables, strikethrough,
  task lists, footnotes). Code cells as `<pre><code>` with language annotation.
  Rich outputs: HTML passthrough, SVG, base64 images, plain text, error tracebacks.
- `WebServeConfig.strip_sources` field with TOML + env override.
- `is_ipynb()` case-insensitive extension helper.
- `docroot_fallback()` — custom Axum handler replacing `ServeDir` for `.ipynb`
  rendering and `Cache-Control` injection on all responses.
- New dependency: `pulldown-cmark 0.13` (pure Rust, `html` feature only).
- 14 notebook rendering unit tests + 4 web-mode integration tests.

#### Changed
- `web_mode::run()` now takes `WebConfig` struct (was 8 positional params).
- NestGate fallback now renders `.ipynb` content as HTML before serving raw bytes.
- `WebConfig.workers` doc updated (was stale "currently logged only").

### JH-0 MethodGate Pre-Dispatch Authorization (May 8, 2026)

#### Added
- **JH-0: MethodGate module** (`crates/petal-tongue-ipc/src/method_gate.rs`, 494 LOC).
  Every JSON-RPC call now passes through `MethodGate::check()` before reaching the
  handler dispatch table.
- **Method classification**: Public methods (always allowed): `health.*`, `identity.get`,
  `capabilities.list`, `capability.list`, `lifecycle.status`, `auth.*`, legacy aliases
  (`ping`, `status`, `check`). Everything else is Protected.
- **Auth introspection methods**: `auth.check`, `auth.mode`, `auth.peer_info` —
  intercepted inline before dispatch, advertised in `capabilities.list`.
- **CallerContext threading**: Connection origin (Unix/Loopback/Remote) and bearer
  token tracked per-connection through NDJSON, BTSP Phase 3, and all dispatch paths.
- **Error codes**: `-32001 PERMISSION_DENIED`, `-32000 UNAUTHORIZED`.
- **`PETALTONGUE_AUTH_MODE` env**: `permissive` (default, backward-compatible) or
  `enforced` (rejects unauthenticated protected calls).
- 26 unit tests in `method_gate::tests`.

#### Changed
- `RpcHandlers::handle_request()` now accepts `&CallerContext`.
- `handle_connection`, `handle_connection_split`, `handle_encrypted_stream`,
  `try_phase3_negotiate`, `try_phase3_upgrade_split` — all accept `&CallerContext`.
- `handle_tcp_with_btsp` now accepts `peer_addr: SocketAddr` for origin detection.
- All existing test call sites updated to pass `CallerContext::unix()`.

### primalSpring Phase 60 — PT-09 + PT-13 (May 7, 2026)

#### Added
- **PT-13 (P2): NestGate content-addressed backend for `web` mode.** When
  `--backend nestgate` (or `PETALTONGUE_WEB_BACKEND=nestgate`), the HTTP fallback
  queries NestGate `content.resolve` via JSON-RPC over UDS instead of serving
  from the filesystem. Socket discovery follows ecosystem convention
  (`NESTGATE_SOCKET` env → `$BIOMEOS_SOCKET_DIR/nestgate-{family}.sock`).
  Returns content with correct MIME type; 404 on missing; 502 on backend failure.
- **PT-09 (P2): BTSP Phase 2 enforcement.** When `FAMILY_ID` is set (production
  posture), unauthenticated connections are now **rejected** instead of warned.
  UDS: `run_uds_handshake` returning `None` (plain JSON-RPC, handshake failure,
  or EOF) results in connection drop with `warn!` log. TCP: plain JSON-RPC
  without BTSP announcement is rejected with `warn!`. petalTongue is now aligned
  with all 12 other primals on BTSP enforcement.
- `--backend` CLI flag for `web` mode (default `"filesystem"`).
- 9 new tests: NestGate client construction, env override, ID increment,
  fallback 502, backend install, CLI `--backend` parsing (2), backend default.

#### Changed
- Extracted `dispatch_web()` from `dispatch_async()` to stay under line limit.
- `web_mode::run` signature expanded: accepts `backend: &str`.

### projectNUCLEUS Sovereignty Gaps (PT-1 through PT-5) — May 7, 2026

#### Added
- **PT-1 (High): `--docroot` static file catch-all** for `web` mode. When
  `--docroot <path>` (or `PETALTONGUE_DOCROOT` env) is provided, a
  `tower_http::ServeDir` fallback serves arbitrary files from that directory.
  `append_index_html_on_directories(true)` makes `GET /` serve `index.html`.
  API routes (`/health`, `/api/*`) take precedence. Unblocks sovereign static
  site serving (sporePrint, Zola builds, GitHub Pages replacement).
- **PT-3 (Medium): `WebServeConfig` schema** in `config_system::types`.
  New config section `[web]` with `docroot`, `backend` (filesystem|nestgate),
  `index_file` (default `index.html`), `cache_ttl_secs` (default 3600).
  CLI `--docroot` overrides config. `PETALTONGUE_DOCROOT` env override wired.
- **PT-4 (Medium): `--ipc` flag for `web` mode** (NUCLEUS dual-port mode).
  When `--ipc` is passed, `web` mode co-starts the UDS JSON-RPC server
  alongside the HTTP server. Optional `--ipc-port` for TCP JSON-RPC.
  Enables single-process HTTP+IPC for NUCLEUS deployments.
- **PT-5 (Low): `--workers` flag now wired to tokio runtime**. `web` and
  `headless` modes' `--workers N` value is passed to
  `tokio::runtime::Builder::worker_threads(N)`. Previously logged but ignored.
- 7 new tests: docroot path validation, catch-all serving, API route precedence,
  CLI `--docroot` parsing, docroot default None.

#### Changed
- `web_mode::run` signature expanded: accepts `docroot: Option<String>`.
- Extracted `WebConfig` struct and `run_with_config` for testability.

### PG-55 `--bind` Flag — primalSpring Phase 60 (May 6, 2026)

#### Added
- **`--bind` flag for `server` and `live` modes** (PG-55): TCP bind host is now
  configurable via `--bind <IP>` or `PETALTONGUE_IPC_HOST` env var. Secure
  default `127.0.0.1` — Docker/network deployments use `--bind 0.0.0.0`.
  Matches Squirrel SQ-04 / coralReef `--bind` ecosystem pattern.
- `UnixSocketServer::with_tcp_bind_host()` builder method for programmatic override.
- `PrimalRegistration::with_tcp_endpoint(host, port)` replaces `with_tcp_port(port)`,
  carrying the actual bind host into the Songbird `ipc.register` payload.
- 5 new tests: CLI `--bind` parsing, `parse_ipc_bind_host` for wildcard/IPv6/invalid/default.

### Cross-Cutting Audit Response — primalSpring Phase 59 (May 6, 2026)

#### Added
- **Tier-1 Songbird registration with transport endpoints**: `ipc.register`
  payload now includes `transports: { uds: "<socket_path>", tcp: "0.0.0.0:PORT" }`.
  TCP endpoint advertised when `--port` is active (`server`/`live` modes).
  Songbird `ipc.resolve` can now route to petalTongue directly without probing.
  New `PrimalRegistration::with_tcp_port()` builder method. 3 new tests.
- **Whitespace-tolerant TCP/UDS protocol detection**: Both accept paths now
  skip leading ASCII whitespace before classifying the first meaningful byte
  (sweetGrass `detect_protocol` tolerance pattern). `is_btsp_json_announcement`
  also whitespace-tolerant. Prevents misclassification when peers send
  leading CR/LF/spaces.

#### Fixed
- **BufReader post-negotiate byte loss on TCP JSON-line path**: TCP JSON-line
  BTSP handshake now splits + BufReaders the stream **before** the handshake
  (calling `relay_json_line_handshake_split` instead of the combined
  `relay_json_line_handshake`). The same BufReader is carried through to
  Phase 3 negotiate + encrypted framing, preventing prefetched post-handshake
  bytes from being lost when a transient BufReader was dropped. Aligned with
  barraCuda Sprint 51b / coralReef Iter 90 fix pattern.

#### Verified
- **Wire Standard L3 on `capabilities.list`**: Already compliant —
  `capabilities.list` returns `protocol: "json-rpc-2.0"` and
  `transport: ["unix-socket", "tcp"]` dynamically (TCP included when
  `tcp_enabled` is set via `--port`).

### Port Alignment + Discovery Escalation Hierarchy (May 5, 2026)

#### Added
- **Ecosystem TCP fallback port**: `ECOSYSTEM_TCP_FALLBACK_PORT = 9900` in
  `constants/network.rs`. Aligned with primalSpring's move from 9600 to avoid
  rhizoCrypt tarpc conflict. Port added to `DEFAULT_DISCOVERY_PORTS` for
  Tier-5 TCP probing.
- **Discovery escalation hierarchy docs**: `petal-tongue-discovery/src/lib.rs`
  module docs rewritten with 5-tier hierarchy from primalSpring standard:
  Songbird `ipc.resolve` (Tier 1, future), Neural API (Tier 2),
  UDS filesystem (Tier 3), socket registry (Tier 4), TCP probing (Tier 5).

#### Changed
- **Last 2 hardcoded primal names evolved**: `identity_lifecycle.rs` "sourDough"
  → "discovery agents"; `audio_sonification.rs` "Squirrel" → "AI capability
  providers". All remaining primal names in production code are either legacy
  env vars (documented), historical provenance attribution, ecosystem standard
  references, or test fixtures.

### primalSpring Phase 58 Audit Response (May 4, 2026)

#### Added
- **GAP-12 machine-readable method schemas**: `visualization.capabilities` now
  returns a `methods` object with parameter schemas for all visualization
  methods (`visualization.render.dashboard`, `visualization.render.scene`,
  `visualization.render`, `visualization.export`). Each schema includes
  required/optional params with types, defaults, and descriptions. Enables
  downstream consumers to programmatically discover dashboard parameters.

#### Verified (stale audit items confirmed resolved)
- **Phase 3 transport encryption** (item 1): Shipped — `btsp/phase3.rs` with
  ChaCha20-Poly1305 AEAD, 13/13 ecosystem parity.
- **musl/winit threading panic** (item 2): Fixed — `with_any_thread(true)` in
  all 3 call sites (ui_mode, live_mode, backend/eframe). PG-40 + PG-48.
- **PT-04 HTML export** (item 3): Complete — `ExportFormat::Html` via
  `wrap_svg_in_html`, headless CLI + IPC + e2e tests green.
- **PT-06 push delivery** (item 4): Active — `callback_tx` wired in
  `UnixSocketServer::new_with_socket` via `spawn_push_delivery()`, live mode
  GUI broadcasts through same channel.

### TRUE PRIMAL Name Evolution — Capability-Based Language (May 3, 2026)

#### Changed
- **BTSP `EnforceBearDog` → `EnforceProvider`**: Renamed handshake policy enum
  variant to capability-based term. All doc comments and log messages evolved
  from "BearDog" to "security provider" across 8 BTSP files (types.rs, server.rs,
  json_line.rs, phase3.rs, error.rs, client.rs, mod.rs, tests.rs).
- **Audio backends**: "ToadStool" references evolved to `audio.play` capability
  provider language in socket.rs, direct.rs, network.rs, mod.rs.
- **Provenance trio**: `rhizoCrypt`/`sweetGrass`/`loamSpine` references in
  provenance_trio.rs evolved to capability-based terms (`dag.session`,
  `braid.create`, `spine.create` providers). Historical attribution in
  ipc_errors.rs and resilience.rs preserved as code provenance.
- **HTTP/TLS delegation**: "Songbird" references in http_client.rs,
  https_client.rs, connect.rs, biomeos_client.rs, stream.rs evolved to
  "TLS provider" / "ecosystem provider".
- **Scene signer**: "BearDog" references evolved to "security provider".
- **Visualization handler**: "toadStool Phase 2" evolved to "display capability
  Phase 2" in texture attach placeholder docs.
- **Trust adapter**: "temporary" comment evolved to proper API guidance pointing
  to `from_capability_spec()`.
- **README.md**: BTSP quality row updated from Phase 2 to Phase 3 with
  ChaCha20-Poly1305 and 13/13 ecosystem parity.

#### Verified
- Zero hardcoded primal names in production code (BearDog, ToadStool, Songbird
  only remain in test fixtures and historical code provenance comments).
- `cargo clippy --workspace --all-features`: 0 warnings.
- `cargo doc --workspace --no-deps` with `-D warnings`: 0 warnings.
- `cargo test --workspace --all-features`: 6,200+ passed, 0 failed.

### BTSP Phase 3 Transport Switch — 13/13 Ecosystem Parity (May 3, 2026)

#### Added
- **`btsp/phase3.rs`**: New module implementing ChaCha20-Poly1305 AEAD encrypted
  frame I/O for BTSP Phase 3. Includes `SessionKeys` (HKDF-SHA256 directional
  key derivation), `Phase3Session` (encrypt/decrypt), `read_encrypted_frame`,
  `write_encrypted_frame`, `handle_encrypted_stream`, and `try_phase3_negotiate`
  for post-handshake nonce exchange. 10 unit tests.
- **`HandshakeResult` struct** (types.rs): Bundles session_token + cipher +
  session_key from Phase 2 handshake for Phase 3 upgrade.
- **`KeyDerivationFailed` + `Phase3Crypto` error variants** (error.rs): Typed
  errors for HKDF and AEAD failures.
- **Dependencies**: `chacha20poly1305 0.10`, `hkdf 0.12`, `sha2 0.10`,
  `rand 0.8`, `zeroize 1` — all pure Rust, compatible with digest 0.10 ecosystem.

#### Changed
- **`server.rs` + `json_line.rs`**: Both handshake functions now return
  `HandshakeResult` including base64-decoded session_key from
  `btsp.session.verify`.
- **`unix_socket_server.rs`**: After handshake, checks if cipher is
  `chacha20-poly1305` and session_key is present. If so, upgrades connection to
  encrypted frame I/O via `try_phase3_upgrade_split`. Both UDS and TCP paths
  covered. Extracted `run_uds_handshake` helper for line-count compliance.
- **Wire format**: `[4B BE length][12B random nonce][ciphertext + 16B Poly1305 tag]`
  per ecosystem standard.

### Deep Debt Sweep — Idiomatic Rust Evolution (May 3, 2026)

#### Fixed
- **Clippy `--all-features` clean**: Fixed 25+ lints newly surfaced by running
  clippy with `--all-features` (previously CI only ran default features).
  - `map_unwrap_or`: `.map().unwrap_or()` → `.map_or()` / `.map_or_else()` /
    `.is_ok_and()` across 12 files (svg.rs, data_service.rs, detection.rs,
    methods.rs, proprioception.rs, gather.rs, startup_audio.rs, primitives.rs,
    provider_trait.rs, live_data, audio_discovery).
  - `duration_suboptimal_units`: `Duration::from_secs(60)` → `from_mins(1)`
    across 5 files (timeouts.rs, types.rs, provider_trait.rs,
    input_verification.rs, output_verification.rs, live_data).
  - `sort_by` → `sort_by_key` in 4 files (sensor_feed, timeline_view,
    trust_dashboard/compute, process_viewer_integration).
  - Stale `#[expect(dead_code)]` → `#[allow(dead_code)]` in motor_state.rs.
  - Trailing comma removal (dynamic_scenario_provider, process_viewer_integration).
- **Doc warnings**: Fixed 4 broken intra-doc links (TextureRegistry,
  InputAdapter, SocketBackend, DirectBackend) and 2 unclosed HTML tags.

#### Added
- **UniBin v1.1 `--port` flag**: Web and Headless modes now accept `--port`
  per the UniBin Architecture Standard. `--bind` takes precedence; `--port`
  resolves to `0.0.0.0:<PORT>`. New `resolve_bind()` helper and 4 tests.
- **CI `--all-features`**: clippy, test, and doc steps now use `--all-features`.
  Doc step added with `-D warnings` RUSTDOCFLAGS gate.

#### Removed
- **Dead `audio_web.rs`**: 301-line file using `web_audio_api` crate not in
  Cargo.toml, never wired into module tree. Deleted.

#### Changed
- **Hardcoded test ports evolved**: headless_mode.rs and web_mode.rs tests now
  use `constants::default_headless_bind()`, `DEFAULT_WEB_PORT`,
  `DEFAULT_LOOPBACK_HOST` instead of literal `"0.0.0.0:8080"` strings.
- **web/index.html**: "6 subcommands" → "7 subcommands".
- README.md quality table updated (coverage 85%, --all-features gates).

#### Verified
- `cargo fmt --check`: 0 violations.
- `cargo clippy --workspace --all-features -- -D warnings`: 0 warnings.
- `cargo test --workspace --all-features`: 6,200+ passed, 0 failed.
- `cargo doc --workspace --no-deps`: 0 warnings.
- `cargo llvm-cov --workspace --lib`: 85.2% line coverage.

### String Error Elimination — Typed Error Evolution (May 2, 2026)

#### Changed
- **provenance_trio.rs**: `send_rpc` evolved from `Result<Value, String>` to
  `Result<Value, ProvenanceRpcError>` (6 typed variants: Connect, Serialize, Io,
  Parse, RpcError, NoResult).
- **physics_bridge.rs**: 5 functions evolved from `Result<_, String>` to
  `ComputeBridgeError` (7 variants including recursive `Send` for IPC layering).
- **audio.rs** (IPC handler): `encode_wav_base64` evolved from `Result<String, String>`
  to `Result<String, WavEncodeError>` wrapping `hound::Error`.
- **graph_builder/builder.rs**: `add_edge` evolved from `Result<(), String>` to
  `Result<(), GraphEdgeError>` (SourceNotFound, TargetNotFound, Duplicate).
- **event.rs**: `EventBus::broadcast` evolved from `Result<usize, String>` to
  `Result<usize, broadcast::error::SendError<EngineEvent>>` (direct tokio type).
- **capability_taxonomy.rs**: `FromStr::Err` evolved from `String` to
  `ParseCapabilityError` typed error.
- **biomeos_discovery/backend.rs**: `connect_and_forward` evolved from
  `Result<(), String>` to `WebSocketBridgeError` (4 variants).
- **status_reporter/reporter.rs**: `get_status_json` evolved from
  `Result<String, String>` to `Result<String, serde_json::Error>`.
- **startup_audio.rs**: 4 functions evolved from `Result<(), String>` to
  `StartupAudioError` (AudioCanvas, FileRead, Decode variants).
- **data_source.rs**: 3 functions evolved from `Result<_, String>` to
  `DataSourceError` (Discovery, Topology, LockPoisoned).
- **sandbox_provider.rs**: 3 functions evolved from `Result<_, String>` to
  `SandboxError` (NotFound, Read, Parse, DirNotFound, CurrentDir).
- **audio/backends/network.rs**: `send_play_request` evolved from
  `Result<(), String>` to `NetworkAudioError` (5 variants).
- **tool_integration.rs**: `ToolPanel::handle_action` evolved from
  `Result<(), String>` to `Result<(), ToolActionError>`.

#### Verified
- `cargo clippy`: 0 warnings.
- `cargo fmt`: 0 violations.
- `cargo test --workspace --all-features`: 6,191 passed, 0 failed.
- `cargo deny check bans`: passes.
- Zero `Result<_, String>` remaining in IPC, bridge, or public API surfaces.

### primalSpring Phase 56 Audit Response (May 1, 2026)

#### Fixed
- **PG-48**: Verified musl `live` mode panic already resolved (`with_any_thread(true)` on
  X11+Wayland across `ui_mode.rs`, `live_mode.rs`, and `backend/eframe.rs`).
- **GAP-12**: Added wire-level JSON-RPC schema documentation for `visualization.render.dashboard`
  (required: `session_id`, `title`, `bindings`; optional with defaults: `domain`, `modality`,
  `max_columns`). Full request/response examples and error code table.

#### Changed
- **deny.toml**: Added `async-trait` to `[bans] deny` with wrappers for transitive deps
  (`axum`, `axum-core`, `opentelemetry_sdk`). Prevents regression to pre-edition-2024 patterns.
- **BTSP Phase 2 → Phase 2 in README**: Quality table now reflects operational Phase 2
  status (typed `BtspHandshakeError`, BearDog provider delegation, NULL cipher handshake).

#### Verified
- `cargo deny check bans`: passes (interstadial quality gate).
- `cargo clippy`: 0 warnings.
- `cargo fmt`: 0 violations.
- `cargo test --workspace --all-features`: 6,191 passed, 0 failed.
- `cargo doc`: 0 warnings.
- Edition 2024, `async-trait` eliminated (zero direct usage).
- BTSP Phase 2 operational (20+ handshake tests).

### Phase 56: Desktop NUCLEUS Gap Resolution (April 29, 2026)

#### Fixed
- **GAP-01 (P1)**: `RegistrationClient` now reads `DISCOVERY_SOCKET` env var
  as highest-priority override for heartbeat/registration target. Falls back to
  `DISCOVERY_SERVICE_SOCKET` basename resolution. Heartbeat task uses exponential
  backoff (2^n × interval, capped at 64×) instead of fixed-interval on failure.
- **Motor P0**: Live mode motor channel was a dead end — IPC motor commands went
  to a logging thread, never reaching the GUI. `run_on_main_thread` now passes the
  IPC motor channel directly into `PetalTongueApp::replace_motor_channel`, so
  `motor.set_panel`, `motor.set_zoom`, `motor.set_awakening` etc. are applied
  every frame by `drain_motor_commands`.

#### Added
- **`motor.panel.update`**: New IPC method for compositions to push content to
  named panels (title + JSON payload). Backed by `PanelContentStore`.
- **`motor.notification`**: New IPC method for compositions to display
  notifications (level, message, optional auto-dismiss duration). Backed by
  `NotificationQueue`.
- **`DISCOVERY_SOCKET`** env var documented in `ENV_VARS.md`.
- 9 new tests (motor panel update, notification, discovery socket override,
  panel content store, notification queue).

#### Verified
- **GAP-17**: `visualization-{family}.sock` symlink is already created by
  `UnixSocketServer::start` via `btsp::domain_symlink_filename`. No code change
  needed; symlink confirmed functional with `FAMILY_ID=desktop-nucleus`.

### Deep Debt Audit: Workspace Dependency Consolidation (April 28, 2026)

#### Changed
- **15 crates consolidated to workspace dependencies**: `futures-util`, `crossterm`,
  `terminal_size`, `tiny-skia`, `epaint`, `png`, `svg`, `indexmap`, `colored`, `socket2`,
  `dashmap`, `lru`, `ron`, `ratatui`, `symphonia` — all moved from per-crate version pins
  to `{ workspace = true }` in `[workspace.dependencies]`.
- **Telemetry fallback path**: `/tmp/petaltongue-telemetry` in `jsonl_provider.rs` extracted
  to `DEFAULT_TELEMETRY_FALLBACK_DIR` constant in `petal-tongue-core`.
- **Root `png` optional dep**: aligned to workspace reference.

### Phase 55: Awakening Evolution + Scene Signing + Sensor Stream (April 28, 2026)

#### Changed
- **Awakening default changed to OFF**: `AWAKENING_ENABLED` defaults to `false` (was `true`).
  Compositions invoke awakening via new `motor.set_awakening` IPC method instead of getting
  hardcoded defaults. Standalone `ui` mode users set `AWAKENING_ENABLED=true` or use scenario config.
- **`SetAwakening` motor handler**: now supports both `start()` and `skip()` — compositions can
  enable or disable awakening at any time via IPC.

#### Added
- **Scene push signing** (`SceneSigner`): BLAKE3 keyed-hash integrity signatures for scene graphs.
  Uses `PETALTONGUE_SCENE_KEY` env var (hex-encoded 32-byte visualization purpose key per NUCLEUS
  Two-Tier Crypto Model). Scene push responses include `signed: bool` and optional `signature` field.
- **`visualization.scene.verify` IPC method**: compositions verify stored scene integrity by providing
  `session_id` and `signature`.
- **`motor.set_awakening` IPC method**: compositions control awakening overlay on/off via JSON-RPC.
- **Sensor stream new event types**: `focus_gained`, `focus_lost`, `window_resize`, `text_input`
  added to `SensorEventIpc`. Focus and text events wired in `sensor_feed.rs` egui collection.
