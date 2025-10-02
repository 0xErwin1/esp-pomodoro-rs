#![allow(dead_code)]

use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};
use embassy_time::Timer;
use esp_hal::gpio::Output;
use esp_println::println;
use crate::pomodoro::PomodoroMode;

#[derive(Debug, Clone, Copy)]
pub enum LedEvent {
  ModeChanged(PomodoroMode),
  Paused,
  Resumed,
  Finished,
}

pub static LED_EVENT: Signal<CriticalSectionRawMutex, LedEvent> = Signal::new();

/// Status LED task
///
/// Responds to timer events with visual feedback:
/// - Mode changes: 1-3 blinks (Work=1, Short=2, Long=3)
/// - Paused: 2 slow blinks
/// - Resumed: 1 quick blink
/// - Finished: 5 fast blinks
#[embassy_executor::task]
pub async fn status_led_task(mut led: Output<'static>) {
  println!("[INIT] Status LED task started");
  loop {
    let event = LED_EVENT.wait().await;

    match event {
      LedEvent::ModeChanged(mode) => {
        let blinks = match mode {
          PomodoroMode::Work => 1,
          PomodoroMode::ShortBreak => 2,
          PomodoroMode::LongBreak => 3,
        };

        println!("[LED] Mode changed - {} blinks", blinks);
        for _ in 0..blinks {
          led.set_high();
          Timer::after_millis(200).await;
          led.set_low();
        }
      },
      LedEvent::Paused => {
        println!("[LED] Paused - 2 slow blinks");
        for _ in 0..2 {
          led.set_high();
          Timer::after_millis(300).await;
          led.set_low();
          Timer::after_millis(300).await;
        }
      },
      LedEvent::Resumed => {
        println!("[LED] Resumed - 1 quick blink");
        led.set_high();
        Timer::after_millis(100).await;
        led.set_low();
      },
      LedEvent::Finished => {
        println!("[LED] Finished - 5 fast blinks");
        for _ in 0..5 {
          led.set_high();
          Timer::after_millis(100).await;
          led.set_low();
          Timer::after_millis(100).await;
        }
      },
    }
  }
}
