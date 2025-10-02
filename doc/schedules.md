# Pomodoro Schedules - Configuration Examples

## How to Use

In `src/bin/main.rs`, line 46, you can change the schedule:

```rust
let mut schedule = PomodoroSchedule::new(DEFAULT_SCHEDULE);
```

## Available Schedules

### 1. DEFAULT_SCHEDULE (Current)
**Pattern**: Work → Short Break → Work → Long Break (repeat)

```rust
pub const DEFAULT_SCHEDULE: &[PomodoroMode] = &[
    PomodoroMode::Work,
    PomodoroMode::ShortBreak,
    PomodoroMode::Work,
    PomodoroMode::LongBreak,
];
```

**Use case**: Balanced work and long breaks.

### 2. CLASSIC_POMODORO
**Pattern**: 4 work sessions with short breaks, then long break

```rust
pub const CLASSIC_POMODORO: &[PomodoroMode] = &[
    PomodoroMode::Work,
    PomodoroMode::ShortBreak,
    PomodoroMode::Work,
    PomodoroMode::ShortBreak,
    PomodoroMode::Work,
    PomodoroMode::ShortBreak,
    PomodoroMode::Work,
    PomodoroMode::LongBreak,
];
```

**Use case**: Classic Pomodoro technique (4 pomodoros + long break).

### 3. INTENSIVE_WORK
**Pattern**: More work, fewer breaks

```rust
pub const INTENSIVE_WORK: &[PomodoroMode] = &[
    PomodoroMode::Work,
    PomodoroMode::Work,
    PomodoroMode::ShortBreak,
    PomodoroMode::Work,
    PomodoroMode::Work,
    PomodoroMode::LongBreak,
];
```

**Use case**: Intensive work sessions.

### 4. FREQUENT_BREAKS
**Pattern**: More frequent breaks

```rust
pub const FREQUENT_BREAKS: &[PomodoroMode] = &[
    PomodoroMode::Work,
    PomodoroMode::ShortBreak,
    PomodoroMode::Work,
    PomodoroMode::ShortBreak,
    PomodoroMode::Work,
    PomodoroMode::LongBreak,
];
```

**Use case**: Maintain energy with frequent breaks.

### 5. SIMPLE_CYCLE
**Pattern**: Simple alternation

```rust
pub const SIMPLE_CYCLE: &[PomodoroMode] = &[
    PomodoroMode::Work,
    PomodoroMode::ShortBreak,
];
```

**Use case**: Basic cycle without long breaks.

### 6. LONG_FOCUS
**Pattern**: Long work sessions

```rust
pub const LONG_FOCUS: &[PomodoroMode] = &[
    PomodoroMode::Work,
    PomodoroMode::Work,
    PomodoroMode::Work,
    PomodoroMode::LongBreak,
];
```

**Use case**: Work requiring prolonged concentration.

## How to Add a Custom Schedule

### Step 1: Define the Schedule in `src/pomodoro.rs`

Add your schedule after `DEFAULT_SCHEDULE`:

```rust
/// My custom schedule
pub const MY_SCHEDULE: &[PomodoroMode] = &[
    PomodoroMode::Work,
    PomodoroMode::Work,
    PomodoroMode::ShortBreak,
    PomodoroMode::Work,
    PomodoroMode::LongBreak,
];
```

### Step 2: Export in `src/bin/main.rs`

Update the import:

```rust
use pomodoro_rs::pomodoro::{
    PomodoroCommand, PomodoroMode, PomodoroSchedule, TimerState, 
    TIMER_COMMAND, TIMER_FINISHED,
    MY_SCHEDULE,  // <-- Add your schedule here
};
```

### Step 3: Use Your Schedule

In the `pomodoro_timer_task()` function:

```rust
let mut schedule = PomodoroSchedule::new(MY_SCHEDULE);
```

## Usage Examples

### Example 1: Classic Schedule

```rust
// In src/pomodoro.rs
pub const CLASSIC_POMODORO: &[PomodoroMode] = &[
    PomodoroMode::Work,
    PomodoroMode::ShortBreak,
    PomodoroMode::Work,
    PomodoroMode::ShortBreak,
    PomodoroMode::Work,
    PomodoroMode::ShortBreak,
    PomodoroMode::Work,
    PomodoroMode::LongBreak,
];

// In src/bin/main.rs
let mut schedule = PomodoroSchedule::new(CLASSIC_POMODORO);
```

### Example 2: Inline Custom Schedule

If you just want to test quickly:

```rust
// In src/bin/main.rs
const MY_TEST_SCHEDULE: &[PomodoroMode] = &[
    PomodoroMode::Work,
    PomodoroMode::ShortBreak,
    PomodoroMode::Work,
    PomodoroMode::ShortBreak,
];

let mut schedule = PomodoroSchedule::new(MY_TEST_SCHEDULE);
```

## Tips

1. **Testing**: Use short durations (5-10 seconds) to test schedules quickly
2. **Productivity**: The classic schedule (4 work + 1 long break) is very effective
3. **Customization**: Experiment to find your optimal rhythm
4. **Consistency**: Keep the same schedule for at least a week before changing

## Recommended Durations

You can adjust durations in `src/pomodoro.rs`:

```rust
impl PomodoroMode {
    pub fn duration_secs(&self) -> u64 {
        match self {
            PomodoroMode::Work => 25 * 60,        // 25 minutes (classic)
            PomodoroMode::ShortBreak => 5 * 60,   // 5 minutes
            PomodoroMode::LongBreak => 15 * 60,   // 15 minutes
        }
    }
}
```

### Popular Variations

- **Classic Pomodoro**: 25/5/15 (work/short/long)
- **Extended Pomodoro**: 50/10/30
- **Short Pomodoro**: 15/3/10
- **Ultra Focus**: 90/15/30
