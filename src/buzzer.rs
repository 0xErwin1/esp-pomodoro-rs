#![allow(dead_code)]

use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};
use embassy_time::{Duration, Instant, Timer};
use esp_hal::gpio::Output;
use esp_hal::ledc::{channel, LowSpeed};
use esp_hal::ledc::channel::ChannelIFace;
use esp_println::println;
use crate::pomodoro::PomodoroMode;

#[derive(Debug, Clone, Copy)]
pub enum BuzzerEvent {
  ModeChanged(PomodoroMode),
  Paused,
  Resumed,
  Finished,
}

pub static BUZZER_EVENT: Signal<CriticalSectionRawMutex, BuzzerEvent> = Signal::new();

/// PWM-based buzzer controller (LEDC) - Currently unused, using GPIO toggle instead
pub struct Buzzer<'a> {
  channel: channel::Channel<'a, LowSpeed>,
}

impl<'a> Buzzer<'a> {
  pub fn new(channel: channel::Channel<'a, LowSpeed>) -> Self {
    Self { channel }
  }

  pub fn tone_on(&mut self) {
    let _ = self.channel.set_duty(50);
  }

  pub fn tone_off(&mut self) {
    let _ = self.channel.set_duty(0);
  }
}

/// Generate a tone with specific frequency
/// freq_us: half period in microseconds (smaller = higher pitch)
/// duration_ms: duration of the tone in milliseconds
pub async fn play_tone_freq(
  pin: &mut Output<'static>,
  duration_ms: u64,
  freq_us: u64,
) {
  let start = Instant::now();
  let duration = Duration::from_millis(duration_ms);

  while start.elapsed() < duration {
    pin.set_high();
    Timer::after_micros(freq_us).await;
    pin.set_low();
    Timer::after_micros(freq_us).await;
  }
}

/// Buzzer notification task
///
/// Responds to timer events with audio feedback:
/// - Mode changes: 1-3 beeps (Work=1, Short=2, Long=3)
/// - Paused: Descending tone (high → low)
/// - Resumed: Ascending tone (low → high)
/// - Finished: Celebration melody (short-short-long)
#[embassy_executor::task]
pub async fn buzzer_notification_task(mut buzzer_pin: Output<'static>) {
  println!("[INIT] Buzzer task started");
  loop {
    let event = BUZZER_EVENT.wait().await;

    match event {
      BuzzerEvent::ModeChanged(mode) => {
        let beeps = match mode {
          PomodoroMode::Work => 1,
          PomodoroMode::ShortBreak => 2,
          PomodoroMode::LongBreak => 3,
        };
        println!("[BUZZER] Mode changed - {} beeps", beeps);
        for _ in 0..beeps {
          play_tone_freq(&mut buzzer_pin, 150, 300).await;
          Timer::after_millis(150).await;
        }
      },
      BuzzerEvent::Paused => {
        println!("[BUZZER] Paused - descending tone");
        play_tone_freq(&mut buzzer_pin, 120, 250).await;
        Timer::after_millis(30).await;
        play_tone_freq(&mut buzzer_pin, 120, 350).await;
        Timer::after_millis(30).await;
        play_tone_freq(&mut buzzer_pin, 120, 450).await;
      },
      BuzzerEvent::Resumed => {
        println!("[BUZZER] Resumed - ascending tone");
        play_tone_freq(&mut buzzer_pin, 120, 450).await;
        Timer::after_millis(30).await;
        play_tone_freq(&mut buzzer_pin, 120, 350).await;
        Timer::after_millis(30).await;
        play_tone_freq(&mut buzzer_pin, 120, 250).await;
      },
      BuzzerEvent::Finished => {
        println!("[BUZZER] Finished - celebration!");
        play_tone_freq(&mut buzzer_pin, 100, 250).await;
        Timer::after_millis(80).await;
        play_tone_freq(&mut buzzer_pin, 100, 250).await;
        Timer::after_millis(80).await;
        play_tone_freq(&mut buzzer_pin, 300, 200).await;
      },
    }
  }
}
