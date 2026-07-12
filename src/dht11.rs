use arduino_hal::prelude::*;

pub enum DhtError {
    Timeout,
    ChecksumMismatch,
}

pub type Result<T> = core::result::Result<T, DhtError>;

pub struct Reading {
    pub temperature: u8,
    pub relative_humidity: u8,
}

pub fn read(
    pin: u8,
    delay: &mut arduino_hal::Delay,
) -> Result<Reading> {
    set_output_low(pin);
    delay.delay_ms(18u16);
    set_input_pullup(pin);
    delay.delay_us(30u16);
    wait_for_response(pin, delay)?;

    let mut data = [0u8; 5];
    for byte in &mut data {
        *byte = read_byte(pin, delay)?;
    }

    let sum = data[0].wrapping_add(data[1])
        .wrapping_add(data[2]).wrapping_add(data[3]);
    if sum != data[4] {
        return Err(DhtError::ChecksumMismatch);
    }

    Ok(Reading {
        temperature: data[2],
        relative_humidity: data[0],
    })
}

const PIND_ADDR: *mut u8 = 0x29 as *mut u8;
const DDRD_ADDR: *mut u8 = 0x2A as *mut u8;
const PORTD_ADDR: *mut u8 = 0x2B as *mut u8;

fn set_output_low(pin: u8) {
    unsafe {
        core::ptr::write_volatile(DDRD_ADDR, core::ptr::read_volatile(DDRD_ADDR) | (1 << pin));
        core::ptr::write_volatile(PORTD_ADDR, core::ptr::read_volatile(PORTD_ADDR) & !(1 << pin));
    }
}

fn set_input_pullup(pin: u8) {
    unsafe {
        core::ptr::write_volatile(DDRD_ADDR, core::ptr::read_volatile(DDRD_ADDR) & !(1 << pin));
        core::ptr::write_volatile(PORTD_ADDR, core::ptr::read_volatile(PORTD_ADDR) | (1 << pin));
    }
}

fn read_pin(pin: u8) -> bool {
    unsafe { (core::ptr::read_volatile(PIND_ADDR) & (1 << pin)) != 0 }
}

fn wait_for_high(pin: u8, delay: &mut arduino_hal::Delay) -> Result<()> {
    for _ in 0..100 {
        if read_pin(pin) {
            return Ok(());
        }
        delay.delay_us(1u16);
    }
    Err(DhtError::Timeout)
}

fn wait_for_low(pin: u8, delay: &mut arduino_hal::Delay) -> Result<()> {
    for _ in 0..100 {
        if !read_pin(pin) {
            return Ok(());
        }
        delay.delay_us(1u16);
    }
    Err(DhtError::Timeout)
}

fn wait_for_response(pin: u8, delay: &mut arduino_hal::Delay) -> Result<()> {
    wait_for_high(pin, delay)?;
    wait_for_low(pin, delay)?;
    wait_for_high(pin, delay)?;
    Ok(())
}

fn read_byte(pin: u8, delay: &mut arduino_hal::Delay) -> Result<u8> {
    let mut value: u8 = 0;
    for _ in 0..8 {
        value <<= 1;
        wait_for_high(pin, delay)?;
        delay.delay_us(35u16);
        if read_pin(pin) {
            value |= 1;
        }
        wait_for_low(pin, delay)?;
    }
    Ok(value)
}