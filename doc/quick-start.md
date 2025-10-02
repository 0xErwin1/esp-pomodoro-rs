# Quick Start Guide - ESP32 Pomodoro Timer

## Hardware Connections

### Required Components
- ESP32 DevKit / ESP32-S
- 2x Push buttons (normally open)
- 1x Passive buzzer or speaker
- 1x LED (optional, for status)
- Resistors (220Ω for LED, 10kΩ pull-up optional for buttons)
- Breadboard and jumper wires

### Wiring Diagram

```
ESP32 Pin       Component           Notes
---------       ---------           -----
GPIO2     →     LED + 220Ω         Status heartbeat LED (optional)
GPIO18    →     Button 1           Stop button (internal pull-up enabled)
GPIO19    →     Button 2           Next mode button (internal pull-up enabled)
GPIO21    →     Buzzer/Speaker     PWM output for beeps
GND       →     All grounds        Common ground
```

### Button Wiring
Both buttons use **active-LOW** configuration with internal pull-ups:
```
Button → GPIO Pin (when pressed, connects to GND)
Button → GND
```

## Software Setup

### Prerequisites
1. **Rust toolchain** with ESP support:
   ```bash
   rustup toolchain install esp
   ```

2. **espflash** for flashing:
   ```bash
   cargo install espflash
   ```

### Build & Flash

1. **Build the project**:
   ```bash
   cargo build --release
   ```

2. **Flash to ESP32**:
   ```bash
   cargo espflash flash --release --monitor
   ```
   
   Or specify port:
   ```bash
   cargo espflash flash --release --port /dev/ttyUSB0 --monitor
   ```

### Expected Serial Output

When running, you should see:
```
🍅 ESP32 Pomodoro Timer - Rust Edition
=====================================

🍅 Pomodoro Timer Started!
Mode: Work (30 minutes)
Commands: Button 1 = Stop, Button 2 = Next Mode

⏰ Work - 30:00 remaining
⏰ Work - 29:50 remaining
...
```

## Usage Instructions

### Starting a Session
1. **Power on** the ESP32
2. Press **Button 2 (GPIO19)** to switch to desired mode and auto-start
3. Timer begins counting down

### Button Controls

| Button | GPIO | Function |
|--------|------|----------|
| Button 1 | GPIO18 | **Stop** - Stops current timer and resets |
| Button 2 | GPIO19 | **Next Mode** - Cycles through Work → Short Break → Long Break → Work (auto-starts) |

### Timer Modes

| Mode | Duration | Description |
|------|----------|-------------|
| **Work** | 30 minutes | Focus work session |
| **Short Break** | 10 minutes | Quick rest |
| **Long Break** | 15 minutes | Extended rest |

### Audio Feedback
When a timer finishes:
- **3 short beeps** (200ms each)
- Serial message: `✅ [Mode] FINISHED!`
- Console shows: `🔔 BEEP BEEP BEEP!`

### Status LED (GPIO2)
- **Heartbeat blink** every 2 seconds: System alive and running
- 100ms flash indicates firmware is operational

## Troubleshooting

### Build Issues
- **Missing toolchain**: Run `rustup toolchain install esp`
- **Version conflicts**: Clean build with `cargo clean && cargo build --release`

### Flashing Issues
- **Port not found**: Check USB connection, try `ls /dev/ttyUSB*` or `ls /dev/ttyACM*`
- **Permission denied**: Add user to dialout group: `sudo usermod -a -G dialout $USER`
- **Flash fails**: Try holding BOOT button during flash

### Runtime Issues
- **No serial output**: Check baud rate is 115200
- **Buttons not working**: 
  - Verify GPIO connections (18, 19)
  - Check buttons connect to GND when pressed
  - Internal pull-ups are enabled in code
- **No buzzer sound**: 
  - Verify GPIO21 connection
  - Try a different buzzer (active vs passive)
  - Check buzzer polarity

### Monitoring Serial Output
```bash
# Using espflash
cargo espflash monitor

# Using screen
screen /dev/ttyUSB0 115200

# Using minicom
minicom -D /dev/ttyUSB0 -b 115200
```

## Customization

### Changing Timer Durations
Edit `src/pomodoro.rs`, function `duration_secs()`:
```rust
pub fn duration_secs(&self) -> u64 {
    match self {
        PomodoroMode::Work => 25 * 60,        // 25 minutes
        PomodoroMode::ShortBreak => 5 * 60,   // 5 minutes
        PomodoroMode::LongBreak => 20 * 60,   // 20 minutes
    }
}
```

### Changing GPIO Pins
Edit `src/bin/main.rs`, in the `main()` function:
```rust
let status_led = Output::new(peripherals.GPIO2, ...);
let button_stop = Input::new(peripherals.GPIO18, ...);
let button_next = Input::new(peripherals.GPIO19, ...);
let buzzer = Output::new(peripherals.GPIO21, ...);
```

### Changing Beep Pattern
Edit `src/bin/main.rs`, in `buzzer_notification_task`:
```rust
// Change from 3 beeps to 5 beeps
for _ in 0..5 {
    buzzer_pin.set_high();
    Timer::after_millis(200).await;
    buzzer_pin.set_low();
    Timer::after_millis(200).await;
}
```

## Next Steps (MVP Features)
- [ ] Add OLED display for visual timer
- [ ] Implement battery monitoring
- [ ] Add settings menu via additional buttons
- [ ] WiFi connectivity for notifications
- [ ] Session counter and statistics
- [ ] Save preferences to flash storage

## Additional Resources
- [esp-hal Documentation](https://docs.esp-rs.org/esp-hal/)
- [Embassy Async Runtime](https://embassy.dev/)
- [ESP32 Technical Reference](https://www.espressif.com/sites/default/files/documentation/esp32_technical_reference_manual_en.pdf)
