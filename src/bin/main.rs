#![no_std]
#![no_main]
#![feature(type_alias_impl_trait)]

extern crate alloc;

use embassy_executor::Spawner;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};
use embassy_time::{Duration, Timer};
use esp_hal::{
  gpio::{DriveStrength, Input, InputConfig, Io, Level, Output, OutputConfig, Pull},
  timer::timg::TimerGroup,
};
use esp_hal_embassy::Executor;
use esp_println::println;
use pomodoro_rs::{
  button::{button_next_task, button_stop_task},
  buzzer::{buzzer_notification_task, BUZZER_EVENT, BuzzerEvent},
  led::{status_led_task, LED_EVENT, LedEvent},
  pomodoro::{
    PomodoroCommand, PomodoroMode, PomodoroSchedule, TimerState, TIMER_COMMAND, TIMER_FINISHED, DEFAULT_SCHEDULE,
  },
};
use static_cell::StaticCell;

static EXECUTOR_CORE0: StaticCell<Executor> = StaticCell::new();

static TIMER_INFO: Signal<CriticalSectionRawMutex, (PomodoroMode, TimerState, u64)> = Signal::new();

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
  println!("PANIC: {:?}", info);
  loop {}
}

esp_bootloader_esp_idf::esp_app_desc!();

/// Main pomodoro timer task
///
/// Manages timer state, processes commands from buttons, and coordinates
/// LED/buzzer notifications. Automatically advances through the schedule
/// when a timer completes.
#[embassy_executor::task]
async fn pomodoro_timer_task() {
  let mut schedule = PomodoroSchedule::new(DEFAULT_SCHEDULE);
  let mut mode = schedule.current();
  let mut state = TimerState::Running;
  let mut remaining_secs = mode.duration_secs();

  println!("Pomodoro Timer Started!");
  println!("Schedule: Work -> Short Break -> Work -> Long Break (repeat)");
  println!("Mode: {} ({} minutes)", mode.as_str(), mode.duration_secs() / 60);
  println!("Commands: Button 1 = Next Mode, Button 2 = Play/Pause");

  loop {
    if let Ok(cmd) = embassy_time::with_timeout(Duration::from_millis(100), TIMER_COMMAND.wait()).await {
      match cmd {
        PomodoroCommand::Stop => match state {
          TimerState::Running => {
            state = TimerState::Paused;
            println!("Timer PAUSED (press again to resume)");
            LED_EVENT.signal(LedEvent::Paused);
            BUZZER_EVENT.signal(BuzzerEvent::Paused);
          },
          TimerState::Paused | TimerState::Stopped => {
            state = TimerState::Running;
            println!("Timer RESUMED/STARTED");
            LED_EVENT.signal(LedEvent::Resumed);
            BUZZER_EVENT.signal(BuzzerEvent::Resumed);
          },
          TimerState::Finished => {
            remaining_secs = mode.duration_secs();
            state = TimerState::Running;
            println!("Timer RESTARTED");
          },
        },
        PomodoroCommand::NextMode => {
          mode = schedule.next();
          remaining_secs = mode.duration_secs();
          state = TimerState::Running;
          println!(
            "Switched to: {} ({} minutes) - STARTED",
            mode.as_str(),
            mode.duration_secs() / 60
          );
          LED_EVENT.signal(LedEvent::ModeChanged(mode));
          BUZZER_EVENT.signal(BuzzerEvent::ModeChanged(mode));
        },
        PomodoroCommand::Start => {
          if state == TimerState::Stopped {
            remaining_secs = mode.duration_secs();
          }
          state = TimerState::Running;
        },
        PomodoroCommand::Pause => {
          if state == TimerState::Running {
            state = TimerState::Paused;
            println!("Timer PAUSED");
          }
        },
      }
      TIMER_INFO.signal((mode, state, remaining_secs));
    }

    if state == TimerState::Running && remaining_secs > 0 {
      remaining_secs -= 1;
      let mins = remaining_secs / 60;
      let secs = remaining_secs % 60;
      println!("[TICK] {} - {:02}:{:02} remaining", mode.as_str(), mins, secs);

      if remaining_secs == 0 {
        state = TimerState::Finished;
        println!("[FINISHED] {} FINISHED!", mode.as_str());
        TIMER_FINISHED.signal(());
        TIMER_INFO.signal((mode, state, remaining_secs));

        LED_EVENT.signal(LedEvent::Finished);
        BUZZER_EVENT.signal(BuzzerEvent::Finished);

        Timer::after_secs(2).await;
        mode = schedule.next();
        remaining_secs = mode.duration_secs();
        state = TimerState::Running;
        println!("Auto-switching to: {} ({} minutes)", mode.as_str(), mode.duration_secs() / 60);
        println!("Timer STARTED");
        LED_EVENT.signal(LedEvent::ModeChanged(mode));
        BUZZER_EVENT.signal(BuzzerEvent::ModeChanged(mode));
      }
    }

    Timer::after_secs(1).await;
  }
}

/// Application entry point
///
/// Initializes hardware peripherals and spawns all async tasks:
/// - Pomodoro timer logic
/// - Button handlers (play/pause and next mode)
/// - LED status indicator
/// - Buzzer notifications
#[esp_hal::main]
fn main() -> ! {
  let peripherals = esp_hal::init(esp_hal::Config::default());

  esp_alloc::heap_allocator!(size: 64 * 1024);

  let _io = Io::new(peripherals.IO_MUX);

  let timg0 = TimerGroup::new(peripherals.TIMG0);
  esp_hal_embassy::init(timg0.timer0);

  let status_led = Output::new(peripherals.GPIO23, Level::Low, OutputConfig::default());

  let button_stop = Input::new(peripherals.GPIO18, InputConfig::default().with_pull(Pull::Up));
  let button_next = Input::new(peripherals.GPIO19, InputConfig::default().with_pull(Pull::Up));

  let buzzer = Output::new(
    peripherals.GPIO21,
    Level::Low,
    OutputConfig::default().with_drive_strength(DriveStrength::_40mA),
  );

  let executor = EXECUTOR_CORE0.init(Executor::new());

  executor.run(|spawner: Spawner| {
    spawner.spawn(pomodoro_timer_task()).ok();
    spawner.spawn(button_stop_task(button_stop)).ok();
    spawner.spawn(button_next_task(button_next)).ok();

    spawner.spawn(status_led_task(status_led)).ok();
    spawner.spawn(buzzer_notification_task(buzzer)).ok();
  });
}
