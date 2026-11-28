use rppal::gpio::{Gpio, OutputPin, Result};
use std::{error::Error, thread::sleep, time::Duration};

const LED_PINS: [u8; 3] = [17, 27, 22];
const FREQUENCY: f64 = 100.0;
const DUTY_CYCLE: f64 = 0.5;

fn main() -> std::result::Result<(), Box<dyn Error>> {
    let gpio = Gpio::new()?;

    let mut leds: Vec<OutputPin> = LED_PINS
        .iter()
        .map(|&pin| Ok(gpio.get(pin)?.into_output()))
        .collect::<Result<Vec<_>>>()?;

    for led in &mut leds {
        led.set_pwm_frequency(FREQUENCY, DUTY_CYCLE)?;
    }

    sleep(Duration::from_secs(5));

    Ok(())
}
