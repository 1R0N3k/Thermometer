#![no_std]
#![no_main]

use arduino_hal::prelude::*;
use embedded_hal::digital::v2::OutputPin;
use panic_halt as _;

mod bmp280;
mod dht11;
use dht11::DhtError;
mod display;

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    
    let mut serial = arduino_hal::default_serial!(dp, pins, 57600);
    
    let i2c = arduino_hal::I2c::new(
        dp.TWI,
        pins.a4.into_pull_up_input(),  
        pins.a5.into_pull_up_input(),  
        50000,                         
    );
    
    let mut delay = arduino_hal::Delay::new();

    let mut bmp = bmp280::Bmp280::new(i2c, 0x76).unwrap();

    let (spi, mut cs) = arduino_hal::Spi::new(
        dp.SPI,
        pins.d13.into_output(),
        pins.d11.into_output(),
        pins.d12.into_pull_up_input(),
        pins.d10.into_output(),
        arduino_hal::spi::Settings {
            data_order: arduino_hal::spi::DataOrder::MostSignificantFirst,
            clock: arduino_hal::spi::SerialClockRate::OscfOver8,
            mode: embedded_hal_1::spi::MODE_0,
        },
    );
    cs.set_low().unwrap_infallible();   // CS всегда низкий — единственное устройство

    let mut display = st7735_lcd::ST7735::new(
        spi,
        pins.d9.into_output(),   // DC
        pins.d8.into_output(),   // RST
        true,                    // RGB
        false,                   // не инвертирован
        display::WIDTH,
        display::HEIGHT,
    );
    display.init(&mut delay).unwrap();
    display::draw_frame(&mut display);

    let mut frame_prev: display::Frame = (None, None, None);

    ufmt::uwriteln!(&mut serial, "Sensors and display initialized!\r").unwrap_infallible();
    delay.delay_ms(2000u16);

    loop {
        let temp_opt = match bmp.get_temperature() {
            Ok(temp) => {
                let temp_int = temp as i32;
                let temp_frac = ((temp - temp_int as f32) * 100.0) as u32;
                
                ufmt::uwriteln!(
                    &mut serial,
                    "Temperature: {}.{} C\r",
                    temp_int, temp_frac
                ).unwrap_infallible();
                Some(temp)
            }
            Err(_) => {
                ufmt::uwriteln!(&mut serial, "Error reading temperature!\r").unwrap_infallible();
                None
            }
        };
        
        let pressure_opt = match bmp.get_pressure() {
            Ok(pressure) => {
                let pressure_int = pressure as u32;
                
                ufmt::uwriteln!(
                    &mut serial,
                    "Pressure: {} Pa\r",
                    pressure_int
                ).unwrap_infallible();
                Some(pressure)
            }
            Err(_) => {
                ufmt::uwriteln!(&mut serial, "Error reading pressure!\r").unwrap_infallible();
                None
            }
        };
        
        let dht_opt = match dht11::read(2, &mut delay) {
            Ok(reading) => {
                ufmt::uwriteln!(
                    &mut serial,
                    "DHT Temp: {} C, Hum: {}%\r",
                    reading.temperature,
                    reading.relative_humidity,
                )
                .unwrap_infallible();
                Some((reading.temperature, reading.relative_humidity))
            }
            Err(DhtError::Timeout) => {
                ufmt::uwriteln!(&mut serial, "DHT error: Timeout\r").unwrap_infallible();
                None
            }
            Err(DhtError::ChecksumMismatch) => {
                ufmt::uwriteln!(&mut serial, "DHT error: Checksum\r").unwrap_infallible();
                None
            }
        };

        let frame: display::Frame = (
            temp_opt.map(|t| (t * 10.0 + 0.5) as i32),
            pressure_opt.map(|pa| (pa / 10.0 + 0.5) as u32),
            dht_opt,
        );
        display::update(&mut display, &frame, &mut frame_prev);
        
        ufmt::uwriteln!(&mut serial, "---\r").unwrap_infallible();
        delay.delay_ms(2000u16);
    }
}