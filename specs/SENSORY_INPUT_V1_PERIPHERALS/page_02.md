# SENSORY INPUT V1 PERIPHERALS — page 2 of 2

## Implementation Priority

### Week 1: Screen + Keyboard (Essential)

```rust
// Can display + receive commands = minimal viable interface
let screen = ScreenDiscovery::discover().await.unwrap();
let keyboard = KeyboardDiscovery::discover().await.unwrap();

// Render something
screen.render(&data);

// Wait for confirmation
if let Some(key) = keyboard.wait_for_any_key(Duration::from_secs(5)).await {
    // User saw it and pressed a key!
    screen.confirm_visible = true;
}
```

### Week 2: Mouse + Audio (Enhanced)

```rust
// Add spatial selection
let mouse = MouseDiscovery::discover().await;

// Add audio feedback
let audio = AudioDiscovery::discover().await;
if audio.has_output {
    audio.beep_status(Status::Ready).await;
}
```

### Week 3: Sensor Abstraction

```rust
// Unified interface
let registry = SensorRegistry::discover_all().await;

// Work with any sensor
for event in registry.poll_all().await {
    handle_sensor_event(event);
}
```

### Week 4: Field Mode + Testing

```rust
// Prove it works without screen
let field_mode = FieldMode::new(keyboard, audio);
field_mode.run_field_interface().await?;
```

---

## Testing Strategy

### Sensor Discovery Tests

```rust
#[tokio::test]
async fn test_discover_all_sensors() {
    let registry = SensorRegistry::discover_all().await;
    
    // At minimum, should find SOMETHING
    assert!(!registry.sensors.is_empty());
    
    // Log what we found
    for sensor in &registry.sensors {
        println!("Found: {:?}", sensor.capabilities().sensor_type);
    }
}
```

### Minimal Interaction Tests

```rust
#[tokio::test]
async fn test_screen_verification() {
    let mut screen = ScreenSensor::new(
        ScreenDiscovery::discover().await.unwrap()
    );
    
    // Can we verify ANYTHING about the screen?
    assert!(screen.verify_minimal().await);
}

#[tokio::test]
async fn test_keyboard_any_key() {
    let mut keyboard = KeyboardSensor::new(
        KeyboardDiscovery::discover().await.unwrap()
    );
    
    println!("Press any key within 5 seconds...");
    
    let key = keyboard.wait_for_any_key(Duration::from_secs(5)).await;
    assert!(key.is_some());
}
```

### Field Mode Tests

```rust
#[tokio::test]
async fn test_field_mode() {
    // Verify we can work without screen
    let keyboard = KeyboardDiscovery::discover().await;
    let audio = AudioDiscovery::discover().await;
    
    // If we have BOTH keyboard and audio, field mode is viable
    assert!(keyboard.is_some());
    assert!(audio.has_output || audio.has_input);
}
```

---

## Success Criteria

### v0.3.1 Complete When:

- ✅ Can discover screen, keyboard, mouse, audio
- ✅ Each sensor knows its capabilities
- ✅ Minimal interaction works for each
- ✅ Screen visibility can be verified
- ✅ User interaction is tracked
- ✅ Field mode works (no screen required)
- ✅ Sensor abstraction layer complete
- ✅ Tests pass for all sensors

---

## Future Vision

### "petalTongue can feel them all"

```rust
// Year 2027...
pub enum SensorType {
    // Computer peripherals ✅
    Screen, Keyboard, Mouse, Audio,
    
    // Human sensors ✅
    HeartRate, SkinConductance, EyeTracking, BrainSignals,
    
    // Environmental sensors ✅
    Temperature, Humidity, AirQuality, SoilMoisture,
    LightLevel, SoundLevel, Pressure, WindSpeed,
    
    // Biological sensors ✅
    PlantElectricity, MycelialNetwork, BirdSongs, 
    InsectActivity, SoilMicrobiome,
    
    // Network sensors ✅
    PrimalHeartbeat, ServiceHealth, NetworkLatency,
    
    // Abstract sensors ✅
    UserAttention, SystemHealth, EcosystemBalance,
    CommunityMood, TemporalRhythm,
}
```

**petalTongue becomes aware of everything it can sense,
understands each capability, and adapts its interactions
accordingly. True Universal User Interface.** 🌸

---

**Status**: Specification Complete  
**Priority**: High (foundation for bidirectional UUI)  
**Effort**: 4 weeks (phased implementation)  
**Impact**: Complete sensory awareness

