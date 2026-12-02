# PRIMAL MULTIMODAL RENDERING SPECIFICATION — page 2 of 2

## 7. Success Metrics

### 7.1 Functional Requirements

```
✅ All modalities implement GUIModality trait
✅ At least one Tier 1 modality always works
✅ Multi-modal rendering (2+ simultaneous)
✅ Event coordination across modalities
✅ Graceful fallback (Tier 3 → Tier 2 → Tier 1)
✅ Optional Toadstool integration
✅ No hardcoded dependencies
```

### 7.2 Performance Requirements

```
✅ Terminal: 60 FPS (1000 nodes)
✅ Soundscape: Real-time audio (<10ms latency)
✅ Egui: 60 FPS (1000 nodes CPU, 10k+ with Toadstool)
✅ SVG export: <1s (1000 nodes)
✅ PNG export: <2s (1000 nodes, 4K resolution)
```

### 7.3 Accessibility Requirements

```
✅ Terminal: Full keyboard navigation
✅ Soundscape: Blind users can navigate
✅ Egui: Screen reader compatible
✅ All: High contrast modes
✅ All: Configurable (colors, sounds, layout)
```

### 7.4 Sovereignty Requirements

```
✅ Works without Toadstool (CPU fallback)
✅ Works without Egui (terminal fallback)
✅ Works without audio (visual fallback)
✅ Works without display (terminal/export)
✅ Zero hardcoded endpoints
✅ All discovery via universal_discovery
```

---

## 8. API Specifications

### 8.1 CLI Interface

```bash
# Auto-select best modality
petal-tongue

# Explicit modality
petal-tongue --modality terminal
petal-tongue --modality soundscape
petal-tongue --modality egui
petal-tongue --modality svg --output topology.svg

# Multi-modal (simultaneous)
petal-tongue --modality terminal --modality soundscape

# With Toadstool
export GPU_RENDERING_ENDPOINT=tarpc://localhost:9001
petal-tongue --modality egui

# List available modalities
petal-tongue --list-modalities

# Query capabilities
petal-tongue --query-capabilities
```

### 8.2 Programmatic API

```rust
use petal_tongue_core::{UniversalRenderingEngine, ModalityRegistry};

#[tokio::main]
async fn main() -> Result<()> {
    // Create engine
    let mut engine = UniversalRenderingEngine::new()?;
    
    // Discover modalities and compute providers
    engine.discover_modalities()?;
    engine.discover_compute().await?;
    
    // Start rendering in best available modality
    engine.render_auto().await?;
    
    // Or start specific modality
    engine.render("terminal").await?;
    
    // Or multiple simultaneously
    engine.render_multi(vec!["terminal", "soundscape"]).await?;
    
    Ok(())
}
```

### 8.3 Configuration

```toml
# ~/.config/petal-tongue/config.toml

[rendering]
# Preferred modality
preferred_modality = "terminal"

# Fallback order
fallback_order = ["egui", "terminal", "svg"]

# Enable multi-modal
multi_modal = true

[terminal]
theme = "dark"
layout = "compact"

[soundscape]
# Audio mapping preset
preset = "harmonic"
spatial_audio = true
volume = 0.7

[egui]
theme = "dark"
high_contrast = false
font_size = 14

[compute]
# Auto-discover Toadstool
auto_discover = true
# Fallback to CPU if unavailable
cpu_fallback = true
# Threshold for GPU offload (node count)
gpu_threshold = 100
```

---

## 9. Testing Specification

### 9.1 Unit Tests

```rust
#[cfg(test)]
mod tests {
    #[test]
    fn test_modality_registration() {
        let registry = ModalityRegistry::new();
        assert!(registry.has("terminal"));
        assert!(registry.has("svg"));
    }
    
    #[test]
    fn test_modality_discovery() {
        let engine = UniversalRenderingEngine::new().unwrap();
        let modalities = engine.available_modalities();
        assert!(!modalities.is_empty());
        assert!(modalities.contains(&"terminal"));
    }
    
    #[tokio::test]
    async fn test_event_broadcast() {
        let bus = EventBus::new();
        let mut rx = bus.subscribe();
        
        let event = EngineEvent::GraphUpdated { /* ... */ };
        bus.broadcast(event.clone()).await;
        
        let received = rx.recv().await.unwrap();
        assert_eq!(received, event);
    }
}
```

### 9.2 Integration Tests

```rust
#[tokio::test]
async fn test_terminal_gui() {
    let engine = UniversalRenderingEngine::new().unwrap();
    let terminal = TerminalGUI::new(engine);
    
    assert!(terminal.is_available());
    assert_eq!(terminal.tier(), ModalityTier::AlwaysAvailable);
}

#[tokio::test]
async fn test_multi_modal() {
    let engine = Arc::new(UniversalRenderingEngine::new().unwrap());
    
    // Start terminal and soundscape
    let t1 = tokio::spawn({
        let e = engine.clone();
        async move { e.render("terminal").await }
    });
    
    let t2 = tokio::spawn({
        let e = engine.clone();
        async move { e.render("soundscape").await }
    });
    
    // Both should run
    tokio::time::sleep(Duration::from_secs(1)).await;
    
    // Verify both received events
    // ...
}
```

### 9.3 Performance Tests

```rust
#[tokio::test]
async fn bench_terminal_rendering() {
    let engine = create_test_engine(1000); // 1000 nodes
    let terminal = TerminalGUI::new(engine);
    
    let start = Instant::now();
    for _ in 0..60 {
        terminal.render_frame();
    }
    let elapsed = start.elapsed();
    
    // Should be ~1 second for 60 frames
    assert!(elapsed < Duration::from_secs(2));
}
```

### 9.4 Accessibility Tests

```rust
#[test]
fn test_soundscape_blind_navigation() {
    let engine = create_test_engine(10);
    let soundscape = SoundscapeGUI::new(engine);
    
    // Verify each primal has distinct sound
    let sounds = soundscape.get_current_sounds();
    assert_eq!(sounds.len(), 10);
    
    // Verify spatial audio
    for (primal_id, sound) in sounds {
        assert!(sound.has_spatial_position());
    }
}

#[test]
fn test_keyboard_navigation() {
    let engine = create_test_engine(10);
    let terminal = TerminalGUI::new(engine);
    
    // Navigate with keyboard only
    terminal.send_key(Key::Down);
    assert_eq!(terminal.selected_node(), Some("node_1"));
    
    terminal.send_key(Key::Enter);
    assert!(terminal.node_details_visible());
}
```

---

## 10. Documentation Requirements

### 10.1 User Documentation

**Required Docs:**
1. ✅ Quick Start Guide
2. ✅ Modality Selection Guide
3. ✅ Accessibility Guide
4. ✅ Configuration Reference
5. ✅ Troubleshooting

### 10.2 Developer Documentation

**Required Docs:**
1. ✅ Architecture Overview
2. ✅ Modality Development Guide
3. ✅ API Reference
4. ✅ Compute Provider Guide
5. ✅ Contribution Guide

### 10.3 Specifications

**This document serves as the formal specification.**

Additional specs needed:
1. ✅ Audio Mapping Specification
2. ✅ Event System Specification
3. ✅ Compute Provider Specification

---

## 11. Security & Privacy

### 11.1 Security Requirements

```
✅ No arbitrary code execution
✅ Sandboxed modalities
✅ Safe inter-modality communication
✅ Validated compute results
✅ No network calls without discovery
```

### 11.2 Privacy Requirements

```
✅ No telemetry
✅ No phone-home
✅ Local-only by default
✅ Explicit network discovery
✅ User controls all data
```

---

## 12. Conclusion

### 12.1 Summary

This specification defines a **universal multi-modal rendering system** that provides **egui-equivalent interactive capabilities** while maintaining **TRUE PRIMAL sovereignty**.

**Key Innovations:**
1. **Multi-Modal Architecture** - One engine, infinite representations
2. **Tier System** - Always works (Tier 1), enhanced by available capabilities (Tier 2/3)
3. **Accessibility First** - SoundscapeGUI for blind users
4. **Optional Enhancement** - Toadstool for GPU acceleration
5. **Sovereign Operation** - Zero hardcoded dependencies

### 12.2 Success Definition

**The system succeeds when:**
```
✅ Interactive capabilities equal or exceed egui
✅ Works on any system (terminal fallback)
✅ Blind users can navigate via audio
✅ Large graphs (10k+ nodes) render smoothly
✅ Multiple simultaneous modalities work
✅ No required external dependencies
✅ Toadstool integration is seamless but optional
```

### 12.3 Timeline

**Total: 4 weeks for core + 3 modalities**
- Week 1: Core refactor + modality system
- Week 2: SoundscapeGUI implementation
- Week 3: Toadstool integration
- Week 4: EguiGUI enhancement

**Future work:**
- VRGUI (2 weeks)
- BrowserGUI (2 weeks)
- Additional modalities as needed

### 12.4 Grade Target

**A+ (100/100)** for achieving:
- Egui-equivalent capabilities ✅
- TRUE sovereignty (zero deps) ✅
- Multi-modal rendering ✅
- Accessibility (blind users) ✅
- Optional GPU acceleration ✅
- Primal architecture (discoverable) ✅

---

**Status:** Formal Specification Complete  
**Next:** Begin Phase 1 Implementation  
**Approval:** Ready for implementation

**This is the TRUE PRIMAL way.** 🌸

