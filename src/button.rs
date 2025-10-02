#![allow(dead_code)]

use embassy_time::Timer;
use esp_hal::gpio::Input;
use esp_println::println;
use crate::pomodoro::{PomodoroCommand, TIMER_COMMAND};

const DEBOUNCE_MS: u64 = 50;

/// Button handler with debouncing support
pub struct Button<'a> {
  pin: Input<'a>,
}

impl<'a> Button<'a> {
  pub fn new(pin: Input<'a>) -> Self {
    Self { pin }
  }

  /// Wait for a complete button press and release cycle with debouncing
  pub async fn wait_for_press(&mut self) {
    self.pin.wait_for_low().await;
    Timer::after_millis(DEBOUNCE_MS).await;
    self.pin.wait_for_high().await;
    Timer::after_millis(DEBOUNCE_MS).await;
  }
}

/// Play/Pause button task
///
/// Toggles timer state: Running ↔ Paused
#[embassy_executor::task]
pub async fn button_stop_task(mut pin: Input<'static>) {
  println!("[INIT] Button STOP task started");
  loop {
    pin.wait_for_low().await;
    Timer::after_millis(DEBOUNCE_MS).await;

    if pin.is_low() {
      println!("PLAY/PAUSE button pressed");
      TIMER_COMMAND.signal(PomodoroCommand::Stop);

      pin.wait_for_high().await;
      Timer::after_millis(DEBOUNCE_MS).await;
    }
  }
}

/// Next mode button task
///
/// Advances to the next mode in the schedule and starts it
#[embassy_executor::task]
pub async fn button_next_task(mut pin: Input<'static>) {
  println!("[INIT] Button NEXT task started");
  loop {
    pin.wait_for_low().await;
    Timer::after_millis(DEBOUNCE_MS).await;

    if pin.is_low() {
      println!("NEXT MODE button pressed");
      TIMER_COMMAND.signal(PomodoroCommand::NextMode);

      pin.wait_for_high().await;
      Timer::after_millis(DEBOUNCE_MS).await;
    }
  }
}
