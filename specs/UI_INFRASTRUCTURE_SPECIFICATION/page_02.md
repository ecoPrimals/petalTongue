# UI INFRASTRUCTURE SPECIFICATION — page 2 of 2

## 7. Implementation Roadmap

### Phase 1: Foundation (Complete - v1.6.0) ✅
- ✅ Multi-modal rendering
- ✅ Graph visualization
- ✅ ToadStool basic integration
- ✅ TRUE PRIMAL architecture
- ✅ Primal discovery

### Phase 2: Core Primitives (v2.0.0 - 3 months)
**Priority Order**:
1. 🔲 **Tree Renderer** (1 month)
   - File browser primitive
   - Category navigation
   - Hierarchical data display

2. 🔲 **Table Renderer** (2 weeks)
   - Log viewer
   - Data tables
   - Search results

3. 🔲 **Panel Layout System** (3 weeks)
   - Dockable panels
   - Resizable regions
   - Tab system

4. 🔲 **Command Palette** (1 week)
   - Fuzzy command search
   - Keyboard shortcuts
   - Command registration

5. 🔲 **Form Renderer** (2 weeks)
   - Settings panels
   - Configuration UIs
   - Data entry

### Phase 3: Advanced Features (v2.5.0 - 3 months)
6. 🔲 **Code Renderer** (1 month)
   - Syntax highlighting (via ToadStool)
   - Diff viewer
   - Code editor mode

7. 🔲 **Extension System** (1 month)
   - Extension points
   - WASM module loading
   - Built-in extension API

8. 🔲 **Real-Time Collaboration** (1 month)
   - Presence system
   - Live cursors
   - Change synchronization

### Phase 4: ToadStool Deep Integration (v3.0.0 - 3 months)
9. 🔲 **Compute Offloading** (1 month)
   - Layout computation
   - Syntax highlighting
   - Search indexing

10. 🔲 **Schema-Driven UI** (1 month)
    - Auto-generate forms
    - Layout inference
    - Type-aware rendering

11. 🔲 **AI-Assisted Layout** (1 month via Squirrel)
    - Suggested layouts
    - Automatic responsiveness
    - Accessibility automation

---

## 8. API Design Examples

### 8.1 Building an IDE

```rust
// Build a code editor using petalTongue primitives
let ide = UIBuilder::new()
    // Left sidebar: File tree
    .panel("files", Region::Left, |ui| {
        ui.render_tree(&file_system_root, |file| {
            editor.open(file);
        })
    })
    
    // Center: Code editor
    .panel("editor", Region::Center, |ui| {
        ui.render_code(&current_file, Language::Rust)?;
    })
    
    // Bottom: Terminal + problems
    .panel("bottom", Region::Bottom, |ui| {
        ui.tabs()
            .tab("terminal", render_terminal)
            .tab("problems", render_problems)
            .render()
    })
    
    // Right: Debug panel
    .panel("debug", Region::Right, |ui| {
        ui.render_tree(&call_stack, on_frame_select)?;
        ui.render_table(&variables)?;
    })
    
    // Commands
    .command("save", Shortcut::Ctrl('S'), save_file)
    .command("find", Shortcut::Ctrl('F'), show_find)
    .command("palette", Shortcut::CtrlShift('P'), show_palette)
    
    // ToadStool integration
    .with_toadstool(|toadstool| {
        toadstool.enable_syntax_highlighting();
        toadstool.enable_language_server();
    })
    
    .build()?;
```

### 8.2 Building a Dashboard

```rust
// Build a monitoring dashboard
let dashboard = UIBuilder::new()
    .dashboard(|db| {
        // Metrics row
        db.widget(Metric {
            label: "CPU Usage",
            value: cpu_percent,
            unit: "%",
            threshold: Some(80.0),
        });
        
        db.widget(Metric {
            label: "Memory",
            value: mem_used,
            unit: "GB",
            threshold: Some(16.0),
        });
        
        // Graph row
        db.widget(Graph {
            title: "Network Traffic",
            data: network_time_series,
            kind: GraphKind::Line,
        });
        
        // Alert panel
        db.widget(AlertList {
            alerts: active_alerts,
            on_select: view_alert_details,
        });
    })
    
    // Real-time updates via Songbird
    .subscribe_events(|event| {
        match event {
            Event::MetricUpdate(metric) => dashboard.update(metric),
            Event::Alert(alert) => dashboard.add_alert(alert),
            _ => {}
        }
    })
    
    .build()?;
```

### 8.3 Building a Chat Interface

```rust
// Build a collaboration tool
let chat = UIBuilder::new()
    // Left: User list + channels
    .panel("sidebar", Region::Left, |ui| {
        ui.render_tree(&channels, on_channel_select)?;
        ui.render_tree(&users, on_user_select)?;
    })
    
    // Center: Messages
    .panel("messages", Region::Center, |ui| {
        ui.render_chat(&message_stream)?;
    })
    
    // Bottom: Message input
    .panel("input", Region::Bottom, |ui| {
        ui.text_input(|message| {
            send_message(message);
        })
    })
    
    // Real-time via Songbird
    .subscribe_events(|event| {
        match event {
            Event::Message(msg) => chat.append_message(msg),
            Event::UserJoined(user) => chat.add_user(user),
            Event::UserLeft(user) => chat.remove_user(user),
            Event::Typing(user) => chat.show_typing(user),
            _ => {}
        }
    })
    
    .build()?;
```

---

## 9. Success Metrics

### 9.1 Developer Experience

**Goal**: Make UI creation simple and fast

**Metrics**:
- Lines of code to build basic UI: < 50
- Time to prototype interface: < 1 hour
- Learning curve: < 1 day for basics
- Extension development time: < 1 week

### 9.2 Performance

**Goal**: Fast, responsive, efficient

**Metrics**:
- Frame rate: 60 FPS minimum
- Startup time: < 1 second
- Memory usage: < 100MB base
- ToadStool offload: 10x speedup on heavy operations

### 9.3 Adoption

**Goal**: Become standard UI infrastructure for primal ecosystem

**Metrics**:
- Number of primals using petalTongue: > 5
- Number of custom UIs built: > 10
- Number of extensions: > 20
- Community satisfaction: > 90%

---

## 10. Appendices

### A. Comparison with Existing UI Frameworks

| Feature | petalTongue | egui | iced | gtk | Qt |
|---------|------------|------|------|-----|-----|
| Multi-modal | ✅ | ❌ | ❌ | ❌ | ❌ |
| TUI support | ✅ | ❌ | ❌ | ❌ | ❌ |
| Audio rendering | ✅ | ❌ | ❌ | ❌ | ❌ |
| Primal network | ✅ | ❌ | ❌ | ❌ | ❌ |
| Declarative API | ✅ | Partial | ✅ | ❌ | ❌ |
| Extension system | ✅ | ❌ | ❌ | Limited | ✅ |
| Pure Rust | ✅ | ✅ | ✅ | ❌ | ❌ |

### B. Terminology

- **Primitive**: Basic building block (tree, table, form, etc.)
- **Panel**: Dockable UI region
- **Modality**: Rendering mode (GUI, TUI, Audio, API)
- **Extension**: Third-party plugin that adds functionality
- **ToadStool**: Compute primal for heavy processing
- **Songbird**: Discovery primal for primal network
- **Schema**: Data structure definition that drives UI generation

---

**Status**: Specification complete, ready for implementation  
**Next**: Create tracking document and begin Phase 2 implementation

🌸 **petalTongue v2.0: Universal UI Infrastructure Primal** 🚀

