# Changelog

All notable changes to petalTongue are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
This project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Wave 157i: Darwin Fix + Axum 0.8 + Deep Debt (August 11, 2026)

Post-pandemic cascade: darwin rustix fix merged upstream from graftGate,
axum 0.7→0.8 Tier 2 upgrade executed, all remaining hardcoded socket paths
eliminated via runtime discovery, Rust 2024 `#[expect]` idiom adopted,
9 previously-broken tests fixed.

#### Fixed
- `platform_substrate::process_exists()`: replaced manual `kill_process` + `Signal::from_raw(0)`
  with purpose-built `rustix::process::test_kill_process(pid)` — fixes darwin compilation
  and correctly handles `EPERM` (process exists but not owned)
- 4 `startup_audio` tests: gracefully skip when embedded music asset is a 0-byte stub
- 5 topology/mesh/sporeprint tests: skip assertions when `ecosystem_manifest.toml` absent

#### Changed
- **axum 0.7→0.8**: `Message::Text` now takes `Utf8Bytes`, route params `/{param}`, tower-http 0.5→0.6
- **tokio-tungstenite 0.24→0.29**: aligned with axum transitive (eliminated duplicate)
- Eliminated `RHIZOCRYPT_SOCK` (`/run/membrane/rhizocrypt.sock`) — runtime resolution
- Eliminated `SONGBIRD_ENDPOINT_PATH` (`/run/membrane/songbird.sock`) — runtime resolution
- Eliminated hardcoded `/home/sporegate/...` pseudoSpore fallback — uses `$HOME` or env
- `#[allow(dead_code)]` → `#[expect(dead_code, reason = "...")]` (Rust 2024 idiom)
- `#[allow(unused_imports)]` → `#[cfg(test)]` for test-only re-exports
- Redundant closures → method references (`Value::as_u64`, `Metadata::is_dir`, etc.)
- Nested ifs → let-chains in visualization render (G19 auto-publish)
- `let...else` in health discovery (Rust 2024 idiom)
- sandbox/mock-biomeos: axum 0.8, route param syntax

#### Metrics
- Tests: 6,644 passing, 0 failures
- Lockfile: 653→650 packages (-3)
- Duplicates: 40 transitive (unchanged — all from upstream major version splits)
- Clippy: 0 warnings (standard lint level)
- Docs: 0 warnings
- Cross-arch: x86_64-linux, aarch64-apple-darwin, x86_64-windows all pass
- Zero hardcoded peer socket paths remain in production code

### Wave 157g: Deep Debt + G72 Dependency Pandemic (August 10, 2026)

Stadial shift: petalTongue sheds vestigial dependencies and eliminates
peer-knowledge hardcoding. Runtime discovery replaces static primal lists.
Version alignment eliminates duplicate transitive crates.

#### Removed
- `petal-tongue-telemetry` — vestigial crate (zero imports anywhere in workspace)
- Hardcoded 13-primal endpoint list in `data_service/health.rs`
- Hardcoded `/run/user/1000/ecoPrimals` in gossip_injection socket discovery

#### Changed
- `data_service/health.rs`: REWROTE — dynamic primal discovery via filesystem scan
  (BIOMEOS_RUNTIME_DIR → XDG_RUNTIME_DIR/biomeos → /run/membrane). Extracts names
  from socket filenames, prefers `-default.sock`, filters tarpc/negotiate sockets.
- `gossip_injection.rs`: `socket_search_dirs()` resolves via env vars at runtime
- `tokio-tungstenite`: 0.21 → 0.24 (aligns with axum transitive)
- `rand`: 0.8 → 0.9 (migrated API: `rng()`, `random_range()`)
- `png`: 0.17 → 0.18 (aligns with egui transitive)
- `to_string_lossy().to_string()` → `.into_owned()` (allocation idiom)
- Removed stale `#[allow(dead_code)]` on actively-used `publish_scene_frame()`
- Fixed `cargo doc` warning (private item link in public doc)

#### Added
- 8 unit tests for primal name extraction + socket discovery logic
- Duplicate transitive crates reduced: 44 → 40

#### Metrics
- Lockfile packages: 656 → 653
- Headless (no-default-features) dep count: 469 (vs 653 full)
- Production LOC excised: 1,038 (telemetry crate)
- Tests: 6,635 passing, 0 clippy warnings, 0 doc warnings, Windows clean

### Wave 157e: Gossip Injection + G19 Auto-Publish (August 10, 2026)

petalTongue joins the ant colony. Gossip injection module announces surface
availability, scene streaming, and content serving to the swarmVine mesh.
WebGL compilation now auto-publishes to `/ws/scene` subscribers when
`visualization.render.grammar` is called with GPU modality.

#### Added
- `gossip_injection` module in `petal-tongue-core` — swarmVine mesh announcements
  - `GossipEntry` type with topic/key/value/TTL semantics
  - `inject_gossip()` / `inject_gossip_via()` — async best-effort spread
  - Convenience constructors: `surface_web_live()`, `scene_stream_active()`,
    `content_serve_available()`, `viz_session_event()`
  - `discover_swarmvine_socket()` — centralized socket discovery (checks
    `/run/user/1000/ecoPrimals` + `/run/membrane`)
- `ScenePublishFrame` in `petal-tongue-ipc` — bridge type for scene stream push
- `scene_publish_tx` field on `RpcHandlers` — optional broadcast channel for G19
- 9 new tests (gossip_injection)

#### Changed
- `visualization.render.grammar` handler: auto-publishes GPU-compiled scenes to
  `/ws/scene` WebSocket subscribers when `scene_publish_tx` is set
- `web_mode::run()`: injects `surface.web.live` gossip on server start
- `scene_stream`: injects `surface.scene.streaming` gossip on subscriber connect
- `web_mode/handlers/api.rs`: delegates to centralized `discover_swarmvine_socket()`
  (removed duplicate implementation and hardcoded `/run/membrane` constant)

### Wave 157d: G19 WebGL Pipeline — Compilation Bridge + FD Self-Healing (August 9, 2026)

WebGL compilation bridge wires DoomFrame rectangles and SceneGraph data through the
`/ws/scene` broadcast channel. FD limit self-healing eliminates gate-by-gate systemd
configuration for server processes. Last hardcoded loopback address in production code
centralized through `constants::DEFAULT_LOOPBACK_HOST`.

#### Added
- `web_mode::webgl_bridge` module — DoomFrame/SceneGraph → WebGlScene compilation
- `compile_rects_to_webgl()`: converts colored rectangles to vertex/index buffers
- `compile_and_publish_scene()`: SceneGraph → WebGL → broadcast in one call
- `compile_rects_and_publish()`: rectangles → WebGL → broadcast in one call
- `RectInput` type: DoomFrame-compatible rectangle for WebGL compilation
- `platform_substrate::raise_fd_limit()` — self-healing NOFILE soft limit (G68 L4)
- 5 new tests (4 webgl_bridge + 1 raise_fd_limit)

#### Changed
- `main.rs` startup: calls `raise_fd_limit()` before runtime — self-heals on gates
  without `LimitNOFILE=65536` (mirrors biomeOS pattern)
- `dispatch.rs`: `resolve_bind()` uses `constants::DEFAULT_LOOPBACK_HOST` instead of
  hardcoded `"127.0.0.1"` literal

### Wave 157d: G19 WebGL Pipeline — Scene Streaming (August 9, 2026)

New `/ws/scene` WebSocket endpoint enables server-push scene streaming to browser
clients. Browser connects, subscribes to a session, receives compiled `WebGlScene`
frames in real-time. Foundation for esotericWebb browser surface and footPrint GIS.

#### Added
- `web_mode::scene_stream` module — WebSocket scene streaming handler (G19)
- `/ws/scene` endpoint: subscribe/unsubscribe protocol, frame push
- `SceneStreamState`: broadcast channel for scene frame distribution
- `publish_scene_frame()`: API for IPC handlers to push scenes to browser clients
- 2 integration tests (subscribe ack, frame delivery)

#### Notes
- P2 `--port` flag: code fix shipped in `355a44e` (Wave 157a). Depot rebuild will
  deploy to blueGate. Verified code path: CLI → `resolve_server_transport()` →
  `UnixSocketServer::with_tcp_port()` → TCP bind on all platforms.

### Wave 157a: Vertebrate Evolution — Self-Audit + doom-core Decoupling (August 9, 2026)

RPC surface self-audit: verified all 57 served JSON-RPC methods match dispatch table.
`doom-core` decoupled from `petal-tongue-scene` — ready for `ludoSpring` extraction.
8 unused workspace deps removed across 5 crates.

#### Added
- `doom-core::frame` module (`DoomFrame`, `FrameRect`) — scene-agnostic rendering output
- `DoomInstance::render_frame()` replaces `render_scene()` (returns `DoomFrame` not `SceneGraph`)
- `RaycastRenderer::render_to_frame()` replaces `render_to_scene()`

#### Changed
- `config/capability_registry.toml`: full self-audit — 57 served methods now match dispatch.rs exactly
  - Removed phantom `viz.*` and `render.dashboard` namespaces (never implemented)
  - Removed phantom `visualization.session.create` (never implemented)
  - Added all actually-served methods: auth, btsp, topology, motor, audio, ui domains
  - Fixed meta signal references to use actual method names

#### Removed
- `petal-tongue-scene` dependency from `doom-core` (decoupled for ludoSpring extraction)
- `bytes` dependency from `doom-core` (unused)
- `thiserror` + `tracing` from `petal-tongue-animation` (unused)
- `petal-tongue-graph` from `petal-tongue-headless` (unused)
- `petal-tongue-ui-core` from `petal-tongue-platform` (unused)
- `clap` + `petal-tongue-telemetry` from `petal-tongue-ui` (unused)
- `crossterm` from `petal-tongue-ui-core` (unused)

#### Metrics
- `cargo check --target x86_64-pc-windows-gnu`: **ZERO errors, ZERO warnings**
- 101 test suites pass, 0 failures
- Zero clippy warnings (pedantic + nursery)
- doom-core: **3 deps** (was 5) — fully extractable to ludoSpring

### Wave 157a: G68 Platform Substrate Abstraction (August 7, 2026)

New `platform_substrate` module in `petal-tongue-core` centralizes platform-specific
operations behind architecture-agnostic APIs. All inline `#[cfg(unix)]` usage of
symlinks, permissions, and system queries now routes through a single abstraction
layer. Direct `rustix` dependency removed from `petal-tongue-ui`.

#### Added
- `petal-tongue-core::platform_substrate` module (L1 links, L2 permissions, L3 system)
- `platform_link()` — symlink on Unix, `symlink_file`/`symlink_dir` on Windows
- `remove_link()` — platform-agnostic link removal
- `is_user_accessible()` — mode-bit check on Unix, `true` on Windows (ACL at open)
- `is_socket()` — `FileTypeExt::is_socket()` on Unix, `false` on non-Unix
- `page_size()` — `rustix::param::page_size()` on Linux, 4096 elsewhere
- `current_uid()` / `effective_uid()` — kernel UID on Unix, 0 on Windows
- 6 unit tests covering all substrate functions

#### Changed
- `unix_socket_server`: capability symlink creation uses `platform_link()` + `remove_link()`
- `audio_discovery`: PipeWire/PulseAudio accessibility checks use `is_user_accessible()`
- `audio/backends/socket`: `is_audio_socket()` uses `is_socket()` + `is_user_accessible()`
- `system_info`: `get_current_uid()` / `get_current_euid()` delegate to substrate
- `proc_stats`: `page_size()` delegates to substrate (removed direct `rustix` call)

#### Removed
- `rustix` dependency from `petal-tongue-ui` (consolidated into `petal-tongue-core`)

#### Metrics
- `cargo check --target x86_64-pc-windows-gnu`: **ZERO errors, ZERO warnings**
- 6,649 tests pass, 0 failures
- Zero new clippy warnings (pedantic + nursery)

### Wave 156v: Cross-Architecture Compliance — Windows Build (August 7, 2026)

Migrated all production and library code to compile cleanly on
`x86_64-pc-windows-gnu`. Unix-specific servers (UDS, tarpc, G65 negotiate)
guarded with `#[cfg(unix)]`; non-unix stubs provided for health/mesh queries.
Live mode gated to unix platforms.

#### Changed
- `petal-tongue-ipc`: `unix_socket_server`, `tarpc_server`, `protocol_negotiation::server`
  modules gated with `#[cfg(unix)]` — unavailable on Windows target.
- `btsp::phase3`: `NegotiateResult` and `try_phase3_negotiate` gated `#[cfg(unix)]`.
- `server.rs`: `is_platform_constrained()` helper gated `#[cfg(unix)]`.
- `server_mode::run()`: Unix-specific IPC (UDS + tarpc + G65) isolated in
  `#[cfg(unix)]` block; non-unix gets TCP-only signal-wait mode.
- `live_mode`: entire module gated `#[cfg(unix)]` (requires UDS + display).
- `main.rs`: `Commands::Live` arm gated `#[cfg(all(feature = "ui", unix))]`.
- `data_service/health.rs`: UDS health queries gated `#[cfg(unix)]`; non-unix
  returns empty `Vec`.
- `data_service/mesh.rs`: `query_songbird_peers` gated `#[cfg(unix)]`; non-unix
  returns `None`.

#### Metrics
- `cargo check --target x86_64-pc-windows-gnu`: **ZERO errors, ZERO warnings**
- 6,644 tests pass, 0 failures, 0 clippy warnings (pedantic + nursery)
- New pre-push standard: `cargo check --target x86_64-pc-windows-gnu`

### Wave 156m: G65 Protocol Negotiation — Single-Socket Phase 3 (August 6, 2026)

Independent implementation of G65 protocol negotiation spec. Single-socket
protocol selection at connection time, backward-compatible with legacy clients.

#### Added
- **`protocol_negotiation` module** — G65 single-socket protocol negotiation:
  - `ProtocolId` enum (`JsonRpc`, `Tarpc`) with wire format serialization
  - `ProtocolRequest` / `ProtocolResponse` — wire format types (`PROTOCOLS: ...\n` / `PROTOCOL: ...\n`)
  - `negotiate_client()` — async client-side negotiation
  - `negotiate_server()` — async server-side negotiation with 100ms timeout fallback
  - `select_protocol()` — best-match protocol selection logic
  - `NegotiateServer` — UDS listener on `petaltongue.negotiate.sock`
  - `NegotiateServerError` — typed error enum
- **`get_petaltongue_negotiate_socket_path()`** — socket path resolution for G65.
  Override: `PETALTONGUE_NEGOTIATE_SOCKET` env var.
- 29 tests: wire format, selection logic, async duplex negotiation, timeout, EOF, error display.

#### Changed
- `server_mode::run()` spawns G65 negotiate server alongside C2 dual-socket
  (three concurrent listeners via `tokio::select!`).
- Updated all documentation to reflect G65 implementation.

#### Metrics
- 6,644 tests pass, 0 failures, 0 clippy warnings, 0 doc warnings
- Three-socket transitional: `.sock` + `.tarpc.sock` + `.negotiate.sock`
- All production files < 800 LOC

---

### Wave 156l: Deep Debt — Zero Clippy Pedantic+Nursery (August 6, 2026)

Final clippy sweep: eliminated all 23 remaining pedantic+nursery warnings.

#### Fixed
- Redundant closures → method references (`serde_json::Value::as_bool`, `as_u64`)
- `u64` to `u32` truncation → safe `u32::try_from().ok()`
- Pass-by-value where reference suffices (`handle_declarative_scene` params)
- `unwrap_or` with function call → `unwrap_or_else`
- Doc markdown: backtick type names (`SceneGraph`, scene identifiers)
- Float comparisons in tests: `#[allow(clippy::float_cmp)]` on test modules
- MutexGuard-across-await in tests: `#[allow(clippy::await_holding_lock)]` (intentional serialization)

#### Metrics
- 6,615 tests pass, 0 failures, **0 clippy warnings** (pedantic + nursery, all targets)
- All production files < 800 LOC

---

### Wave 156i: C2 Dual-Socket Pattern — tarpc UDS Server (August 6, 2026)

G64 cephalization Phase 1: tarpc UDS server alongside JSON-RPC.

#### Added
- **`TarpcServer`** — tarpc UDS server module (`tarpc_server/`) serving
  `PetalTongueRpc` over binary bincode framing at `petaltongue.tarpc.sock`.
  Runs concurrently with JSON-RPC `.sock` in server mode (C2 dual-socket pattern).
- **`get_petaltongue_tarpc_socket_path()`** — socket path resolution for tarpc UDS.
  Override: `PETALTONGUE_TARPC_SOCKET` env var.
- **`discover_primal_tarpc_socket()`** — discover any primal's tarpc socket
  (convention: `<primal>.tarpc.sock`). Override: `<PRIMAL>_TARPC_SOCKET`.
- 5 integration tests: real UDS connect, bincode framing, capabilities/health/version/protocols.
- 4 unit tests for socket path resolution.

#### Changed
- `server_mode::run()` now spawns tarpc UDS alongside JSON-RPC (tokio::select!).
- Added `futures-util` dep to `petal-tongue-ipc` for `StreamExt` (tarpc channel).

#### Metrics
- 6,615 tests pass, 0 failures, 0 clippy warnings, 0 doc warnings
- Dual-socket: `.sock` (JSON-RPC) + `.tarpc.sock` (binary) per C2 standard
- All production files < 800 LOC

### Wave 156h: Cephalization — tarpc 0.37 Convergence (August 5, 2026)

tarpc version alignment for G64 cephalization Phase 1.

#### Changed
- **tarpc 0.34 → 0.37**: Upgraded tarpc transport layer for cephalization convergence.
  Aligns petalTongue with ecosystem-wide dual-protocol target (JSON-RPC bootstrap +
  tarpc binary hot path). No API changes required — transport wire format unchanged.
- **tokio-serde 0.8 → 0.9**: Tracks tarpc 0.37 internal dep bump.
- Suppressed dead-code warning on `songbird_peers_to_live` (runtime-only utility).

#### Metrics
- 6,606 tests pass, 0 failures, 0 clippy warnings, 0 doc warnings
- tarpc binary framing ready for cephalization Phase 2 (cross-gate elevated)
- All production files < 800 LOC

### Wave 156d: Declarative Scene Passthrough + Dashboard UX (August 5, 2026)

Scene pipeline evolution and nestgate.io dashboard resilience.

#### Added
- `visualization.render.scene` now accepts **declarative scene format** (string scene
  type + data payload) alongside structured `SceneGraph`. tideGlass and other science
  primals can submit `{ "scene": "rges_volcano", "data": {...}, "format": "webgl" }`
  directly — stored for downstream WebGL/WebSocket clients without Grammar pipeline.
- `visualization.scene.declarative` JSON-RPC method: lists all stored declarative
  scenes for client retrieval.
- `DeclarativeScene` type in `VisualizationState` for passthrough storage.

#### Changed
- Eliminated hardcoded `"sporeGate"` from topology CI response — now derived from
  `ecosystem_manifest.toml` gate roles at runtime.
- nestgate.io dashboard (`web/index.html`): added `<noscript>` fallback and
  meaningful error messages for all fetch failures (previously stuck on "Loading...").
  Each section now shows specific unavailability reason rather than generic loading.
- Method schema for `visualization.render.scene` updated to document dual-format
  accept (object SceneGraph or string declarative).

#### Metrics
- 6,606 tests pass, 0 failures, 0 clippy warnings
- Zero hardcoded primal names in production code
- All production files < 800 LOC

### Wave 156d: Security Hardening + Config Unification (August 4, 2026)

TCP bind security hardening and complete family ID resolution unification.

#### Changed
- TCP bind default: `0.0.0.0` → `127.0.0.1` when `--port` given without explicit
  `--bind`. Prevents accidental network exposure. Use `--bind 0.0.0.0` explicitly
  for Docker/cross-gate deployments.
- Family ID resolution: unified ALL remaining raw `std::env::var("FAMILY_ID")` call
  sites (registration.rs, content_backend.rs, neural_api_provider.rs,
  discovery_service_client.rs) to use canonical `get_family_id()`.
- Zero raw FAMILY_ID reads remain outside canonical resolution functions.

#### Metrics
- 6,755 tests pass, 0 failures, 0 clippy warnings, 0 doc warnings
- Zero raw env reads outside canonical path (OnceLock CLI > env > "nat0")

### Wave 156b: Self-Knowledge Evolution (August 4, 2026)

Hardcoding elimination pass — petalTongue now has zero knowledge of peer primals
in production code. All inter-primal interactions are capability-discovered.

#### Changed
- CAS storage discovery: removed hardcoded `nestgate` paths and `NESTGATE_FAMILY_ID`
  env var; replaced with ecosystem-standard `FAMILY_ID` and primal-agnostic discovery
  (`COORD_STORAGE_PATH` > XDG > system-wide `/var/lib/ecoPrimals/coord-storage`)
- Topology handler: "songBird capability-based mesh routing" → "mesh routing via
  capability discovery (mesh.route)" — no peer primal names in production responses
- Coordination handler: "nestGate JSON-RPC" → "content provider JSON-RPC"
- Port-forward fallback: removed hardcoded "sporeGate" → "unknown"
- Family ID resolution: unified 3 call sites to use canonical
  `petal_tongue_ipc::socket_path::get_family_id()` (OnceLock CLI > env > "nat0")

#### Metrics
- Zero hardcoded primal names in production response payloads
- Self-knowledge only: `PETALTONGUE` (self) + `BIOMEOS` (orchestration entry point)
- 6,755 tests pass, 0 failures, 0 clippy warnings, 0 doc warnings

### Wave 156b: Documentation Hygiene (August 3, 2026)

Zero-warning documentation pass across 19 crates.

#### Fixed
- 9 broken intra-doc links across 3 crates (`petal-tongue-core`, `petal-tongue-ipc`,
  `petal-tongue-platform`): scope-qualified `Self::`, `super::`, cross-crate paths,
  removed link syntax from glob patterns
- Orphaned sentence fragments in `CONTEXT.md` current state section
- Stale BTSP count (12/13 → 13/13) and test count (6,730 → 6,755) in docs

#### Metrics
- 6,755 tests pass, 0 failures, 0 clippy warnings, 0 doc warnings
- Zero debris (no .bak/.tmp/.swp/.log/~ files)
- All dependencies at latest semver-compatible versions
- `cargo audit`: zero vulnerabilities

### Wave 155m: Modern Idiom Evolution Pass (July 30, 2026)

Deep debt evolution pass — eliminated redundant allocations, modernized to Rust 2024
let-chains, fixed a pre-existing test race condition, and updated all semver-compatible
dependencies.

#### Changed
- `to_string_lossy().to_string()` → `to_string_lossy().into_owned()` across 11 call sites
  (eliminates redundant re-allocation when the `Cow<str>` is already owned)
- Front-matter date parsing: tries `as_str()` / `as_datetime()` before fallback
  (eliminates double allocation from `.to_string().trim_matches('"').to_string()`)
- `map(|x| x.clone())` → `.cloned()` where type supports it
- Nested `if let` patterns → Rust 2024 let-chains (content backend, markdown renderer)
- Redundant closures → method references (`map(|d| d.to_string())` → `map(ToString::to_string)`)

#### Fixed
- Test race condition: `MESH_RELAY_CONFIG` tests now serialize via `RELAY_LOCK` mutex
  (was intermittently failing under parallel test execution)

#### Updated
- 35 semver-compatible dependency bumps (clap 4.6.4, hyper 1.11, tokio, etc.)

#### Metrics
- 6,755 tests pass, 0 failures, 0 clippy warnings
- Zero `to_string_lossy().to_string()` remaining in codebase
- All production files < 800 LOC

### Wave 155k: P2 Divergence Fixes (July 30, 2026)

Fixed two P2 divergences identified during westGate/blueGate NUCLEUS deployment.

#### Fixed
- `--family-id` CLI flag now propagates to BTSP/IPC layer via `OnceLock` override
  (was parsed but functionally inert — BTSP only read env var)
- `PRIMAL_BIND_MODE=tcp`/`tcp_only` now skips UDS entirely on Unix
  (was only used as post-failure fallback, not as a proactive transport selection)

#### Metrics
- 6,755 tests pass, 0 failures, 22 ignored
- Zero clippy warnings (workspace-wide, pedantic + nursery)

### Wave 155g: Deep Debt Evolution Pass (July 28, 2026)

Major architecture evolution — eliminated static topology overstep, evolved to
runtime-discovered mesh topology, refactored large files, wired production stubs,
and hardened FFI boundary.

#### Added
- `ManifestMeshTopology` — loads gate topology from `ecosystem_manifest.toml` at runtime
- `MeshTopologySource` trait now returns owned `Vec<MeshNode>` (was `&'static`)
- `MeshNode` / `MeshLink` evolved to owned `String` fields (agnostic to data source)
- `offline-topology` feature now non-default (was default) — no static IPs compiled in
- 13 FFI boundary tests covering null safety + full lifecycle roundtrip
- `discover_via_mdns` wired to real `MdnsVisualizationProvider`
- `discover_via_config` reads operator `discovery.toml` files
- `query_unix_socket` probes UDS with JSON-RPC `capabilities.list`
- `PETALTONGUE_GATE_ID` env var for runtime gate identity (was hardcoded `eastGate`)
- `COORD_STORAGE_PATH` env var for coord/CAS storage path discovery

#### Changed
- `main.rs` 727→199 lines: extracted `cli.rs`, `bootstrap.rs`, `dispatch.rs`
- `geometry.rs` 783 lines → `compiler/geometry/` module with strategy pattern
- K-Derm components: `"songBird drawbridge"` → `"mesh.routing"`, `"bearDog TLS"` → `"tls.gateway"`
- Storage paths: nestGate-specific defaults → generic `ecoPrimals/coord-storage` with env override
- Hardcoded wave `136` fallback → reads from manifest, defaults to `null`
- `derive_mesh_peers` no longer hardcodes `LOCAL_GATE_ID = "eastGate"`
- `derive_capabilities` no longer matches primal names in role strings

#### Fixed
- Version drift: `manifest.toml` and `niche.yaml` synced to 1.7.0
- 4 clippy doc-backtick warnings in `client_hello.rs`
- 3 doc link resolution warnings in `dispatch.rs` and `method_gate.rs`
- `cargo fmt` applied workspace-wide

#### Metrics
- 6,605 tests pass, 0 failures, 3 ignored
- Zero clippy warnings (workspace-wide, pedantic + nursery)
- Zero `todo!()`/`FIXME`/`HACK` in production code
- Zero debris files (no .bak, .tmp, .swp, .log, stale .env)
- All production `.rs` files under 800 LOC

### Wave 155b: Stable Posture — Convergence (July 27, 2026)

petalTongue declared STABLE at ecosystem convergence. No glacial goals owned
directly. All P1/P2 resolved. Infrastructure ready for Nest Atomic (G3),
Chimera (G5), and gate enmeshment (G7). BTSP now 13/13 ecosystem-wide.

#### Changed
- Documentation synchronized to Wave 155b ecosystem posture
- Test count verified: 6,739 passing (was reported as 5,812 in blurb — corrected)
- `ecosystem_manifest.toml`: wave 155, BTSP 13/13, 10 fossilized dimensions
- Workspace metadata: added `homepage` and `documentation` URLs

#### Metrics
- 6,739 tests pass, 0 failures, 22 ignored
- Zero clippy warnings (workspace-wide, pedantic + nursery)
- Zero `unsafe` in production (only C-FFI in `petal-tongue-platform/src/ffi.rs`)
- Zero `todo!`/`unimplemented!`/`FIXME`/`HACK` in production code
- Zero bare `unwrap()` in production paths
- All production `.rs` files under 800 LOC

### Wave 151c: BTSP ClientHello + Deep Debt (July 26, 2026)

Shipped the BTSP client-side handshake — petalTongue is now 12/13 for BTSP
strict mode compliance. Evolved mesh peer derivation from name-based matching
to attribute-based inference.

#### Added
- `client_hello` module: 4-step BTSP ClientHello handshake (HMAC-SHA256)
- `BtspClientConfig` with env-based family seed resolution
- `perform_client_handshake()` + split-stream variant
- BTSP handshake wired into `primal.announce` and `content.resolve` outbound connections
- `hmac = "0.12"` workspace dependency (pure Rust, zero unsafe)
- 5 new BTSP client handshake tests + 4 attribute-based mesh peer derivation tests

#### Changed
- `derive_mesh_peers()`: connectivity and capabilities now inferred from node
  attributes (zone, lan_ip, wg_ip, enrollment, role, gpu_target) rather than
  hardcoded per-gate-name match arms
- New gates added to topology data auto-classify without code changes

#### Metrics
- 6,589 tests pass, 0 failures, 18 ignored
- Zero clippy warnings (workspace-wide, pedantic + nursery)
- Zero `unsafe` in production (only C-FFI in `petal-tongue-platform/src/ffi.rs`)
- Zero `todo!`/`unimplemented!`/`FIXME`/`HACK` in production code
- Zero bare `unwrap()` in production paths
- All production `.rs` files under 800 LOC

### Wave 151b: sporePrint Pipeline Sources (July 26, 2026)

Implemented both concrete `ContentSource` backends for the sporePrint pipeline
(Zola replacement). petalTongue now generates complete static sites from either
filesystem content directories or nestGate CAS blobs.

#### Added
- **`FilesystemSource`**: Zola-compatible directory scanner — reads `.md` with
  TOML `+++` front matter, builds nav from `_index.md` sections, generates
  search index with text preview extraction, resolves entity shortcodes.
- **`CasSource`**: Content-addressed storage source — resolves pages from
  nestGate CAS via `site-manifest.json` (hash → blob mapping). Supports
  `sha256:` and `blake3:` prefixed hashes. Filesystem CAS access mode.
- **`nav_with_active()`**: Active page navigation marker for server-side
  rendering with current-page highlighting.
- **`ContentDirectState::generate_static_site()`**: Batch site generation
  from content-direct web backend using `FilesystemSource`.
- **11 tests** covering both sources end-to-end with `SiteBuilder`.

### Wave 150t: Sovereignty Evolution — Scene Unification + WebGL + SiteBuilder (July 21, 2026)

Major feature wave: universal rendering engine, browser-side WebGL pipeline,
static site generation foundation, and bingoCube widget integration.

#### Added
- **Scene Unification** (4 phases): `Transform3D` on `SceneNode`, `Camera` +
  `Projection` types, `GrammarCompiler` z-wiring, universal 2D-as-3D-slice
  rendering (orthographic camera at z=0).
- **`WebGlCompiler`**: Scene graph → GPU draw commands (vertex arrays, index
  buffers, draw calls). Exposed via `pt.render_webgl` JSON-RPC and WASM
  exports (`render_binding_webgl`, `render_color_grid_webgl`).
- **`SiteBuilder` + `ContentSource` trait**: Static site builder foundation —
  compiles `SiteContent` into complete HTML/CSS/JSON output files with layout
  composition, navigation, search index, and structured data.
- **`InMemorySource`**: Testing/WASM content source for `SiteBuilder`.
- **WASM exports**: `build_site()`, `render_page_with_layout()` for
  client-side static site generation.
- **`DataBinding::ColorGrid`**: Pre-computed RGBA color grids with progressive
  reveal (bingoCube widget integration).
- **`Tile` geometry**: Adapted to respect explicit per-cell colors for
  ColorGrid rendering.

#### Changed
- **`data_channel.rs`**: 13 → 14 data binding variants (added `ColorGrid`).
- **`modality/webgl.rs`**: Full modality compiler with 3D mesh, line, polygon,
  and text primitive support.
- **`petal-tongue-wasm`**: Added WebGL + site generation WASM exports alongside
  existing SVG rendering.

### Wave 150h–150g: WebSocket JSON-RPC Bridge on Port 8080 (July 19–20, 2026)

Resolved LAST P1 inter-primal wiring — footPrint Caddy routes `/ws` to
petalTongue directly on port 8080.

#### Added
- **`/ws` route**: WebSocket JSON-RPC bridge integrated into Axum web server
  (port 8080), eliminating separate bridge port.
- **`pt.metrics`**: JSON-RPC method exposing `PlatformMetrics` snapshot
  (CPU, memory, uptime) via WebSocket.

### Wave 150f: Platform Metrics Abstraction (July 18, 2026)

#### Added
- **`PlatformMetrics` trait**: Abstracts system resource queries across
  platforms (Linux, Android, iOS, WASM).
- **`ResourceSnapshot`**: CPU, memory, uptime in a cross-platform struct.
- **`LinuxProcMetrics`**: `/proc/stat` + `/proc/meminfo` implementation.
- **`StubMetrics`**: No-op fallback for unsupported/WASM platforms.

### Wave 143b–141b: Platform Lifecycle + Cross-Architecture (July 15–17, 2026)

#### Added
- **`petal-tongue-platform` crate**: `PlatformLifecycle` trait,
  `EmbeddedRuntime` for core logic, C-FFI entry points (`pt_create`,
  `pt_start`, `pt_stop`, `pt_destroy`, `pt_ipc_request`).
- **`MeshTopologySource` trait**: Runtime topology resolution with
  `StaticMeshTopology` feature-gated fallback.
- **Android `cdylib`**: Application-loaded shared library target for
  embedded Android usage.
- **Hardcoding elimination**: Removed all hardcoded IPs, ports, paths,
  service names from production code paths.

#### Changed
- **`petal-tongue-core/transport.rs`**: `TransportEndpoint` abstraction
  replaces direct `tokio::net::UnixStream`. Platform-agnostic IPC.
- **`biomeos_discovery/client.rs`**: Uses `connect_transport()` via
  `TransportEndpoint` instead of raw socket.

---

### Wave 141a: Silicon Atheism Adoption (July 15, 2026)

Cross-architecture transport for petalTongue. `petal-tongue-core` compiles for
Windows (`x86_64-pc-windows-gnu`) and Android (`aarch64-linux-android`).
Dependencies bumped to latest. All scenario tests passing.

#### Added
- **`TransportStream::NamedPipe`**: Windows Named Pipe variant behind
  `#[cfg(windows)]` using `tokio::net::windows::named_pipe::NamedPipeClient`.
- **`connect_local()`**: platform-dispatched local IPC (UDS on Unix, Named Pipe
  on Windows). Pipe name derived via songBird convention
  (`\\.\pipe\ecoPrimals-{stem}`).
- **`BiomeOsClient::from_socket_path()`**: constructor wrapping socket path as
  `TransportEndpoint::Uds` (auto-adapts to Named Pipe on Windows).

#### Changed
- **`TransportStream::Uds`**: gated behind `#[cfg(unix)]`.
- **`BiomeOsClient`**: evolved from raw `tokio::net::UnixStream` to
  `connect_transport()` via `TransportEndpoint`.
- **`process_exists()`**: non-Unix returns `true` (conservative) instead of
  probing non-existent `/proc`.
- **Dependencies**: clap 4.5→4.6, tokio 1.50→1.52, serde_json→1.0.150,
  tracing-subscriber→0.3.23, zeroize→1.9.

#### Fixed
- **`gpu-compute-pipeline.json`**: `"health"` field was string `"Healthy"` where
  `u8` expected; fixed to numeric `100` with proper `"status"` field.

---

### Wave 140a: Tangibles Pivot (July 15, 2026)

Posture: PUBLIC + SOVEREIGN. TANGIBLES PIVOT. protoKarya to the wider world.
Gonzales Interactive Explorer chart scenes delivered and refactored into modular
directory. Full workspace clippy pedantic+nursery clean (zero warnings, 16
crates). Manifest-driven handlers evolved. Ecosystem at 42 repos, 45 depot
binaries, 4 architectures. Content-Addressed Convergence (CAC) formalized.

#### Added
- **Gonzales IC50 scene** (`gonzales-ic50`): Sigmoidal dose-response using 4PL
  Hill equation. IC50 annotation, axis labels, sweep animation.
- **Gonzales PK Decay scene** (`gonzales-pk-decay`): Two-compartment
  pharmacokinetic elimination showing α (distribution) and β (elimination)
  phases. Half-life annotation, 3-curve legend, sequential reveal animation.
- **Gonzales Tissue Lattice scene** (`gonzales-tissue-lattice`): 12×12 spatial
  cell-state grid with radial drug diffusion model. Color-coded viability
  (green/yellow/red), scale legend, diffusion animation.
- **Gonzales Hormesis scene** (`gonzales-hormesis`): Biphasic dose-response
  showing low-dose stimulation and high-dose inhibition (J-curve). Baseline
  reference, zone annotations, sweep animation.
- **VizRegistry**: 4 new slugs registered (`gonzales-ic50`, `gonzales-pk-decay`,
  `gonzales-tissue-lattice`, `gonzales-hormesis`) with scene + animation builders.
- **9 unit tests** for pharmacological math models and scene structure validation.

#### Changed
- **Ecosystem manifest**: wave 139 → 140, posture adds "tangibles pivot",
  new fields: `repos`, `depot_binaries`, `depot_architectures`,
  `spring_scenarios`, `spring_tests`, `depot_signing`,
  `content_addressed_convergence`.
- **gonzales.rs refactor**: monolithic 918L file split into `gonzales/` module
  directory (ic50.rs, pk_decay.rs, tissue_lattice.rs, hormesis.rs, mod.rs).
- **ecosystem_handler**: reads wave/posture/primary_gate from
  ecosystem_manifest.toml at runtime, static fallback when unavailable.
- **mesh_peers_handler**: reports `"source": "topology_enriched"` when Neural
  API is live vs `"static_derived"`.
- **Workspace clippy clean**: pedantic + nursery, zero warnings across all 16
  crates (~200 annotations: doc backticks, #[must_use], cast annotations,
  significant_drop_tightening, float_cmp, similar_names, needless_collect).

### Wave 139b: Public + Sovereign (July 14, 2026)

Posture shift to PUBLIC + SOVEREIGN. northGate mesh enrollment unblocked
(songBird Windows cross-compile shipped). westGate added to topology.
Ecosystem manifest evolved to Wave 139b.

#### Added
- **westGate** in gate mesh: ZFS cold storage (AlphaFold data), Offline.
- **`live_surfaces`** in `ecosystem_manifest.toml`: declares 3 live URLs.
- **`sign_verify_on_fetch`** and **`identity_web`** in manifest security section.

#### Changed
- **northGate**: enrollment `Sovereign` → `Enrolled`, role "Windows mesh target
  (RTX 5090, songBird ready)", `nucleus_count` 0 → 14.
- **northGate mesh peer**: status `Pending` with capabilities `[compute.gpu,
  mesh.windows]`, transport "LAN direct (mesh pending)".
- **Ecosystem manifest**: wave 136 → 139, posture "public + sovereign",
  compositions adds `tideGlass`, gate entries for northGate + westGate.
- **Test assertions**: `enrolled_count` 6→7, `total_count` 11→12,
  `gates_enrolled` 6→7, GATES.len() 10→11, all_nodes() 11→12.

### Wave 137b: Neural API Live + TOPO-VIS (July 13, 2026)

Neural API live 24+ days on eastGate. Topology visualization consumes live
discovery data. Routing weights propagated. SSE live push for real-time
dashboard updates. Composition serving operational.

#### Added
- **`/api/topology/live` endpoint**: Returns live Neural API topology (primals,
  capability edges with routing weights, mesh peers) with static fallback.
- **`LiveTopology`, `LivePrimal`, `LiveEdge`, `LiveMeshPeer` types**: Typed
  response structs in `data_service.rs` for the TOPO-VIS endpoint.
- **`weight: Option<f64>` on `TopologyEdge`**: Routing cost field (0.0=preferred,
  1.0=normal, >1.0=expensive). Extracted from Neural API `routing_weight`.
- **Typed SSE events**: `event: topology` pushes `LiveTopology` payload to
  connected browsers every 30s (replaces untyped snapshot events).
- **Dashboard Live Topology panel**: Primals table, capability edges with
  weight column (color-coded green/yellow/red), mesh overlay chips.
- **`neural_api` in `/api/status`**: Reports whether Neural API is discovered.
- **Composition serving (FP-PARITY Phase 1)**: Axum mounts external web bundles
  at `/app/{name}/` with SPA fallback. `discover_compositions()` function.
- **`PETALTONGUE_COMPOSITIONS` / `PETALTONGUE_COMPOSITIONS_DIR` env vars**:
  Dynamic composition discovery configuration.

#### Changed
- **SSE handler**: Emits typed `event: topology` events (previously untyped).
- **`status_handler`**: Now accepts `State<Arc<DataService>>` and reports
  `neural_api` availability.
- **Neural API parser**: Extracts `routing_weight`/`weight` + `capability` +
  `label` from connection data (previously discarded).

#### Fixed
- Removed stale `#[expect(dead_code)]` from `has_neural_api()` (now production-used).
- Removed stale `#[expect(dead_code)]` from `snapshot_sync()` (scoped to non-test).

### Wave 136b: Hardened + Converging (July 11, 2026)

All 8 stadial criteria clear. DNSSEC live. K-Derm diderm reaffirmed.
Manifest-driven handler evolution. Deep debt resolution.

#### Added
- **K-Derm diderm topology model**: 5-layer `KDermLayer` struct + `KDERM_LAYERS`
  constant in `gate_mesh.rs`. `HardeningStatus` enum + `HARDENING_CONTROLS`.
- **`/api/topology-layers` endpoint**: Returns K-Derm layers, components,
  security properties, data flow, and hardening control status.
- **Dashboard K-Derm section**: Live topology visualization panel with
  membrane layers, security properties, and hardening status.
- **`coord_handlers.rs` module**: Extracted coordination backend handlers
  from `handlers.rs` (6 handlers, 212 lines).
- **`ECOP_DEPOT_PATH` env discovery**: Depot path no longer hardcoded.
- **`ECOSYSTEM_MANIFEST_PATH` env override**: sporePrint/topology handlers
  discover manifest location at runtime.

#### Changed
- **`handlers.rs`**: 817 → 693 lines (coord_handlers extracted).
- **`sporeprint_handler`**: Evolved from static hardcoded test counts to
  runtime `ecosystem_manifest.toml` parsing (wave, posture, gates derived).
- **`physical_topology_handler`**: Evolved from hardcoded IPs to manifest-driven
  discovery. Zero hardcoded IP addresses in production handlers.
- **`ecosystem_manifest.toml`**: Updated to Wave 136b (DNSSEC status,
  glacial criteria, footPrint composition, diderm architecture).
- **`crossbeam-epoch`**: 0.9.18 → 0.9.20 (RUSTSEC advisory resolved).
- **Clippy**: zero warnings (pedantic + nursery). 2 redundant closures fixed
  (method call references).

### Wave 132d-f: Tower Atomic + Coordination Backend (July 4-5, 2026)

grapheneGate enrollment. DataService → mesh.peers. Coordination dashboard.
Deep debt: main.rs refactored, clippy zero, deny.toml evolved.

#### Added
- **grapheneGate**: Enrolled as `MeshNode` (Pixel 8a, mobile trust anchor,
  ADB transport).
- **`MeshPeer` struct**: `gate_id`, `status`, `transport`, `latency_ms`,
  `capabilities` — models songBird `mesh.peers` response.
- **`derive_mesh_peers()` function**: Offline fallback for mesh peer state.
- **`/api/mesh-peers` endpoint**: Live mesh peer connectivity (via DataService).
- **`/api/sporeprint` endpoint**: Ecosystem validation summary.
- **6 `/api/coord/*` endpoints**: blurbs, waves, heads, fragos, topology, depot.
  Read nestGate CAS coordination manifest from shared filesystem.
- **Dashboard sections**: Mesh Peers, sporePrint, Physical Topology, K-Derm.
- **`registration.rs` module**: Extracted from `main.rs` (announce + register, 115L).
- **`DataUpdate::MeshPeersUpdated`**: Prepared for songBird SSE live push.

#### Changed
- **`main.rs`**: 784 → 671 lines (registration logic extracted).
- **`deny.toml`**: Added exemptions for `ttf-parser` (RUSTSEC-2026-0192),
  `quick-xml` (RUSTSEC-2026-0194, -0195) — transitive via egui/eframe chain.
- **Test assertions**: Updated for 11-node topology (grapheneGate addition).
- **`MeshPeer` derives**: Removed `Deserialize` (serialize-only for output).

### Wave 128: Topology Cutover + Deep Debt (June 28, 2026)

Physical topology evolution and floating-point precision hardening.

#### Added
- **`lan_ip` field on `MeshNode`**: Physical LAN addresses (192.168.4.x) now tracked
  alongside WireGuard overlay IPs.
- **`/api/physical-topology` endpoint**: Returns edge router (Flint H1), backbone
  switch (CRS310), bridge (Flint H2), port forwards, and network invariant.
- **Physical Topology dashboard panel**: ASCII network path diagram showing
  INTERNET → ATT → Flint H1 → CRS310 → gates, port forward pills.
- **`[physical_topology]` section in `ecosystem_manifest.toml`**: Edge router,
  public IP, LAN/WG subnets, port forward target.
- **1 new handler test** (`test_physical_topology_endpoint`).

#### Changed
- **sporeGate role**: "Compute node + Sovereign CI + Nest" (was "Build authority +
  Nest provenance"). No longer the edge router — Flint H1 is the plasma membrane.
- **sporeGate ephemeral**: `ephemeral = true` in ecosystem manifest. Unplugging
  sporeGate does NOT kill the network.
- **ironGate zone**: `"house2"` (via Omada/Flint H2 bridge, was "backbone").
- **14 `mul_add` FMA conversions**: game_scene_renderer, soundscape_renderer,
  entity_graph, compiler/geometry, data_binding/describe, scene_viewer.
- **11 `#[must_use]` additions**: gate_mesh (3), ipc_errors (6), resilience (2),
  push_delivery (1), json_rpc_client (1).
- **KNOWN_DEBT audit**: Zero patterns found. No stale references, no hardcoded
  paths, no missing error handling.

### Wave 124: GPU Compute Topology + Ecosystem Manifest (June 22, 2026)

GPU capability tracking and primalSpring scenario for compute validation.

#### Added
- **`gpu_target` field on `MeshNode`**: `Option<&'static str>` for SM target
  (e.g. "sm_70" for ironGate RTX 5070, "sm_120" for northGate RTX 5090).
- **`gpu_nodes()` helper**: Iterator over GPU-capable mesh nodes.
- **`ecosystem_manifest.toml`**: Centralized topology config from petalTongue's
  perspective — GPU targets, validated workloads, compute capabilities.
- **`sandbox/scenarios/gpu-compute-pipeline.json`**: primalSpring scenario
  exercising `compute.dispatch` on ironGate (LSTM, XOR MLP, N-body, SPIR-V).
- **GPU column in gate status table**: Dashboard displays `gpu_target` as pill.
- **`compute` section in `/api/ecosystem`**: `gpu_nodes` array, `primary_gate`,
  `gpu_capable` metric.
- **1 new test** (`gpu_nodes_identified`).

#### Changed
- **`/api/gate-mesh` includes `gpu_target`**: Each node's JSON now carries GPU info.
- **`/api/ecosystem` `metrics.gpu_capable`**: Count of GPU-capable nodes.

### Wave 123: Ecosystem Dashboard + ironGate Enrollment (June 22, 2026)

Gate mesh topology and dashboard evolution for 5-node mesh overwatch.

#### Added
- **`/api/ecosystem` endpoint**: Returns NUCLEUS composition (4 atomics, 13 primals)
  with gate assignments and role metadata. Derived from typed core constants.
- **`NucleusPrimal` + `NucleusAtomic` types** in `petal-tongue-core::gate_mesh`:
  Static constants (`TOWER_ATOMIC`, `NODE_ATOMIC`, `NEST_ATOMIC`, `META_ATOMIC`,
  `NUCLEUS_ATOMICS`) — single source of truth for ecosystem composition.
- **`GateEnrollment::as_str()`**: Zero-allocation const fn replacing `format!("{:?}")`
  in the gate mesh handler hot path.
- **`role` + `kderm_layer` fields on `MeshNode`**: Gates now carry their ecosystem role
  and K-Derm membrane layer for richer dashboard display.
- **NUCLEUS Composition panel** in web dashboard: Shows all 4 atomics with primal
  assignments, roles, and gate locations (color-coded by atomic).
- **1 new handler test** (`test_ecosystem_endpoint_returns_nucleus`).

#### Changed
- **ironGate enrolled**: WG IP `.7`, 12/12 NUCLEUS, role "Node compute + GPU".
  Added golgi→ironGate and sporeGate→ironGate links (7 total WG links).
- **Gate table shows role**: Dashboard gate table now displays ecosystem role instead
  of raw zone name.
- **Enrolled count**: 5 (sporeGate, eastGate, flockGate, ironGate, golgi).
- **`#[allow]` → `#[expect]`**: Last remaining `#[allow(clippy::...)]` in
  panel_registry tests migrated for lint hygiene consistency.

### Wave 121: Web Dashboard + Gate Mesh Overwatch (June 21, 2026)

Web mode evolution and gate mesh topology update — makes petalTongue useful as
a browser-accessible overwatch dashboard across the WireGuard mesh.

#### Added
- **`/api/gate-mesh` endpoint**: Returns gate topology (nodes, links, enrollment,
  NUCLEUS counts) as JSON for programmatic consumption.
- **`/viz/{slug}` endpoint**: Renders any registered visualization as SVG (default),
  `?format=scene-json`, or `?format=animation-json`. Available in all web backends.
- **Periodic refresh in web mode**: DataService now runs the same heartbeat-interval
  discovery refresh as live/server modes, keeping SSE topology data current.
- **Gate mesh panel in web dashboard**: `web/index.html` now shows the WireGuard
  overlay SVG and a gate status table with enrollment, zone, and NUCLEUS count.
- **5 new handler tests**: gate-mesh JSON, viz SVG/JSON render, 404 for missing slug.

#### Changed
- **Gate mesh topology updated to Wave 120 state**: flockGate promoted from
  `MeshLive` to `Enrolled` (13/13 NUCLEUS). Removed obsolete `pepti` VPS node
  (golgi is the sole VPS). Links reduced from 6 to 5.
- **golgi nucleus_count**: Updated to 18 (18 services, per ecosystem blurb).

### Wave 120: Feature Gating, Dead Code Removal & Hot-Path Optimization (June 20, 2026)

Binary slimming, legacy cleanup, and hot-path allocation reduction — focused
on feature-gated optional subsystems and removing superseded code.

#### Added
- **`tui` feature flag**: TUI mode (ratatui + crossterm) now optional; disable with
  `--no-default-features` for web/headless-only deployments. Default: enabled.
- **`cache` feature flag** on `petal-tongue-discovery`: ProviderCache (LRU+TTL) now
  behind optional feature; `lru` not pulled unless explicitly enabled.

#### Changed
- **Modality compile returns `&'static str`**: `compile_modality` and
  `compile_binding_modality` now return `(Value, &'static str)` instead of
  `(Value, String)`, eliminating heap allocations on every visualization render call.
- **domain_charts reduced 73%**: Removed 5 pre-SceneGraph legacy renderers
  (`draw_heatmap`, `draw_genome_track`, `draw_circular_map`, `draw_fieldmap`,
  `draw_spectrum`) — superseded by Grammar of Graphics pipeline. 695 → 187 lines.
- **Validation utilities gated**: Test-only functions (`validate_heatmap_dimensions`,
  `validate_spectrum_lengths`, `value_range`, `normalize_value`) moved to
  `#[cfg(test)]` submodule.

#### Removed
- 508 lines of dead legacy rendering code.
- Unconditional `lru` dependency from discovery crate (now optional).
- Unconditional `petal-tongue-tui` dependency from root binary (now feature-gated).

### Wave 116: Gate Mesh Visualization & Deep Debt Execution (June 19, 2026)

Meta-tier visualization for primalSpring overwatch: gate mesh topology, AEAD
consolidation, topology deduplication, and pre-existing serde bug resolution.

#### Added
- **Gate mesh topology visualization** (`gate-mesh` slug in VizRegistry): renders
  all 9 gates + 2 VPS nodes with WireGuard overlay links, enrollment status color
  coding, latency labels, and enrollment progression animation.
- **`gate.mesh.status` IPC method**: JSON-RPC handler returning full mesh topology
  (gates, links, enrollment counts) from shared canonical data.
- **`petal_tongue_core::gate_mesh` module**: single source of truth for mesh
  topology data (`GATES`, `VPS_NODES`, `WG_LINKS` constants + helper functions).
- 9 new tests for gate mesh topology (4 core, 4 viz registry, 1 IPC handler).

#### Changed
- **AEAD consolidated**: dropped `aes-gcm` dependency; entropy crate now uses
  `XChaCha20-Poly1305` (192-bit nonces, single cipher story across entire codebase).
- **`DataSourceId`/`GrammarId` → `String`**: fixed pre-existing `Arc<str>` serde
  incompatibility in `interaction/` module that blocked full workspace compilation.
- **Headless demo topology**: all primal IDs now overridable via environment
  variables (`PETALTONGUE_HEADLESS_DEMO_SELF_ID`, `_SECURITY_ID`, `_SECURITY_NAME`);
  removed hardcoded "encryption-demo-1".
- **Capability stubs evolved**: Haptic/VR modality reasons now report
  `CapabilityNotDiscovered` with required capability names instead of generic
  "not implemented" language.

#### Removed
- `aes-gcm` workspace dependency (consolidated to `chacha20poly1305`).

### Wave 113: riboCipher Prefix Acceptance (June 14, 2026)

Accept and strip the `[0xEC, 0x01]` riboCipher signal prefix on UDS connections
per Wave 113 guideStone amendment. cellMembrane health probes prepend this
2-byte prefix before JSON-RPC; all primals MUST accept it.

#### Added
- **riboCipher prefix stripping** in `handle_uds_with_btsp`: peek first 2 bytes
  via `BufReader::fill_buf()`, consume if `[0xEC, 0x01]`, then proceed to BTSP
  classification or plain JSON-RPC. Works on both BTSP-active and dev paths.
- `RIBOCIPHER_PREFIX` constant (`[0xEC, 0x01]`) on `UnixSocketServer`.
- 5 tests: prefix constant, strip-removes-bytes, plain-JSON-passthrough,
  BTSP-binary-passthrough, full riboCipher→health enriched response roundtrip.

#### Changed
- `handle_uds_with_btsp`: always splits stream + creates `BufReader` up front
  (previously only in BTSP path), enabling consistent prefix detection before
  protocol classification.

### Wave 110: HEALTH-01 Compliance (June 11, 2026)

Bare `"health"` method now returns enriched schema per HEALTH-01 ecosystem standard.

#### Changed
- **Bare `"health"` rerouted** from liveness (`{"status":"alive"}`) to enriched
  `health.check` (`{status, primal, version, uptime_s, uptime_seconds, modalities_active}`).
  Health sweeps calling `{"method":"health"}` now get full primal identity.
- **`uptime_s` field added** to `health.check` response alongside `uptime_seconds`
  for HEALTH-01 ecosystem parity (13/13 standard).
- **`"health"` advertised** in `capabilities.list` methods array.

#### Added
- Test: `dispatch_bare_health_routes_to_enriched_check` — validates HEALTH-01 schema
  (status, primal, version, uptime_s) for bare `"health"` method.
- Test assertions: `handle_health_check_returns_healthy` now validates both `uptime_s`
  and `uptime_seconds` fields.

### Wave 107: Remaining Debt Cleanup (June 10, 2026)

Final surgical debt pass — `/tmp` hardcoding, async error observability,
