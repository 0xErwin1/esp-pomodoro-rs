# 🍅 ESP32 Pomodoro Timer - Rust Edition

A Pomodoro timer implementation for ESP32 using Rust, Embassy async runtime, and no_std.

## Features

- **Configurable Schedules**: Customizable work/break sequences (default: Work → Short → Work → Long)
- **3 Timer Modes**: Work (30min), Short Break (5min), Long Break (10min)
- **Smart Controls**: 
  - Play/Pause toggle (GPIO18)
  - Next mode with auto-start (GPIO19)
- **Visual Feedback**: Event-driven LED patterns (GPIO23)
- **Audio Feedback**: Unique tones for each event (GPIO21)
- **Modular Architecture**: Clean separation of concerns
- **Serial Output**: Real-time status via UART

## Hardware Setup

### Required Components
- ESP32 DevKit (or ESP32-S)
- 2x Push buttons
- 1x Buzzer/Speaker (passive)
- 1x LED (status indicator)
- Resistors and jumper wires

### Pin Configuration
```
GPIO23 - Status LED (event-driven patterns)
GPIO18 - Button: Play/Pause toggle (Pull-up, active LOW)
GPIO19 - Button: Next Mode (Pull-up, active LOW)
GPIO21 - Buzzer output (40mA drive strength)
```

## Build & Flash

```bash
# Build the project
cargo build --release

# Flash to ESP32
cargo espflash flash --release --monitor

# Or use Wokwi simulator
# Open in VS Code with Wokwi extension
```

## Usage

1. **Timer starts automatically** on boot in Work mode
2. **Play/Pause**: Press button on GPIO18 to toggle timer
3. **Next Mode**: Press button on GPIO19 to advance through schedule
4. **Visual Feedback**: LED blinks indicate events (1-3 blinks for modes, patterns for actions)
5. **Audio Feedback**: Unique tones for each event (mode changes, pause/resume, completion)
6. **Monitor**: Serial output at 115200 baud shows real-time status

### LED Patterns
- **Mode Change**: 1 blink (Work), 2 blinks (Short Break), 3 blinks (Long Break)
- **Paused**: 2 slow blinks
- **Resumed**: 1 quick blink
- **Finished**: 5 fast blinks

### Buzzer Tones
- **Mode Change**: 1-3 beeps (matches LED pattern)
- **Paused**: Descending tone (high → low)
- **Resumed**: Ascending tone (low → high)
- **Finished**: Celebration melody (short-short-long)

## Architecture

### Module Structure
```
src/
├── bin/main.rs       # Hardware init & timer logic
├── pomodoro.rs       # Timer state & schedules
├── button.rs         # Button handling
├── led.rs            # LED patterns
└── buzzer.rs         # Audio feedback
```

### Async Tasks
All tasks run on single core with Embassy executor:
- `pomodoro_timer_task`: Main timer logic and state machine
- `button_stop_task`: Play/Pause toggle handler
- `button_next_task`: Next mode handler
- `status_led_task`: Event-driven LED patterns
- `buzzer_notification_task`: Event-driven audio feedback

### Communication
Embassy `Signal` for inter-task communication:
- `TIMER_COMMAND`: Commands to timer (Stop, NextMode, Start, Pause)
- `TIMER_FINISHED`: Timer completion notification
- `LED_EVENT`: LED pattern triggers
- `BUZZER_EVENT`: Audio feedback triggers

## Dependencies

- `esp-hal` - ESP32 Hardware Abstraction Layer
- `embassy-executor` - Async runtime
- `embassy-time` - Time management
- `embassy-sync` - Inter-task synchronization
- `esp-println` - Serial output (no_std)

## Customization

See `doc/schedules.md` for creating custom work/break sequences.

## Documentation

- `doc/schedules.md` - Custom schedule configuration
- `doc/wokwi-guide.md` - Simulator setup guide
- `doc/quick-start.md` - Quick start guide

## Future Improvements

- [ ] OLED display support
- [ ] WiFi connectivity & web interface
- [ ] Persistent settings (NVS)
- [ ] Session statistics
- [ ] Multiple schedule presets

## License

GPL-3.0