use rppal::gpio::Gpio;
use std::{thread::sleep, time::Duration};

const LED_PINS: [u8; 3] = [17, 27, 22];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let gpio = Gpio::new()?;

    let mut led_1 = gpio.get(LED_PINS[0])?.into_output();
    let mut led_2 = gpio.get(LED_PINS[1])?.into_output();
    let mut led_3 = gpio.get(LED_PINS[2])?.into_output();

    led_1.set_high();
    led_2.set_high();
    led_3.set_high();
    sleep(Duration::from_secs(5));

    Ok(())
}
