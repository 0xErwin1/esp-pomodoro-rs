# Project Architecture

## Overview
ESP32 Pomodoro Timer with configurable schedules, event-driven feedback, and modular design.
Built with Rust `no_std` and Embassy async runtime.

## Project Structure

```
pomodoro-rs/
├── src/
│   ├── bin/
│   │   └── main.rs          # Hardware init & timer task
│   ├── pomodoro.rs          # Timer logic & schedules
│   ├── button.rs            # Button tasks
│   ├── led.rs               # LED patterns
│   ├── buzzer.rs            # Audio feedback
│   └── lib.rs               # Module exports
├── doc/
│   ├── ARCHITECTURE.md      # This file
│   ├── schedules.md         # Schedule configuration guide
│   ├── wokwi-guide.md       # Simulator setup
│   └── quick-start.md       # Quick start guide
├── Cargo.toml               # Dependencies
├── wokwi.toml               # Simulator config
├── diagram.json             # Hardware wiring
└── README.md                # Project overview
```

## Module Design

### `src/pomodoro.rs` - Timer Core
**Purpose**: Timer state machine and schedule management

**Key Components**:
- `PomodoroMode`: Work, ShortBreak, LongBreak
- `TimerState`: Stopped, Running, Paused, Finished
- `PomodoroCommand`: Stop, NextMode, Start, Pause
- `PomodoroSchedule`: Configurable mode sequences
- `DEFAULT_SCHEDULE`: Work → Short → Work → Long (repeat)
- `TIMER_COMMAND`: Command signal
- `TIMER_FINISHED`: Completion signal

**State Transitions**:
```
Stopped ──[Start]──> Running ──[Pause]──> Paused
   ▲                    │                    │
   │                    │                    │
   └────[NextMode]──────┴────[Resume]───────┘
                        │
                        └──[Tick=0]──> Finished ──[Auto]──> Next Mode
```

### `src/button.rs` - Button Handlers
**Purpose**: Debounced button input with async tasks

**Key Components**:
- `button_stop_task()`: Play/Pause toggle (GPIO18)
- `button_next_task()`: Next mode + auto-start (GPIO19)
- `DEBOUNCE_MS`: 50ms debounce delay

**Behavior**:
- Stop button: Running → Paused → Running (toggle)
- Next button: Always advances and starts new mode

### `src/led.rs` - Visual Feedback
**Purpose**: Event-driven LED patterns

**Key Components**:
- `LedEvent`: ModeChanged, Paused, Resumed, Finished
- `LED_EVENT`: Signal for triggering patterns
- `status_led_task()`: Async task responding to events

**Patterns**:
- Mode change: 1-3 blinks (Work=1, Short=2, Long=3)
- Paused: 2 slow blinks (300ms)
- Resumed: 1 quick blink (100ms)
- Finished: 5 fast blinks (100ms)

### `src/buzzer.rs` - Audio Feedback
**Purpose**: Event-driven audio notifications

**Key Components**:
- `BuzzerEvent`: ModeChanged, Paused, Resumed, Finished
- `BUZZER_EVENT`: Signal for triggering tones
- `buzzer_notification_task()`: Async task responding to events
- `play_tone_freq()`: GPIO toggle tone generation

**Tones**:
- Mode change: 1-3 beeps at 300µs (neutral tone)
- Paused: Descending (250→350→450µs)
- Resumed: Ascending (450→350→250µs)
- Finished: Celebration (short-short-long pattern)

### `src/bin/main.rs` - Application Entry
**Purpose**: Hardware initialization and timer logic

**Responsibilities**:
- Initialize ESP32 peripherals
- Configure GPIO pins (buttons, LED, buzzer)
- Initialize Embassy executor
- Implement `pomodoro_timer_task()` - main timer logic
- Spawn all async tasks

**Task Spawning**:
```rust
executor.run(|spawner| {
    spawner.spawn(pomodoro_timer_task()).ok();
    spawner.spawn(button_stop_task(button_stop)).ok();
    spawner.spawn(button_next_task(button_next)).ok();
    spawner.spawn(status_led_task(status_led)).ok();
    spawner.spawn(buzzer_notification_task(buzzer)).ok();
});
```

## Event-Driven Communication

```
┌────────────────────────────────────────────────────────────────┐
│                     Embassy Runtime (Single Core)              │
├────────────────────────────────────────────────────────────────┤
│                                                                │
│  Button Tasks          Signals          Timer Task             │
│  ┌──────────────┐                    ┌──────────────────┐      │
│  │ button_stop  │──TIMER_COMMAND────>│ pomodoro_timer   │      │
│  │ button_next  │                    │  - State machine │      │
│  └──────────────┘                    │  - Schedule mgmt │      │
│                                       └────────┬─────────┘     │
│                                                │               │
│                                                │ Events        │
│                                                ├─LED_EVENT───┐ │
│                                                ├─BUZZER_EVENT┐ │
│                                                │             │ │
│  Feedback Tasks                                ▼             ▼ │
│  ┌──────────────┐                    ┌──────────────────┐      │
│  │ status_led   │◄───LED_EVENT───────│                  │      │
│  │  - Patterns  │                    │  Event Signals   │      │
│  └──────────────┘                    │                  │      │
│  ┌──────────────┐                    └──────────────────┘      │
│  │ buzzer       │◄───BUZZER_EVENT────┘                         │
│  │  - Tones     │                                              │
│  └──────────────┘                                              │
│                                                                │
└────────────────────────────────────────────────────────────────┘
```

## Signals

### `TIMER_COMMAND`
- **Type**: `Signal<PomodoroCommand>`
- **Purpose**: Control timer (Stop, NextMode, Start, Pause)
- **Producers**: Button tasks
- **Consumers**: Timer task

### `TIMER_FINISHED`
- **Type**: `Signal<()>`
- **Purpose**: Timer completion notification
- **Producers**: Timer task
- **Consumers**: Internal use

### `LED_EVENT`
- **Type**: `Signal<LedEvent>`
- **Purpose**: Trigger LED patterns
- **Producers**: Timer task
- **Consumers**: LED task

### `BUZZER_EVENT`
- **Type**: `Signal<BuzzerEvent>`
- **Purpose**: Trigger audio feedback
- **Producers**: Timer task
- **Consumers**: Buzzer task

## Hardware Abstraction

### GPIO Configuration
```rust
// Output pins (LEDs, buzzer)
Output::new(pin, Level::Low, OutputConfig::default())

// Input pins (buttons with pull-up)
Input::new(pin, InputConfig::default().with_pull(Pull::Up))
```

### Timer Configuration
```rust
TimerGroup::new(peripherals.TIMG0)
esp_hal_embassy::init(timg0.timer0)  // Initialize Embassy time driver
```

## Memory Model

### Stack Allocation
```rust
esp_alloc::heap_allocator!(size: 64 * 1024);  // 64KB heap
```

### Static Allocations
- Embassy executor: `StaticCell<Executor>`
- Signals: Statically allocated, zero-cost

### Task Memory
Embassy tasks use stack memory, managed by the executor.

## Build Configuration

### Optimization (release profile)
- **LTO**: Fat (full link-time optimization)
- **Opt-level**: 's' (optimize for size)
- **Codegen-units**: 1 (better optimization)
- **Debug**: Level 2 (symbols included)

### Features
- `no_std`: No standard library
- `type_alias_impl_trait`: Enable async task syntax
- `embassy-executor`: Task arena size 98304 bytes

## Timing Characteristics

### Timer Resolution
- **Tick interval**: 1 second
- **Minimum duration**: 1 second
- **Maximum duration**: Unlimited (u64 seconds)

### Button Debounce
- **Debounce time**: 50ms
- **Detection**: Wait for LOW → HIGH transition

### Status LED
- **Heartbeat**: 100ms ON, 2s OFF

### Buzzer Pattern
- **Beep duration**: 200ms ON
- **Gap duration**: 200ms OFF
- **Pattern**: 3 repetitions

## Dependencies

### Core
- `esp-hal` (1.0.0-rc.0): Hardware abstraction
- `esp-hal-embassy` (0.8.0): Embassy integration
- `esp-alloc` (0.8.0): Heap allocator

### Embassy
- `embassy-executor` (0.7.0): Async runtime
- `embassy-time` (0.4.0): Time abstractions
- `embassy-sync` (0.6.1): Synchronization primitives

### Utilities
- `esp-println` (0.15.0): Serial output
- `static_cell` (2.1.0): Static allocation
- `critical-section` (1.2.0): Critical sections

## Future Enhancements

### Planned Features (MVP)
1. **OLED Display**: Show timer, mode, battery status
2. **Battery Monitoring**: ADC reading of battery voltage
3. **Settings Menu**: Configurable timer durations
4. **WiFi**: Remote notifications/control
5. **Persistence**: Save settings to flash

### Potential Optimizations
1. **Power Management**: Deep sleep between sessions
2. **Dual-Core**: Utilize second core for display/WiFi
3. **DMA**: For efficient display updates
4. **RTC**: Keep time during deep sleep

## Testing

### Unit Tests
Currently disabled (`test = false` in Cargo.toml) due to `no_std` environment.

### Integration Testing
- Manual testing on hardware
- Wokwi simulator testing (via `diagram.json`)

### Future Test Strategy
- `embedded-test` for on-device testing
- Mock peripherals for logic testing
- Automated CI with Wokwi

## Performance Characteristics

### CPU Usage
- **Idle**: ~5% (Embassy scheduler)
- **Timer running**: ~5% (1Hz tick)
- **Button press**: ~10% spike (debounce handling)

### Memory Usage
- **Flash**: ~200KB (release build)
- **RAM**: ~20KB (heap + stack + static)
- **Heap**: 64KB allocated, ~2KB used

### Power Consumption (estimated)
- **Active**: ~80mA @ 3.3V
- **With WiFi**: ~150mA @ 3.3V
- **Future sleep mode**: <1mA @ 3.3V

## License

GPL-3.0
