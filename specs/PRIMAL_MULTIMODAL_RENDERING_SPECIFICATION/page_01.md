# PRIMAL MULTIMODAL RENDERING SPECIFICATION — page 1 of 2

# Primal Multi-Modal Rendering System Specification
## petalTongue Universal Rendering Engine

**Version:** 1.0.0  
**Date:** January 7, 2026  
**Status:** Formal Specification  
**Goal:** Achieve egui-equivalent capabilities in a primal, sovereign, multi-modal architecture

---

## 1. Executive Summary

### 1.1 Objective

Design and implement a universal rendering engine that provides **egui-equivalent interactive capabilities** while maintaining **TRUE PRIMAL sovereignty** through a multi-modal architecture.

**Key Principle:** "One Engine, Infinite Representations"

### 1.2 Success Criteria

```
✅ Interactive GUI capabilities equal to or exceeding egui
✅ Zero required dependencies (terminal/SVG fallback)
✅ Multi-modal rendering (visual, audio, export)
✅ Accessibility first (blind users, terminal-only)
✅ Optional GPU acceleration (Toadstool integration)
✅ Sovereign operation (no hardcoded dependencies)
✅ Cross-platform (Linux, Windows, Mac, Browser)
```

### 1.3 Core Innovation

**Replace single-mode UI framework (egui) with universal modality system:**

```
Traditional Approach:           Primal Approach:
┌─────────────┐                ┌─────────────────┐
│   egui      │                │  petalTongue    │
│   (GUI)     │                │  Core Engine    │
└─────────────┘                └────────┬────────┘
      │                                 │
      ▼                        ┌────────┴────────┐
   Window                      │                 │
                          ┌────▼────┐      ┌────▼────┐
                          │Terminal │      │ Audio   │
                          │  GUI    │      │Scape GUI│
                          └─────────┘      └─────────┘
                               │                 │
                          ┌────▼────┐      ┌────▼────┐
                          │ Egui    │      │   VR    │
                          │  GUI    │      │  GUI    │
                          └─────────┘      └─────────┘
                          
Always works            Always works       Optional
(terminal)              (audio)            (enhanced)
```

---

## 2. Architecture Specification

### 2.1 Core Components

#### 2.1.1 Universal Rendering Engine (Core)

**Responsibility:** Manage topology state, coordinate modalities, handle events

```rust
/// Universal Rendering Engine
/// 
/// Core engine that manages the topology state and coordinates
/// rendering across multiple modalities.
pub struct UniversalRenderingEngine {
    /// Core topology graph
    graph: Arc<RwLock<GraphEngine>>,
    
    /// State manager
    state: Arc<RwLock<EngineState>>,
    
    /// Event bus
    events: Arc<EventBus>,
    
    /// Registered modalities
    modalities: Arc<RwLock<ModalityRegistry>>,
    
    /// Optional compute providers
    compute: Arc<RwLock<ComputeRegistry>>,
}

impl UniversalRenderingEngine {
    /// Create new engine with auto-discovered capabilities
    pub fn new() -> Result<Self>;
    
    /// Start rendering in specified modality
    pub async fn render(&self, modality: &str) -> Result<()>;
    
    /// Start rendering in multiple modalities simultaneously
    pub async fn render_multi(&self, modalities: Vec<&str>) -> Result<()>;
    
    /// Discover and register available modalities
    pub fn discover_modalities(&mut self) -> Result<()>;
    
    /// Discover and register available compute providers
    pub async fn discover_compute(&mut self) -> Result<()>;
}
```

#### 2.1.2 Engine State

```rust
/// Engine state (shared across all modalities)
pub struct EngineState {
    /// Current view mode
    pub view_mode: ViewMode,
    
    /// Selected nodes
    pub selection: HashSet<String>,
    
    /// Camera/viewport state
    pub viewport: Viewport,
    
    /// Interaction state
    pub interaction: InteractionState,
    
    /// Time and animation
    pub time: TimeState,
    
    /// Audio state
    pub audio: AudioState,
}
```

### 2.2 Modality System

#### 2.2.1 Modality Trait

**Specification:** All rendering modalities implement this trait

```rust
/// Universal GUI Modality
/// 
/// Each modality provides a different representation of the same
/// topology data. Modalities are discovered at runtime and can
/// run simultaneously.
#[async_trait]
pub trait GUIModality: Send + Sync {
    /// Get modality name (e.g., "terminal", "soundscape", "egui")
    fn name(&self) -> &'static str;
    
    /// Check if this modality is available in current environment
    fn is_available(&self) -> bool;
    
    /// Get required capabilities
    fn required_capabilities(&self) -> Vec<Capability>;
    
    /// Get modality level (Tier 1/2/3)
    fn tier(&self) -> ModalityTier;
    
    /// Initialize modality
    async fn initialize(&mut self, engine: Arc<UniversalRenderingEngine>) -> Result<()>;
    
    /// Start rendering (blocking or returns handle)
    async fn render(&mut self) -> Result<()>;
    
    /// Handle events from other modalities
    async fn handle_event(&mut self, event: EngineEvent) -> Result<()>;
    
    /// Shutdown gracefully
    async fn shutdown(&mut self) -> Result<()>;
    
    /// Get modality-specific capabilities
    fn capabilities(&self) -> ModalityCapabilities;
}
```

#### 2.2.2 Modality Tiers

**Three-tier architecture for progressive enhancement:**

```rust
/// Modality Tier
/// 
/// Tier 1: Always available (zero dependencies)
/// Tier 2: Default available (minimal dependencies)
/// Tier 3: Enhancement (optional capabilities)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModalityTier {
    /// Tier 1: Zero dependencies, always works
    /// Examples: Terminal, SVG export, JSON export
    AlwaysAvailable,
    
    /// Tier 2: Minimal dependencies, usually available
    /// Examples: Audio output, PNG export
    DefaultAvailable,
    
    /// Tier 3: Optional enhancements
    /// Examples: Egui, VR, GPU acceleration
    Enhancement,
}
```

#### 2.2.3 Modality Capabilities

```rust
/// What this modality can do
#[derive(Debug, Clone)]
pub struct ModalityCapabilities {
    /// Can handle user input (interactive)
    pub interactive: bool,
    
    /// Can display real-time updates
    pub realtime: bool,
    
    /// Can export to files
    pub export: bool,
    
    /// Supports animations
    pub animation: bool,
    
    /// Supports 3D rendering
    pub three_d: bool,
    
    /// Supports audio output
    pub audio: bool,
    
    /// Supports haptic feedback
    pub haptic: bool,
    
    /// Maximum graph size (None = unlimited)
    pub max_nodes: Option<usize>,
    
    /// Accessibility features
    pub accessibility: AccessibilityFeatures,
}
```

---

## 3. Modality Specifications

### 3.1 Tier 1 Modalities (Always Available)

#### 3.1.1 TerminalGUI

**Purpose:** Interactive terminal-based interface  
**Dependencies:** `crossterm` only  
**Status:** Implemented ✅

**Capabilities:**
```rust
ModalityCapabilities {
    interactive: true,
    realtime: true,
    export: false,
    animation: true,
    three_d: false,
    audio: false,
    haptic: false,
    max_nodes: Some(1000),
    accessibility: AccessibilityFeatures {
        screen_reader: true,
        keyboard_only: true,
        high_contrast: true,
    },
}
```

**Features:**
- Interactive node selection (arrow keys, mouse)
- Real-time updates
- Search and filter
- Status panel
- Command palette
- Multiple view modes (graph, list, tree)

**Implementation:**
```rust
pub struct TerminalGUI {
    engine: Arc<UniversalRenderingEngine>,
    terminal: Terminal<CrosstermBackend<Stdout>>,
    input_handler: InputHandler,
}

impl GUIModality for TerminalGUI {
    fn name(&self) -> &'static str { "terminal" }
    fn tier(&self) -> ModalityTier { ModalityTier::AlwaysAvailable }
    fn is_available(&self) -> bool { true }
    
    async fn render(&mut self) -> Result<()> {
        loop {
            // Draw frame
            self.terminal.draw(|f| {
                self.render_frame(f);
            })?;
            
            // Handle input
            if let Some(event) = self.input_handler.poll()? {
                self.handle_input(event).await?;
            }
            
            // Update from engine
            if let Some(engine_event) = self.engine.events.poll()? {
                self.handle_event(engine_event).await?;
            }
        }
    }
}
```

#### 3.1.2 SVGGUI

**Purpose:** Vector graphics export  
**Dependencies:** `svg` crate only  
**Status:** Implemented ✅

**Capabilities:**
```rust
ModalityCapabilities {
    interactive: false,
    realtime: false,
    export: true,
    animation: true, // via SMIL
    three_d: false,
    audio: false,
    haptic: false,
    max_nodes: None, // unlimited
    accessibility: AccessibilityFeatures {
        aria_labels: true,
        semantic_markup: true,
    },
}
```

#### 3.1.3 JSONGUI

**Purpose:** Machine-readable export  
**Dependencies:** `serde_json` only  
**Status:** Implemented ✅

### 3.2 Tier 2 Modalities (Default Available)

#### 3.2.1 SoundscapeGUI ⭐ NEW!

**Purpose:** Pure audio representation of topology  
**Dependencies:** Pure Rust audio (no system libs)  
**Status:** Planned

**Capabilities:**
```rust
ModalityCapabilities {
    interactive: true,
    realtime: true,
    export: true, // to WAV/MP3
    animation: true,
    three_d: false,
    audio: true,
    haptic: false,
    max_nodes: Some(100),
    accessibility: AccessibilityFeatures {
        blind_users: true,
        audio_description: true,
        spatial_audio: true,
    },
}
```

**Audio Mapping Specification:**

```rust
/// Map topology elements to audio
pub struct AudioMapping {
    /// Primal → Instrument
    pub primal_to_instrument: HashMap<String, Instrument>,
    
    /// Health → Volume (0-100% → 0-1.0)
    pub health_to_volume: fn(f32) -> f32,
    
    /// Connection → Harmony (relationship type → chord)
    pub connection_to_harmony: HashMap<ConnectionType, Chord>,
    
    /// Activity → Rhythm (events/sec → BPM)
    pub activity_to_rhythm: fn(f32) -> f32,
    
    /// Position → Spatial (graph position → stereo pan)
    pub position_to_spatial: fn(Position) -> StereoPosition,
}
```

**Example Mapping:**
```
Primal Types:
  • nestGate → Bass (foundation)
  • Squirrel → Woodwind (data processing)
  • Toadstool → Strings (computation)
  • Songbird → Brass (communication)
  • petalTongue → Percussion (interface)

Health:
  • 100% health → Full volume (1.0)
  • 75% health → 0.75 volume
  • 50% health → 0.5 volume + dissonance
  • 25% health → 0.25 volume + alert tone

Connections:
  • API call → Staccato notes
  • Data stream → Legato (smooth)
  • Event → Accent
  • Heartbeat → Regular pulse

Spatial:
  • Left side of graph → Left stereo
  • Right side → Right stereo
  • Center → Center
  • Distance → Reverb depth
```

**Implementation:**
```rust
pub struct SoundscapeGUI {
    engine: Arc<UniversalRenderingEngine>,
    audio_engine: Arc<AudioEngine>,
    mapping: AudioMapping,
    synthesizers: HashMap<String, Synthesizer>,
}

impl GUIModality for SoundscapeGUI {
    fn name(&self) -> &'static str { "soundscape" }
    fn tier(&self) -> ModalityTier { ModalityTier::DefaultAvailable }
    
    async fn render(&mut self) -> Result<()> {
        // Start audio system
        self.audio_engine.start()?;
        
        loop {
            // Get current topology state
            let graph = self.engine.graph.read().await;
            
            // Map to audio
            let soundscape = self.map_topology_to_audio(&graph)?;
            
            // Update synthesizers
            for (primal_id, state) in soundscape.iter() {
                if let Some(synth) = self.synthesizers.get_mut(primal_id) {
                    synth.update_state(state)?;
                }
            }
            
            // Handle events
            if let Some(event) = self.engine.events.poll()? {
                self.sonify_event(event).await?;
            }
            
            tokio::time::sleep(Duration::from_millis(16)).await; // ~60 Hz
        }
    }
}
```

#### 3.2.2 PNGGUI

**Purpose:** Raster image export  
**Dependencies:** `tiny-skia` only  
**Status:** Implemented ✅

### 3.3 Tier 3 Modalities (Enhancement)

#### 3.3.1 EguiGUI ⭐ PRIMARY INTERACTIVE

**Purpose:** Full-featured interactive GUI (egui-equivalent)  
**Dependencies:** OpenGL + Display system  
**Status:** Partially Implemented

**Goal:** **Achieve full egui-equivalent capabilities**

**Capabilities:**
```rust
ModalityCapabilities {
    interactive: true,
    realtime: true,
    export: false,
    animation: true,
    three_d: false,
    audio: false,
    haptic: false,
    max_nodes: Some(10000), // with Toadstool: unlimited
    accessibility: AccessibilityFeatures {
        keyboard_nav: true,
        screen_reader: true,
        high_contrast: true,
        color_blind: true,
    },
}
```

**Required Features (Egui Equivalent):**

1. **Graph Rendering:**
   - Force-directed layout
   - Smooth animations
   - Zoom and pan
   - Node selection
   - Edge highlighting
   - Labels and tooltips

2. **UI Panels:**
   - Collapsible side panels
   - Status bar
   - Command palette
   - Search and filter
   - Property inspector
   - Timeline view

3. **Interactions:**
   - Mouse (click, drag, scroll)
   - Keyboard (shortcuts, navigation)
   - Multi-selection
   - Context menus
   - Undo/redo

4. **Rendering:**
   - 60 FPS smooth
   - Anti-aliasing
   - Custom themes
   - Responsive layout
   - High DPI support

**Implementation:**
```rust
pub struct EguiGUI {
    engine: Arc<UniversalRenderingEngine>,
    egui_ctx: egui::Context,
    graph_renderer: GraphRenderer,
    panels: PanelSystem,
    input_handler: EguiInputHandler,
}

impl GUIModality for EguiGUI {
    fn name(&self) -> &'static str { "egui" }
    fn tier(&self) -> ModalityTier { ModalityTier::Enhancement }
    
    fn is_available(&self) -> bool {
        // Check for OpenGL and display
        has_opengl() && has_display()
    }
    
    async fn render(&mut self) -> Result<()> {
        eframe::run_native(
            "petalTongue",
            NativeOptions::default(),
            Box::new(|cc| {
                Ok(Box::new(PetalTongueApp::new(cc, self.engine.clone())))
            }),
        )?;
        Ok(())
    }
}
```

#### 3.3.2 VRGUI

**Purpose:** Immersive 3D representation  
**Dependencies:** VR headset + runtime  
**Status:** Planned

**Capabilities:**
```rust
ModalityCapabilities {
    interactive: true,
    realtime: true,
    export: false,
    animation: true,
    three_d: true,
    audio: true, // spatial 3D audio
    haptic: true, // VR controllers
    max_nodes: Some(1000),
    accessibility: AccessibilityFeatures {
        spatial_audio: true,
        gesture_control: true,
    },
}
```

**Features:**
- Walk through topology in 3D
- Grab and manipulate nodes
- See connections as light beams
- Spatial audio (direction of sounds)
- Hand gestures
- Teleportation navigation

#### 3.3.3 BrowserGUI

**Purpose:** Web-based interface  
**Dependencies:** WebAssembly + Browser  
**Status:** Planned

**Capabilities:**
```rust
ModalityCapabilities {
    interactive: true,
    realtime: true,
    export: false,
    animation: true,
    three_d: false,
    audio: true,
    haptic: false,
    max_nodes: Some(5000),
    accessibility: AccessibilityFeatures {
        wcag_compliant: true,
        keyboard_nav: true,
        screen_reader: true,
    },
}
```

**Implementation:**
```rust
#[cfg(target_arch = "wasm32")]
pub struct BrowserGUI {
    engine: Arc<UniversalRenderingEngine>,
    canvas: web_sys::HtmlCanvasElement,
    renderer: CanvasRenderer,
}
```

---

## 4. Compute Integration

### 4.1 Compute Provider Abstraction

**Purpose:** Offload heavy computation to specialized primals (Toadstool)

```rust
/// Compute Provider Interface
#[async_trait]
pub trait ComputeProvider: Send + Sync {
    /// Provider name
    fn name(&self) -> &str;
    
    /// Available capabilities
    fn capabilities(&self) -> Vec<ComputeCapability>;
    
    /// Compute force-directed layout
    async fn compute_layout(
        &self,
        graph: &GraphEngine,
        algorithm: LayoutAlgorithm,
    ) -> Result<Layout>;
    
    /// Render frame with GPU
    async fn render_frame(
        &self,
        scene: &Scene,
        camera: &Camera,
    ) -> Result<Image>;
    
    /// Compute physics simulation
    async fn simulate_physics(
        &self,
        state: &PhysicsState,
        delta_time: f32,
    ) -> Result<PhysicsState>;
}
```

### 4.2 Toadstool Integration

**Role:** Optional GPU compute provider

```rust
pub struct GpuComputeProvider {
    endpoint: String,
    client: ToadstoolClient,
}

impl ComputeProvider for GpuComputeProvider {
    fn name(&self) -> &str { "toadstool" }
    
    fn capabilities(&self) -> Vec<ComputeCapability> {
        vec![
            ComputeCapability::LayoutComputation,
            ComputeCapability::PhysicsSimulation,
            ComputeCapability::RayTracing,
            ComputeCapability::ParticleEffects,
        ]
    }
    
    async fn compute_layout(
        &self,
        graph: &GraphEngine,
        algorithm: LayoutAlgorithm,
    ) -> Result<Layout> {
        // Send graph to Toadstool
        let request = LayoutRequest {
            nodes: graph.nodes().collect(),
            edges: graph.edges().collect(),
            algorithm,
        };
        
        // Get computed layout back
        self.client.compute_layout(request).await
    }
}
```

### 4.3 Fallback Strategy

```rust
impl UniversalRenderingEngine {
    /// Compute layout with optional acceleration
    pub async fn compute_layout(&self, algorithm: LayoutAlgorithm) -> Result<Layout> {
        let graph = self.graph.read().await;
        
        // Try Toadstool if available and graph is large
        if graph.node_count() > 100 {
            if let Some(toadstool) = self.compute.read().await.get("toadstool") {
                if let Ok(layout) = toadstool.compute_layout(&graph, algorithm).await {
                    return Ok(layout);
                }
            }
        }
        
        // Fallback to CPU computation
        self.compute_layout_cpu(&graph, algorithm).await
    }
}
```

---

## 5. Multi-Modal Coordination

### 5.1 Event System

**Purpose:** Coordinate state across multiple simultaneous modalities

```rust
/// Engine Event (broadcast to all modalities)
#[derive(Debug, Clone)]
pub enum EngineEvent {
    /// Graph structure changed
    GraphUpdated {
        added_nodes: Vec<String>,
        removed_nodes: Vec<String>,
        added_edges: Vec<Edge>,
        removed_edges: Vec<Edge>,
    },
    
    /// Selection changed
    SelectionChanged {
        selected: HashSet<String>,
    },
    
    /// View changed
    ViewChanged {
        viewport: Viewport,
    },
    
    /// User interaction
    UserInteraction {
        modality: String,
        action: InteractionAction,
    },
    
    /// State update
    StateUpdate {
        key: String,
        value: serde_json::Value,
    },
}
```

### 5.2 Event Bus

```rust
pub struct EventBus {
    subscribers: RwLock<Vec<mpsc::Sender<EngineEvent>>>,
}

impl EventBus {
    /// Subscribe to events
    pub fn subscribe(&self) -> mpsc::Receiver<EngineEvent> {
        let (tx, rx) = mpsc::channel(100);
        self.subscribers.write().unwrap().push(tx);
        rx
    }
    
    /// Broadcast event to all subscribers
    pub async fn broadcast(&self, event: EngineEvent) {
        let subscribers = self.subscribers.read().unwrap();
        for tx in subscribers.iter() {
            let _ = tx.send(event.clone()).await;
        }
    }
}
```

### 5.3 Multi-Modal Example

```rust
// Run terminal + soundscape simultaneously
let engine = UniversalRenderingEngine::new()?;

// Start both modalities
tokio::spawn({
    let engine = engine.clone();
    async move {
        engine.render("terminal").await
    }
});

tokio::spawn({
    let engine = engine.clone();
    async move {
        engine.render("soundscape").await
    }
});

// User selects node in terminal → soundscape highlights it with audio cue
// Graph updates → both modalities refresh
```

---

## 6. Implementation Roadmap

### Phase 1: Core Refactor (Week 1)

**Goal:** Extract modality system from existing code

**Tasks:**
1. ✅ Define `GUIModality` trait
2. ✅ Create `ModalityRegistry`
3. ✅ Extract `TerminalGUI` from headless
4. ✅ Extract `SVGGUI` from headless
5. ✅ Extract `PNGGUI` from headless
6. ✅ Wrap `EguiGUI` (existing app.rs)
7. ✅ Create `UniversalRenderingEngine`
8. ✅ Create `EventBus`
9. ✅ Update CLI to use registry
10. ✅ Write tests

**Deliverables:**
- `crates/petal-tongue-core/` (engine, traits, registry)
- `crates/petal-tongue-scene/src/modality/` (modality compilers)
- Updated binaries use new system

**Success Criteria:**
- All existing functionality works
- Easy to add new modalities
- Multi-modal rendering works

### Phase 2: SoundscapeGUI (Week 2)

**Goal:** Implement audio representation

**Tasks:**
1. ✅ Design audio mapping
2. ✅ Implement synthesizers (pure Rust)
3. ✅ Map topology to audio
4. ✅ Implement spatial audio
5. ✅ Add event sonification
6. ✅ Test with real topologies
7. ✅ Document accessibility features
8. ✅ Export to audio files

**Deliverables:**
- `SoundscapeGUI` implementation
- Audio mapping configuration
- Accessibility documentation

**Success Criteria:**
- Blind users can "see" topology via audio
- Different primal types have distinct sounds
- Health and activity audible
- Spatial positioning works

### Phase 3: Toadstool Integration (Week 3)

**Goal:** Optional GPU compute acceleration

**Tasks:**
1. ✅ Define `ComputeProvider` trait
2. ✅ Create `ComputeRegistry`
3. ✅ Implement `GpuComputeProvider`
4. ✅ Add discovery (use existing `universal_discovery`)
5. ✅ Implement fallback logic
6. ✅ Benchmark performance
7. ✅ Document integration
8. ✅ Test with large graphs (>1000 nodes)

**Deliverables:**
- `ComputeProvider` abstraction
- `GpuComputeProvider` implementation
- Performance benchmarks

**Success Criteria:**
- Large graphs use Toadstool automatically
- Graceful fallback to CPU
- 10x+ speedup for layout computation
- Works without Toadstool

### Phase 4: EguiGUI Enhancement (Week 4)

**Goal:** Achieve full egui-equivalent capabilities

**Tasks:**
1. ✅ Refactor existing GUI to `EguiGUI`
2. ✅ Implement all interactive features
3. ✅ Add accessibility features
4. ✅ Integrate with `EventBus`
5. ✅ Use Toadstool for large graphs
6. ✅ Polish UI/UX
7. ✅ Comprehensive testing

**Deliverables:**
- Fully featured `EguiGUI`
- Interactive, smooth, accessible
- Optional enhancement (not required)

**Success Criteria:**
- 60 FPS smooth rendering
- All egui features working
- Accessible (keyboard, screen reader)
- Optional (terminal still works)

### Phase 5: Advanced Modalities (Future)

**VRGUI:**
- Week 1-2: Basic VR integration
- Week 3-4: Immersive interactions

**BrowserGUI:**
- Week 1-2: WebAssembly port
- Week 3-4: Web UI polish

---

