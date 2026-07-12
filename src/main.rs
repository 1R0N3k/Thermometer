#![no_std]
#![no_main]

use arduino_hal::prelude::*;
use panic_halt as _;

mod bmp280;
mod dht11;
use dht11::DhtError;

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    
    // Настраиваем Serial
    let mut serial = arduino_hal::default_serial!(dp, pins, 57600);
    
    // Настраиваем I2C
    let i2c = arduino_hal::I2c::new(
        dp.TWI,
        pins.a4.into_pull_up_input(),  // SDA
        pins.a5.into_pull_up_input(),  // SCL
        50000,                         // ← Просто число (50 кГц), БЕЗ .into_baudrate()
    );
    
    let mut delay = arduino_hal::Delay::new();

    // Инициализируем BMP280
    let mut bmp = bmp280::Bmp280::new(i2c, 0x76).unwrap();

    ufmt::uwriteln!(&mut serial, "Sensors initialized!\r").unwrap_infallible();
    delay.delay_ms(2000u16);

    loop {
        match bmp.get_temperature() {
            Ok(temp) => {
                let temp_int = temp as i32;
                let temp_frac = ((temp - temp_int as f32) * 100.0) as u32;
                
                ufmt::uwriteln!(
                    &mut serial,
                    "Temperature: {}.{} C\r",
                    temp_int, temp_frac
                ).unwrap_infallible();
            }
            Err(_) => {
                ufmt::uwriteln!(&mut serial, "Error reading temperature!\r").unwrap_infallible();
            }
        }
        
        match bmp.get_pressure() {
            Ok(pressure) => {
                let pressure_int = pressure as u32;
                
                ufmt::uwriteln!(
                    &mut serial,
                    "Pressure: {} Pa\r",
                    pressure_int
                ).unwrap_infallible();
            }
            Err(_) => {
                ufmt::uwriteln!(&mut serial, "Error reading pressure!\r").unwrap_infallible();
            }
        }
        
        match dht11::read(2, &mut delay) {
            Ok(reading) => {
                ufmt::uwriteln!(
                    &mut serial,
                    "DHT Temp: {} C, Hum: {}%\r",
                    reading.temperature,
                    reading.relative_humidity,
                )
                .unwrap_infallible();
            }
            Err(DhtError::Timeout) => {
                ufmt::uwriteln!(&mut serial, "DHT error: Timeout\r").unwrap_infallible();
            }
            Err(DhtError::ChecksumMismatch) => {
                ufmt::uwriteln!(&mut serial, "DHT error: Checksum\r").unwrap_infallible();
            }
        }

        ufmt::uwriteln!(&mut serial, "---\r").unwrap_infallible();
        delay.delay_ms(2000u16);
    }
}