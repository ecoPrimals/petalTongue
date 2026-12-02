// SPDX-License-Identifier: AGPL-3.0-or-later
//! Static site builder — Zola replacement path (Sovereignty Evolution Tier 1).
//!
//! Compiles [`SiteContent`] into a complete static site by combining:
//! - Content from a [`ContentSource`] (nestGate CAS, filesystem, or in-memory)
//! - Layout composition via [`SiteLayout`]
//! - Document compilation via [`document_compiler`](crate::modality::document_compiler)
//!
//! # Architecture (Sovereignty Evolution)
//!
//! ```text
//! ContentSource (nestGate CAS / filesystem / WASM fetch)
//!     → SiteContent (pages + nav + search_index + entity_registry)
//!     → SiteBuilder (layout + compilation)
//!     → StaticSite (path → HTML/CSS/JSON output files)
//! ```
//!
//! # Usage
//!
//! ```rust,ignore
//! let source = FilesystemSource::new("content/");
//! let layout = SiteLayout::default();
//! let builder = SiteBuilder::new(layout);
//! let site = builder.build(&source.load()?)?;
//! for (path, content) in &site.files {
//!     std::fs::write(format!("public/{path}"), content)?;
//! }
//! ```

use std::collections::HashMap;

use bytes::Bytes;
use serde::{Deserialize, Serialize};

use crate::document::{DocumentNode, NavSection, SiteContent};
use crate::modality::ModalityOutput;
use crate::modality::document_compiler::{compile_to_description, compile_to_html};

/// Trait for content sources that provide site content.
///
/// Implementors include:
/// - `FilesystemSource` — reads .md files from a directory (like Zola)
/// - `CasSource` — fetches content-addressed blobs from nestGate
/// - `InMemorySource` — holds pre-loaded content (WASM, testing)
pub trait ContentSource: Send + Sync {
    /// Load all site content from this source.
    ///
    /// # Errors
    /// Returns error if content cannot be loaded (IO, network, CAS resolution).
    fn load(&self) -> Result<SiteContent, ContentError>;

    /// Human-readable source identifier for diagnostics.
    fn source_id(&self) -> &str;
}

/// Errors from content loading or site building.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContentError {
    NotFound(String),
    LoadFailed(String),
    InvalidContent(String),
}

impl std::fmt::Display for ContentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound(msg) => write!(f, "content not found: {msg}"),
            Self::LoadFailed(msg) => write!(f, "content load failed: {msg}"),
            Self::InvalidContent(msg) => write!(f, "invalid content: {msg}"),
        }
    }
}

impl std::error::Error for ContentError {}

/// Layout configuration for site-wide chrome (header, nav, CSS, footer).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SiteLayout {
    /// Site title displayed in header and `<title>` suffix.
    pub site_title: String,
    /// Optional site description for meta tags.
    pub description: Option<String>,
    /// CSS to inline in `<style>` (or link paths).
    pub css: SiteCss,
    /// Footer HTML content.
    pub footer_html: String,
    /// Base URL for absolute links (e.g. `https://sporeprint.primals.eco`).
    pub base_url: String,
    /// Whether to generate a search index JSON file.
    pub generate_search_index: bool,
}

/// CSS strategy for the site layout.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SiteCss {
    /// Inline CSS in a `<style>` block (zero external dependencies).
    Inline(String),
    /// Link to external stylesheet path(s).
    Links(Vec<String>),
}

impl Default for SiteLayout {
    fn default() -> Self {
        Self {
            site_title: "primals.eco".to_owned(),
            description: None,
            css: SiteCss::Inline(default_css().to_owned()),
            footer_html: default_footer().to_owned(),
            base_url: String::new(),
            generate_search_index: true,
        }
    }
}

/// One nestgate.io tube page. Stage pages leave `body` empty; the forge face fills it.
pub struct NestgateFace {
    /// Output path at the site root.
    pub file: &'static str,
    /// Document title.
    pub title: &'static str,
    /// Header brand line.
    pub brand: &'static str,
    /// Pill in the pulse row.
    pub pill: &'static str,
    /// Extra pulse markup after the pill. Empty when the pill is the whole row.
    pub pulse_extra: &'static str,
    /// Nav anchors. The current page carries `class="hot"`.
    pub links: &'static str,
    /// Element id of the stage.
    pub stage: &'static str,
    /// Markup inside the stage. Empty when a script paints the stage.
    pub body: &'static str,
    /// Script tags that bring the stage to life.
    pub scripts: &'static str,
    /// Extra head tags. Empty for every page except the front door.
    pub head_extra: &'static str,
}

/// The tube pages plus the FORGE taxonomy face. Senses and paintings stay snapshot bodies.
#[must_use]
pub fn nestgate_faces() -> [NestgateFace; 5] {
    [
        NestgateFace {
            file: "index.html",
            title: "nestgate.io — Sovereign Klein Surface, 8-Layer Body & MCP Membrane",
            brand: "⬆ NESTGATE.IO · THE TUBE BODY",
            pill: "🦀 15/15 Primals · Klein CIS⇄TRANS",
            pulse_extra: "<span id=\"sn-heart\">♥ 72 BPM</span>\n<span id=\"sn-utc\">--:--:-- UTC</span>\n",
            links: "<a href=\"./nestgate\" class=\"hot\">NestGate Tube</a>\n<a href=\"./senses\">🦨 Senses HUD</a>\n<a href=\"./senses#anderson\">⚖️ Anderson-QS</a>\n<a href=\"./signal.html\">🧪 Atomic Signal</a>\n<a href=\"./atlas\">🌍 Geodesic Atlas</a>\n<a href=\"./tube\">📺 Renvois CRT</a>\n<a href=\"./paintings\">🎨 365 Paintings</a>\n<a href=\"./chipmunk\">🐿️ Chipmunk OTP</a>\n<a href=\"./forge\">🔩 FORGE</a>",
            stage: "ng-corona-stage",
            body: "",
            scripts: "<script src=\"./static/js/nestgate-hud-bridge.js?v=9\"></script>\n<script src=\"./static/js/stereo-chiasm.js?v=9\"></script>\n<script src=\"./static/js/redox/nestgate-corona.js?v=9\"></script>\n",
            head_extra: "<meta name=\"description\" content=\"nestgate.io is Gaia's sovereign Klein-bottle CIS/TRANS membrane: 8 biological-computational layers, Ecliptic Sky Corona, Rapping Chipmunk OTP, and 4-Seat Torus HUD.\" />\n<meta name=\"robots\" content=\"index, follow, max-image-preview:large, max-snippet:-1\" />\n<link rel=\"canonical\" href=\"https://nestgate.io/\" />\n<link rel=\"sitemap\" type=\"application/xml\" href=\"https://nestgate.io/sitemap.xml\" />\n<meta property=\"og:type\" content=\"website\" />\n<meta property=\"og:site_name\" content=\"nestgate.io\" />\n<meta property=\"og:title\" content=\"nestgate.io — Sovereign Klein Surface &amp; 8-Layer Membrane\" />\n<meta property=\"og:description\" content=\"8 CIS/TRANS layers, Pure-Rust Ecliptic Sky Corona, Rapping Chipmunk Big Band OTP, and sovereign MCP membrane.\" />\n<meta property=\"og:url\" content=\"https://nestgate.io/\" />\n<meta property=\"og:image\" content=\"https://primals.eco/og-card.svg\" />\n",
        },
        NestgateFace {
            file: "signal.html",
            title: "gaia · Sovereign Atomic Signal (C·Fe·N·P·S · |i^π|=1.0 · PBH Compass)",
            brand: "🧪 GAIA SIGNAL · PERIODIC ATOMIC TENSOR",
            pill: "⚛️ C·Fe·N·P·S = 144.902 g/mol",
            pulse_extra: "<span>|i^π| = 1.0000</span>\n<span id=\"sn-utc\">--:--:-- UTC</span>\n",
            links: "<a href=\"./signal.html\" class=\"hot\">Atomic Signal</a>\n<a href=\"./senses\">🦨 Senses HUD</a>\n<a href=\"./senses#anderson\">⚖️ Anderson-QS</a>\n<a href=\"./nestgate\">⬆ NestGate Tube</a>\n<a href=\"./atlas\">🌍 Geodesic Atlas</a>\n<a href=\"./tube\">📺 Renvois CRT</a>\n<a href=\"./paintings\">🎨 365 Paintings</a>\n<a href=\"./forge\">🔩 FORGE</a>",
            stage: "sig-atomic-stage",
            body: "",
            scripts: "<script src=\"./static/js/nestgate-hud-bridge.js?v=9\"></script>\n<script src=\"./static/js/stereo-chiasm.js?v=9\"></script>\n<script src=\"./static/js/redox/vine-gossip-deck.js?v=9\"></script>\n<script src=\"./static/js/redox/signal-atomic.js?v=9\"></script>\n",
            head_extra: "",
        },
        NestgateFace {
            file: "atlas.html",
            title: "gaia · Sovereign Geodesic Atlas (Spherical Triangle & Solar Time-Travel)",
            brand: "🌍 GAIA ATLAS · SPHERICAL GEODESICS",
            pill: "📐 Girard Excess > 0°",
            pulse_extra: "<span id=\"sn-utc\">--:-- UTC</span>\n",
            links: "<a href=\"./atlas\" class=\"hot\">Geodesic Atlas</a>\n<a href=\"./senses\">🦨 Senses HUD</a>\n<a href=\"./senses#ouroboros\">🐍 Ouroboros · Mercator</a>\n<a href=\"./nestgate\">⬆ NestGate Tube</a>\n<a href=\"./signal.html\">🧪 Atomic Signal</a>\n<a href=\"./tube\">📺 Renvois CRT</a>\n<a href=\"./paintings\">🎨 365 Paintings</a>\n<a href=\"./forge\">🔩 FORGE</a>",
            stage: "atl-geodesic-stage",
            body: "",
            scripts: "<script src=\"./static/js/nestgate-hud-bridge.js?v=9\"></script>\n<script src=\"./static/js/stereo-chiasm.js?v=9\"></script>\n<script src=\"./static/js/redox/atlas-geodesic.js?v=9\"></script>\n",
            head_extra: "",
        },
        NestgateFace {
            file: "tube.html",
            title: "gaia · CRT Archive & Diderot Renvois de Choses (sporePrint Knowledge Graph)",
            brand: "📺 GAIA TUBE · RENVOIS ARCHIVE",
            pill: "🍄 Diderot → Bush → Nelson",
            pulse_extra: "",
            links: "<a href=\"./tube\" class=\"hot\">Renvois CRT</a>\n<a href=\"./senses\">🦨 Senses HUD</a>\n<a href=\"./senses#anderson\">⚖️ Anderson-QS</a>\n<a href=\"./nestgate\">⬆ NestGate Tube</a>\n<a href=\"./signal.html\">🧪 Atomic Signal</a>\n<a href=\"./atlas\">🌍 Geodesic Atlas</a>\n<a href=\"./paintings\">🎨 365 Paintings</a>\n<a href=\"./forge\">🔩 FORGE</a>",
            stage: "tube-renvois-stage",
            body: "",
            scripts: "<script src=\"./static/js/nestgate-hud-bridge.js?v=9\"></script>\n<script src=\"./static/js/stereo-chiasm.js?v=9\"></script>\n<script src=\"./static/js/redox/tube-renvois.js?v=9\"></script>\n",
            head_extra: "",
        },
        NestgateFace {
            file: "forge.html",
            title: "nestgate.io · FORGE — org layers, type mix, three mirrors",
            brand: "🔩 FORGE · ORG LAYERS",
            pill: "89% Rust · 0.45% TS · 10.6% other",
            pulse_extra: "<span>100–1000 line law</span>\n<span id=\"sn-utc\">--:-- UTC</span>\n",
            links: "<a href=\"./forge\" class=\"hot\">🔩 FORGE</a>\n<a href=\"./nestgate\">⬆ NestGate Tube</a>\n<a href=\"./senses\">🦨 Senses HUD</a>\n<a href=\"./signal.html\">🧪 Atomic Signal</a>\n<a href=\"./atlas\">🌍 Geodesic Atlas</a>\n<a href=\"./tube\">📺 Renvois CRT</a>",
            stage: "forge-tree-stage",
            body: nestgate_forge_body(),
            scripts: "",
            head_extra: "<meta name=\"description\" content=\"FORGE org layers: ecoPrimals, syntheticChemistry, sporeGarden, protoKarya, defendDetroit, amicusContra. Local and GitHub mirrors. Willis is another agent.\" />\n<link rel=\"canonical\" href=\"https://nestgate.io/forge\" />\n",
        },
    ]
}

/// Markup for the FORGE taxonomy face. Numbers are the 2 December 2026 living census.
#[must_use]
pub const fn nestgate_forge_body() -> &'static str {
    r#"<article class="sn-box" style="border-color:#fde047;background:rgba(253,224,71,0.06)">
<h3>One home</h3>
<div class="sn-kv">
<p>Origin: <code>ecoPrimals/nestgate.io</code>. Face: <a href="https://ecoprimals.github.io/nestgate.io/forge/"><strong>ecoprimals.github.io/nestgate.io/forge/</strong></a>. The hostname <code>nestgate.io</code> is a visit that paints the corona — not a second home. Law: wateringHole <code>SINGLE_HOME.md</code>.</p>
</div>
</article>
<article class="sn-box">
<h3>Org layers → system above</h3>
<pre class="sn-kv" style="white-space:pre-wrap;line-height:1.45">
                 nestgate.io / Gaia / hud
                         ▲
            petalTongue renders · wateringHole desk
                         ▲
     ┌───────────┬───────┴────────┬────────────┬──────────┐
     │           │                │            │          │
ecoPrimals  syntheticChemistry  sporeGarden  protoKarya  cases
 primals       springs          growth        deploy     Detroit +
 + desk                                         later     amicus
</pre>
<p class="sn-kv">Living files are Rust, rustScript, and Markdown. Size law: 100–1000 lines. Longer markdown is a bound book.</p>
</article>
<article class="sn-box">
<h3>Type length by org</h3>
<div class="sn-kv">
<table style="width:100%;border-collapse:collapse;font-size:11px">
<thead><tr><th align="left">Org</th><th align="right">.rs</th><th align="right">.ts</th><th align="right">other</th><th align="right">.md</th></tr></thead>
<tbody>
<tr><td>ecoPrimals</td><td align="right">3,658,490</td><td align="right">0</td><td align="right">45,657</td><td align="right">580,458</td></tr>
<tr><td>syntheticChemistry</td><td align="right">1,277,696</td><td align="right">0</td><td align="right">122,709</td><td align="right">403,791</td></tr>
<tr><td>protoKarya</td><td align="right">353,031</td><td align="right">0</td><td align="right">179,271</td><td align="right">177,805</td></tr>
<tr><td>sporeGarden</td><td align="right">8,744</td><td align="right">26,562</td><td align="right">1,881</td><td align="right">3,206</td></tr>
<tr><td>amicusContra</td><td align="right">0</td><td align="right">0</td><td align="right">23,738</td><td align="right">232,965</td></tr>
<tr><td>defendDetroit</td><td align="right">3,540</td><td align="right">0</td><td align="right">16,874</td><td align="right">163,786</td></tr>
</tbody>
</table>
<p style="margin-top:8px">Whole forge code mix: <strong>89% Rust</strong> · 0.45% TypeScript · 10.6% other. Destination is Rust + rustScript; other → 0.</p>
</div>
</article>
<article class="sn-box">
<h3>Three mirrors</h3>
<div class="sn-kv">
<p><strong>Local</strong> — <code>C:\Development\FORGE\&lt;org&gt;\&lt;repo&gt;</code>. This desk.</p>
<p><strong>GitHub</strong> — living set matches local (48 repos). Fossils stay archived. <code>protoKarya/seaFloor</code> is held open on purpose.</p>
<p><strong>Willis</strong> — VPS forge. Another agent. This desk mirrors local ↔ GitHub only.</p>
<p>Canon: <a href="https://github.com/ecoPrimals/wateringHole/blob/main/foundations/REPO_FAMILY_TREE.md">REPO_FAMILY_TREE</a> · <a href="https://github.com/ecoPrimals/wateringHole/blob/main/foundations/FORGE_MIRRORS.md">FORGE_MIRRORS</a> · <a href="https://github.com/ecoPrimals/wateringHole/blob/main/foundations/PRIMAL_SPRING_GARDEN_TAXONOMY.md">TAXONOMY</a></p>
</div>
</article>
<article class="sn-box">
<h3>Living repos</h3>
<pre class="sn-kv" style="white-space:pre-wrap;line-height:1.4">ecoPrimals/            wateringHole hud whitePaper biomeOS bearDog songBird nestGate
                       toadStool barraCuda coralReef squirrel petalTongue skunkBat
                       loamSpine rhizoCrypt sweetGrass bingoCube swarmVine nestgate.io
syntheticChemistry/    ludoSpring hotSpring wetSpring neuralSpring healthSpring
                       groundSpring airSpring primalSpring benchScale agentReagents ionChannel
sporeGarden/           footPrint tideGlass kenshi.reborn
protoKarya/            Gaia amoeba cellMembrane sporePrint sourDough metalForge coralForge rustChip
defendDetroit/         publicRecord tuebor detroit
amicusContra/          mi7-brief bluegate-tenancy guerillaGorilla lansingPride
</pre>
</article>"#
}

/// Emit one tube page. The sheet stays the served `senses-redox.css`, which is [`nestgate_css`].
#[must_use]
pub fn render_nestgate_face(face: &NestgateFace) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<script src="./static/js/gaia-hoist.js"></script>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>{title}</title>
{head_extra}<link rel="stylesheet" href="./static/css/senses-redox.css?v=9" />
</head>
<body>
<header class="sn-top">
<div class="sn-brand">
<strong>{brand}</strong>
<nav class="sn-links">
{links}
</nav>
</div>
<div class="sn-pulse">
<span class="sn-pill">{pill}</span>
{pulse_extra}</div>
</header>
<main class="sn-wrap">
<section id="{stage}">{body}</section>
</main>
{scripts}</body>
</html>
"#,
        title = html_escape(face.title),
        brand = html_escape(face.brand),
        pill = html_escape(face.pill),
        pulse_extra = face.pulse_extra,
        links = face.links,
        stage = face.stage,
        body = face.body,
        scripts = face.scripts,
        head_extra = face.head_extra,
    )
}

impl SiteLayout {
    /// The nestgate.io tube face. Chrome is this layout, not a second stylesheet.
    #[must_use]
    pub fn nestgate() -> Self {
        Self {
            site_title: "nestgate.io".to_owned(),
            description: Some("Gaia's gate face. The tube body.".to_owned()),
            css: SiteCss::Inline(nestgate_css().to_owned()),
            footer_html: String::new(),
            base_url: "https://nestgate.io".to_owned(),
            generate_search_index: false,
        }
    }
}

/// A compiled static site — collection of output files keyed by path.
#[derive(Debug, Clone, Default)]
pub struct StaticSite {
    /// Output files: path (e.g. `index.html`, `primals/beardog/index.html`) → content bytes.
    pub files: HashMap<String, Bytes>,
}

impl StaticSite {
    /// Total number of output files.
    #[must_use]
    pub fn file_count(&self) -> usize {
        self.files.len()
    }

    /// Total bytes across all output files.
    #[must_use]
    pub fn total_bytes(&self) -> usize {
        self.files.values().map(Bytes::len).sum()
    }
}

/// Builds a static site from content and layout.
pub struct SiteBuilder {
    layout: SiteLayout,
}

impl SiteBuilder {
    /// Create a new site builder with the given layout.
    #[must_use]
    pub const fn new(layout: SiteLayout) -> Self {
        Self { layout }
    }

    /// Build the complete static site from loaded content.
    ///
    /// # Errors
    /// Returns error if any page fails to compile.
    pub fn build(&self, content: &SiteContent) -> Result<StaticSite, ContentError> {
        let mut site = StaticSite::default();

        for page in &content.pages {
            if let DocumentNode::Page { meta, .. } = page {
                let path = self.page_output_path(&meta.path);
                let html = self.render_page(page, &content.nav);
                site.files.insert(path, Bytes::from(html));
            }
        }

        if self.layout.generate_search_index {
            let index_json = serde_json::to_vec(&content.search_index)
                .map_err(|e| ContentError::InvalidContent(format!("search index: {e}")))?;
            site.files
                .insert("search-index.json".to_owned(), Bytes::from(index_json));
        }

        Ok(site)
    }

    /// Render a single page with full layout composition.
    #[must_use]
    pub fn render_page(&self, page: &DocumentNode, nav: &[NavSection]) -> String {
        let page_html = match compile_to_html(page) {
            ModalityOutput::Svg(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
            _ => String::new(),
        };

        let page_desc = match compile_to_description(page) {
            ModalityOutput::Description(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
            _ => String::new(),
        };

        let (title, description) = if let DocumentNode::Page { meta, .. } = page {
            (
                meta.title.clone(),
                meta.description.clone().unwrap_or_default(),
            )
        } else {
            (String::new(), String::new())
        };

        let full_title = if title.is_empty() {
            self.layout.site_title.clone()
        } else {
            format!("{title} — {}", self.layout.site_title)
        };

        let nav_html = self.render_nav(nav);
        let css_block = self.render_css();

        format!(
            r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>{full_title}</title>
<meta name="description" content="{description}" />
<meta name="generator" content="petalTongue {version}" />
{css_block}
</head>
<body>
<header class="site-header">
<a class="site-title" href="/">{site_title}</a>
</header>
<div class="layout">
{nav_html}
<main>
<article aria-label="{title}">
{page_html}
</article>
</main>
</div>
<footer class="site-footer">
{footer}
</footer>
<script type="application/ld+json">{{"@context":"https://schema.org","@type":"WebPage","name":"{title}","description":"{description}"}}</script>
<!-- Accessibility: full text description available -->
<!-- {desc_preview} -->
</body>
</html>"#,
            version = env!("CARGO_PKG_VERSION"),
            site_title = html_escape(&self.layout.site_title),
            footer = self.layout.footer_html,
            desc_preview = page_desc.chars().take(100).collect::<String>(),
        )
    }

    #[expect(
        clippy::unused_self,
        reason = "will use self for layout-specific nav config"
    )]
    fn render_nav(&self, nav: &[NavSection]) -> String {
        if nav.is_empty() {
            return String::new();
        }
        let node = DocumentNode::NavTree {
            sections: nav.to_vec(),
        };
        match compile_to_html(&node) {
            ModalityOutput::Svg(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
            _ => String::new(),
        }
    }

    fn render_css(&self) -> String {
        match &self.layout.css {
            SiteCss::Inline(css) => format!("<style>\n{css}\n</style>"),
            SiteCss::Links(links) => links
                .iter()
                .map(|l| format!("<link rel=\"stylesheet\" href=\"{l}\" />"))
                .collect::<Vec<_>>()
                .join("\n"),
        }
    }

    #[expect(
        clippy::unused_self,
        reason = "will use self for base_url prefix logic"
    )]
    fn page_output_path(&self, page_path: &str) -> String {
        let clean = page_path.trim_start_matches('/');
        if clean.is_empty() || clean == "/" {
            "index.html".to_owned()
        } else if clean.ends_with('/') {
            format!("{clean}index.html")
        } else if clean
            .rsplit_once('.')
            .is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("html"))
        {
            clean.to_owned()
        } else {
            format!("{clean}/index.html")
        }
    }
}

/// In-memory content source for testing and WASM usage.
pub struct InMemorySource {
    content: SiteContent,
    id: String,
}

impl InMemorySource {
    /// Create from pre-loaded content.
    #[must_use]
    pub fn new(content: SiteContent) -> Self {
        Self {
            content,
            id: "in-memory".to_owned(),
        }
    }
}

impl ContentSource for InMemorySource {
    fn load(&self) -> Result<SiteContent, ContentError> {
        Ok(self.content.clone())
    }

    fn source_id(&self) -> &str {
        &self.id
    }
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[expect(
    clippy::needless_raw_string_hashes,
    reason = "CSS hex colors read better in r#\"...\"#"
)]
const fn default_css() -> &'static str {
    r#":root { --fg: #1a1a2e; --bg: #fafafa; --accent: #16697a; --border: #e0e0e0; }
@media (prefers-color-scheme: dark) { :root { --fg: #e0e0e0; --bg: #1a1a2e; --accent: #82c4c4; --border: #333; } }
* { box-sizing: border-box; margin: 0; padding: 0; }
body { font-family: system-ui, -apple-system, sans-serif; color: var(--fg); background: var(--bg); line-height: 1.6; }
.site-header { padding: 1rem 2rem; border-bottom: 1px solid var(--border); }
.site-title { color: var(--accent); text-decoration: none; font-weight: 700; font-size: 1.25rem; }
.layout { display: grid; grid-template-columns: 240px 1fr; gap: 2rem; max-width: 1200px; margin: 0 auto; padding: 2rem; }
@media (max-width: 768px) { .layout { grid-template-columns: 1fr; } }
nav.site-nav { font-size: 0.9rem; }
nav.site-nav ul { list-style: none; padding-left: 1rem; }
nav.site-nav a { color: var(--accent); text-decoration: none; }
nav.site-nav .current a { font-weight: 700; }
main { min-width: 0; }
article { max-width: 72ch; }
article h1, article h2, article h3 { margin-top: 1.5em; margin-bottom: 0.5em; }
article p { margin-bottom: 1em; }
article code { background: var(--border); padding: 0.1em 0.3em; border-radius: 3px; font-size: 0.9em; }
article pre { background: var(--border); padding: 1rem; border-radius: 6px; overflow-x: auto; margin: 1em 0; }
article pre code { background: none; padding: 0; }
article table { border-collapse: collapse; width: 100%; margin: 1em 0; }
article th, article td { border: 1px solid var(--border); padding: 0.5em; text-align: left; }
article blockquote { border-left: 3px solid var(--accent); padding-left: 1em; margin: 1em 0; opacity: 0.85; }
.entity-ref { color: var(--accent); font-weight: 500; }
.entity-metrics { font-size: 0.85rem; opacity: 0.7; margin: 0.25em 0; }
.site-footer { padding: 2rem; border-top: 1px solid var(--border); text-align: center; font-size: 0.85rem; opacity: 0.7; margin-top: 4rem; }"#
}

const fn default_footer() -> &'static str {
    r#"<p>Generated by <a href="https://git.primals.eco/ecoPrimals/petalTongue">petalTongue</a> — sovereign static site rendering</p>"#
}

/// Tube-face sheet for nestgate.io. The served `senses-redox.css` is this string.
#[must_use]
pub const fn nestgate_css() -> &'static str {
    r#"/* senses-redox.css — tube face, owned by petalTongue::site_builder::nestgate_css */
:root {
  --bg: #05080f;
  --card: #09101d;
  --line: rgba(74, 222, 128, 0.24);
  --fg: #e2e8f0;
  --dim: #94a3b8;
  --mint: #4ade80;
  --cyan: #2dd4bf;
  --gold: #fde047;
  --violet: #c084fc;
}
* { box-sizing: border-box; }
html, body {
  margin: 0; padding: 0;
  background: radial-gradient(circle at 50% 0%, #0c1629 0%, var(--bg) 68%);
  color: var(--fg);
  font-family: ui-monospace, "Cascadia Code", "JetBrains Mono", Menlo, monospace;
  min-height: 100vh;
}
.sn-top, .grx-hdr {
  position: sticky; top: 0; z-index: 90;
  background: rgba(5, 8, 15, 0.92);
  backdrop-filter: blur(10px);
  border-bottom: 1px solid var(--line);
  padding: 7px 14px;
  display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px;
}
.sn-brand { display: flex; align-items: center; gap: 10px; flex-wrap: wrap; }
.sn-brand strong, .grx-brand { color: var(--mint); font-size: 13px; font-weight: 700; letter-spacing: 0.04em; }
.sn-links { display: flex; flex-wrap: wrap; gap: 6px; }
.sn-links a, .grx-vbtn {
  color: #cbd5e1; text-decoration: none; font: 600 10.8px/1.2 inherit;
  padding: 5px 10px; border-radius: 999px; cursor: pointer;
  border: 1px solid rgba(148, 163, 184, 0.28);
  background: rgba(15, 23, 42, 0.78);
}
.sn-links a:hover, .sn-links a.hot, .grx-vbtn:hover, .grx-vbtn.active {
  border-color: var(--mint); color: #86efac; background: rgba(20, 83, 45, 0.35);
}
.sn-pulse { display: flex; align-items: center; gap: 8px; font-size: 10.5px; color: var(--dim); flex-wrap: wrap; }
.sn-pill {
  padding: 2px 8px; border-radius: 999px;
  background: rgba(45, 212, 191, 0.12); border: 1px solid rgba(45, 212, 191, 0.35);
  color: #99f6e4; font-weight: 600;
}
.sn-wrap, .grx-shell { max-width: 1280px; margin: 0 auto; padding: 8px 12px 68px; }
.sn-tabs {
  display: flex; flex-wrap: wrap; gap: 5px;
  margin: 8px 0; padding: 7px;
  background: rgba(9, 16, 29, 0.88);
  border: 1px solid var(--line); border-radius: 10px;
}
.sn-tab {
  cursor: pointer; font: 600 10.8px/1.2 inherit;
  padding: 6px 10px; border-radius: 7px;
  border: 1px solid rgba(148, 163, 184, 0.24);
  background: #060b14; color: #cbd5e1;
}
.sn-tab:hover { border-color: var(--cyan); color: #fff; }
.sn-tab.active {
  background: linear-gradient(135deg, rgba(74,222,128,0.22), rgba(45,212,191,0.18));
  border-color: var(--mint); color: #ecfdf5;
}
.sn-grid2 { display: grid; grid-template-columns: 1.15fr 1fr; gap: 10px; margin-top: 8px; }
.sn-grid3 { display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px; margin-top: 8px; }
@media (max-width: 960px) { .sn-grid2, .sn-grid3 { grid-template-columns: 1fr; } }
.sn-box, .grx-card {
  background: var(--card); border: 1px solid rgba(148, 163, 184, 0.22);
  border-radius: 10px; padding: 12px; margin-bottom: 10px;
}
.sn-box h3, .grx-card h3 { margin: 0 0 8px; font-size: 12px; color: #86efac; display: flex; justify-content: space-between; align-items: center; }
.sn-kv { font-size: 10.5px; color: #cbd5e1; line-height: 1.55; }
.sn-frame { width: 100%; height: 74vh; border: 1px solid var(--line); border-radius: 10px; background: #05080f; }"#
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::{DocumentNode, Inline, NavPage, NavSection, PageMeta, SearchEntry};

    fn sample_content() -> SiteContent {
        SiteContent {
            pages: vec![
                DocumentNode::Page {
                    meta: PageMeta {
                        title: "Home".into(),
                        description: Some("Welcome to primals.eco".into()),
                        path: "/".into(),
                        ..PageMeta::default()
                    },
                    body: vec![DocumentNode::Paragraph {
                        inlines: vec![Inline::Text("Welcome to the ecosystem.".into())],
                    }],
                },
                DocumentNode::Page {
                    meta: PageMeta {
                        title: "About".into(),
                        description: Some("About ecoPrimals".into()),
                        path: "/about".into(),
                        ..PageMeta::default()
                    },
                    body: vec![DocumentNode::Heading {
                        level: 2,
                        inlines: vec![Inline::Text("About Us".into())],
                        id: "about-us".into(),
                    }],
                },
            ],
            nav: vec![NavSection {
                title: "Pages".into(),
                path: "/".into(),
                active: true,
                pages: vec![
                    NavPage {
                        title: "Home".into(),
                        path: "/".into(),
                        current: true,
                    },
                    NavPage {
                        title: "About".into(),
                        path: "/about".into(),
                        current: false,
                    },
                ],
            }],
            search_index: vec![SearchEntry {
                title: "Home".into(),
                path: "/".into(),
                description: Some("Welcome page".into()),
                body_preview: "Welcome to the ecosystem.".into(),
            }],
            entity_registry: HashMap::new(),
        }
    }

    #[test]
    fn site_builder_produces_pages() {
        let content = sample_content();
        let layout = SiteLayout::default();
        let builder = SiteBuilder::new(layout);
        let site = builder.build(&content).expect("build should succeed");

        assert!(site.files.contains_key("index.html"));
        assert!(site.files.contains_key("about/index.html"));
        assert!(site.files.contains_key("search-index.json"));
        assert_eq!(site.file_count(), 3);
    }

    #[test]
    fn rendered_page_has_layout() {
        let content = sample_content();
        let layout = SiteLayout::default();
        let builder = SiteBuilder::new(layout);
        let site = builder.build(&content).unwrap();

        let home = String::from_utf8(site.files["index.html"].to_vec()).unwrap();
        assert!(home.contains("<!DOCTYPE html>"));
        assert!(home.contains("primals.eco"));
        assert!(home.contains("site-header"));
        assert!(home.contains("site-footer"));
        assert!(home.contains("Welcome to the ecosystem"));
        assert!(home.contains("petalTongue"));
    }

    #[test]
    fn rendered_page_has_nav() {
        let content = sample_content();
        let layout = SiteLayout::default();
        let builder = SiteBuilder::new(layout);
        let site = builder.build(&content).unwrap();

        let home = String::from_utf8(site.files["index.html"].to_vec()).unwrap();
        assert!(home.contains("site-nav"));
        assert!(home.contains("About"));
    }

    #[test]
    fn nestgate_faces_emit_the_four_tube_pages() {
        let faces = nestgate_faces();
        assert_eq!(faces.len(), 5);
        let forge = faces.iter().find(|f| f.file == "forge.html").expect("forge face");
        assert!(forge.body.contains("ecoPrimals"));
        assert!(forge.body.contains("Willis"));
        for face in &faces {
            let page = render_nestgate_face(face);
            assert!(page.contains(&format!("id=\"{}\"", face.stage)));
            assert!(page.contains("gaia-hoist.js"));
            assert!(page.contains("senses-redox.css"));
            assert!(page.contains("class=\"sn-top\""));
            assert!(page.contains("class=\"hot\""));
            assert!(page.contains("./forge"));
        }
    }

    #[test]
    fn nestgate_layout_inlines_the_tube_sheet() {
        let content = sample_content();
        let site = SiteBuilder::new(SiteLayout::nestgate())
            .build(&content)
            .expect("nestgate build");
        let home = String::from_utf8(site.files["index.html"].to_vec()).unwrap();
        assert!(home.contains("<style>"));
        assert!(home.contains("--mint"));
        assert!(home.contains(".sn-top"));
        assert!(!home.contains("rel=\"stylesheet\""));
        assert!(!site.files.contains_key("search-index.json"));
    }

    #[test]
    fn rendered_page_has_css() {
        let content = sample_content();
        let layout = SiteLayout::default();
        let builder = SiteBuilder::new(layout);
        let site = builder.build(&content).unwrap();

        let home = String::from_utf8(site.files["index.html"].to_vec()).unwrap();
        assert!(home.contains("<style>"));
        assert!(home.contains("--accent"));
    }

    #[test]
    fn in_memory_source_loads() {
        let content = sample_content();
        let source = InMemorySource::new(content.clone());
        assert_eq!(source.source_id(), "in-memory");
        let loaded = source.load().unwrap();
        assert_eq!(loaded.pages.len(), content.pages.len());
    }

    #[test]
    fn search_index_generated() {
        let content = sample_content();
        let layout = SiteLayout::default();
        let builder = SiteBuilder::new(layout);
        let site = builder.build(&content).unwrap();

        let index = String::from_utf8(site.files["search-index.json"].to_vec()).unwrap();
        let entries: Vec<SearchEntry> = serde_json::from_str(&index).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].title, "Home");
    }

    #[test]
    fn site_builder_without_search_index() {
        let content = sample_content();
        let layout = SiteLayout {
            generate_search_index: false,
            ..SiteLayout::default()
        };
        let builder = SiteBuilder::new(layout);
        let site = builder.build(&content).unwrap();
        assert!(!site.files.contains_key("search-index.json"));
        assert_eq!(site.file_count(), 2);
    }

    #[test]
    fn page_output_path_mapping() {
        let layout = SiteLayout::default();
        let builder = SiteBuilder::new(layout);
        assert_eq!(builder.page_output_path("/"), "index.html");
        assert_eq!(builder.page_output_path("/about"), "about/index.html");
        assert_eq!(
            builder.page_output_path("/primals/beardog"),
            "primals/beardog/index.html"
        );
        assert_eq!(builder.page_output_path("/docs/api.html"), "docs/api.html");
    }
}
