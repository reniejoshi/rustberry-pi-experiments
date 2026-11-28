use rppal::gpio::{Gpio, OutputPin, Result};
use std::{
    error::Error,
    f64::consts::PI,
    thread::sleep,
    time::{Duration, Instant},
};

const LED_PINS: [u8; 5] = [17, 27, 22, 10, 9];
const FREQUENCY: f64 = 100.0;

fn main() -> std::result::Result<(), Box<dyn Error>> {
    let gpio = Gpio::new()?;

    let leds: Vec<OutputPin> = LED_PINS
        .iter()
        .map(|&pin| Ok(gpio.get(pin)?.into_output()))
        .collect::<Result<Vec<_>>>()?;

    run_mood_lamp(leds)?;

    Ok(())
}

fn run_mood_lamp(mut leds: Vec<OutputPin>) -> std::result::Result<(), Box<dyn Error>> {
    let leds_count = leds.len() as f64;
    let start_time = Instant::now();

    loop {
        let elapsed_time = start_time.elapsed().as_secs_f64();

        for (index, led) in leds.iter_mut().enumerate() {
            let offset = (index as f64) * (PI / leds_count);
            let brightness = ((elapsed_time + offset).sin() + 1.0) / 2.0;
            led.set_pwm_frequency(FREQUENCY, brightness)?;
        }

        sleep(Duration::from_millis(20));
    }
}
