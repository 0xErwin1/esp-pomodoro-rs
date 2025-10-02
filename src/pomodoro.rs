#![allow(dead_code)]

use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};
use embassy_time::{Duration, Timer};

/// Pomodoro timer modes
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PomodoroMode {
  Work,
  ShortBreak,
  LongBreak,
}

impl PomodoroMode {
  pub fn duration_secs(&self) -> u64 {
    match self {
      PomodoroMode::Work => 30 * 60,
      PomodoroMode::ShortBreak => 5 * 60,
      PomodoroMode::LongBreak => 10 * 60,
    }
  }

  pub fn as_str(&self) -> &'static str {
    match self {
      PomodoroMode::Work => "Work",
      PomodoroMode::ShortBreak => "Short Break",
      PomodoroMode::LongBreak => "Long Break",
    }
  }

  /// Get next mode in simple rotation (for backward compatibility)
  pub fn next(&self) -> Self {
    match self {
      PomodoroMode::Work => PomodoroMode::ShortBreak,
      PomodoroMode::ShortBreak => PomodoroMode::LongBreak,
      PomodoroMode::LongBreak => PomodoroMode::Work,
    }
  }
}

/// Configurable schedule for Pomodoro cycles
///
/// Allows defining custom sequences of work and break periods.
/// Example: Work → Short Break → Work → Long Break (repeat)
pub struct PomodoroSchedule {
  sequence: &'static [PomodoroMode],
  current_index: usize,
}

impl PomodoroSchedule {
  /// Create a new schedule with a custom sequence
  pub const fn new(sequence: &'static [PomodoroMode]) -> Self {
    Self {
      sequence,
      current_index: 0,
    }
  }

  /// Get the current mode
  pub fn current(&self) -> PomodoroMode {
    self.sequence[self.current_index]
  }

  /// Advance to the next mode in the schedule
  pub fn next(&mut self) -> PomodoroMode {
    self.current_index = (self.current_index + 1) % self.sequence.len();
    self.current()
  }

  /// Reset to the first mode in the schedule
  pub fn reset(&mut self) {
    self.current_index = 0;
  }
}

/// Default schedule: Work → Short Break → Work → Long Break (repeat)
pub const DEFAULT_SCHEDULE: &[PomodoroMode] = &[
  PomodoroMode::Work,
  PomodoroMode::ShortBreak,
  PomodoroMode::Work,
  PomodoroMode::LongBreak,
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TimerState {
  Stopped,
  Running,
  Paused,
  Finished,
}

#[derive(Debug, Clone, Copy)]
pub enum PomodoroCommand {
  Stop,
  NextMode,
  Start,
  Pause,
}

pub struct PomodoroTimer {
  pub mode: PomodoroMode,
  pub state: TimerState,
  pub remaining_secs: u64,
}

impl PomodoroTimer {
  pub fn new() -> Self {
    Self {
      mode: PomodoroMode::Work,
      state: TimerState::Stopped,
      remaining_secs: PomodoroMode::Work.duration_secs(),
    }
  }

  pub fn start(&mut self) {
    if self.state == TimerState::Stopped {
      self.remaining_secs = self.mode.duration_secs();
    }
    self.state = TimerState::Running;
  }

  pub fn stop(&mut self) {
    self.state = TimerState::Stopped;
    self.remaining_secs = self.mode.duration_secs();
  }

  pub fn pause(&mut self) {
    if self.state == TimerState::Running {
      self.state = TimerState::Paused;
    }
  }

  pub fn next_mode(&mut self) {
    self.mode = self.mode.next();
    self.remaining_secs = self.mode.duration_secs();
    self.state = TimerState::Stopped;
  }

  pub fn tick(&mut self) -> bool {
    if self.state == TimerState::Running && self.remaining_secs > 0 {
      self.remaining_secs -= 1;
      if self.remaining_secs == 0 {
        self.state = TimerState::Finished;
        return true;
      }
    }
    false
  }

  pub fn format_time(&self) -> (u32, u32) {
    let mins = (self.remaining_secs / 60) as u32;
    let secs = (self.remaining_secs % 60) as u32;
    (mins, secs)
  }
}

impl Default for PomodoroTimer {
  fn default() -> Self {
    Self::new()
  }
}

/// Global signal for timer commands
pub static TIMER_COMMAND: Signal<CriticalSectionRawMutex, PomodoroCommand> = Signal::new();

/// Global signal for timer finished notification
pub static TIMER_FINISHED: Signal<CriticalSectionRawMutex, ()> = Signal::new();

/// Async task that runs the pomodoro timer
pub async fn pomodoro_task() {
  let mut timer = PomodoroTimer::new();

  loop {
    let duration = Duration::from_secs(1);
    let timeout = embassy_time::with_timeout(duration, TIMER_COMMAND.wait());
    // Check for commands (non-blocking)
    if let Some(cmd) = timeout.await.ok() {
      match cmd {
        PomodoroCommand::Stop => {
          timer.stop();
        },
        PomodoroCommand::NextMode => {
          timer.next_mode();
        },
        PomodoroCommand::Start => {
          timer.start();
        },
        PomodoroCommand::Pause => {
          timer.pause();
        },
      }
    }

    // Tick the timer if running
    if timer.state == TimerState::Running && timer.tick() {
      // Timer finished, signal notification
      TIMER_FINISHED.signal(());
    }

    // Wait 1 second before next tick
    Timer::after_secs(1).await;
  }
}
