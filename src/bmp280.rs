use embedded_hal::blocking::i2c::{Write, WriteRead};

pub struct Bmp280<I2C> {
    i2c: I2C,
    addr: u8,
    dig_t1: u16,
    dig_t2: i16,
    dig_t3: i16,
    dig_p1: u16,
    dig_p2: i16,
    dig_p3: i16,
    dig_p4: i16,
    dig_p5: i16,
    dig_p6: i16,
    dig_p7: i16,
    dig_p8: i16,
    dig_p9: i16,
    t_fine: f32,
}

impl<I2C, E> Bmp280<I2C>
where
    I2C: WriteRead<Error = E> + Write<Error = E>,
{
    pub fn new(i2c: I2C, addr: u8) -> Result<Self, E> {
        let mut dev = Self {
            i2c,
            addr,
            dig_t1: 0,
            dig_t2: 0,
            dig_t3: 0,
            dig_p1: 0,
            dig_p2: 0,
            dig_p3: 0,
            dig_p4: 0,
            dig_p5: 0,
            dig_p6: 0,
            dig_p7: 0,
            dig_p8: 0,
            dig_p9: 0,
            t_fine: 0.0,
        };
        dev.init()?;
        Ok(dev)
    }

    fn init(&mut self) -> Result<(), E> {
        let mut buf = [0u8; 24];
        self.i2c.write_read(self.addr, &[0x88], &mut buf)?;

        self.dig_t1 = u16::from_le_bytes([buf[0], buf[1]]);
        self.dig_t2 = i16::from_le_bytes([buf[2], buf[3]]);
        self.dig_t3 = i16::from_le_bytes([buf[4], buf[5]]);
        self.dig_p1 = u16::from_le_bytes([buf[6], buf[7]]);
        self.dig_p2 = i16::from_le_bytes([buf[8], buf[9]]);
        self.dig_p3 = i16::from_le_bytes([buf[10], buf[11]]);
        self.dig_p4 = i16::from_le_bytes([buf[12], buf[13]]);
        self.dig_p5 = i16::from_le_bytes([buf[14], buf[15]]);
        self.dig_p6 = i16::from_le_bytes([buf[16], buf[17]]);
        self.dig_p7 = i16::from_le_bytes([buf[18], buf[19]]);
        self.dig_p8 = i16::from_le_bytes([buf[20], buf[21]]);
        self.dig_p9 = i16::from_le_bytes([buf[22], buf[23]]);

        self.i2c.write(self.addr, &[0xF4, 0b101_101_11])?;
        self.i2c.write(self.addr, &[0xF5, 0b101_000_00])?;

        let _ = self.get_temperature()?;
        Ok(())
    }

    pub fn get_temperature(&mut self) -> Result<f32, E> {
        let mut buf = [0u8; 3];
        self.i2c.write_read(self.addr, &[0xFA], &mut buf)?;

        let adc =
            ((buf[0] as i32) << 12) | ((buf[1] as i32) << 4) | ((buf[2] as i32) >> 4);

        let var1 = ((adc as f32) / 16384.0 - (self.dig_t1 as f32) / 1024.0)
            * (self.dig_t2 as f32);
        let var2 = ((adc as f32) / 131072.0 - (self.dig_t1 as f32) / 8192.0)
            * ((adc as f32) / 131072.0 - (self.dig_t1 as f32) / 8192.0)
            * (self.dig_t3 as f32);

        self.t_fine = var1 + var2;
        Ok(self.t_fine / 5120.0)
    }

    pub fn get_pressure(&mut self) -> Result<f32, E> {
        let mut buf = [0u8; 3];
        self.i2c.write_read(self.addr, &[0xF7], &mut buf)?;

        let adc =
            ((buf[0] as i32) << 12) | ((buf[1] as i32) << 4) | ((buf[2] as i32) >> 4);

        let var1 = (self.t_fine / 2.0) - 64000.0;
        let var2 = var1 * var1 * (self.dig_p6 as f32) / 32768.0
            + var1 * (self.dig_p5 as f32) * 2.0;
        let var2 = (var2 / 4.0) + ((self.dig_p4 as f32) * 65536.0);
        let var1 = ((self.dig_p3 as f32) * var1 * var1 / 524288.0
            + (self.dig_p2 as f32) * var1)
            / 524288.0;
        let var1 = (1.0 + var1 / 32768.0) * (self.dig_p1 as f32);

        if var1 == 0.0 {
            return Ok(0.0);
        }

        let mut p = 1048576.0 - (adc as f32);
        p = (p - (var2 / 4096.0)) * 6250.0 / var1;

        let var1 = (self.dig_p9 as f32) * p * p / 2147483648.0;
        let var2 = p * (self.dig_p8 as f32) / 32768.0;
        p = p + (var1 + var2 + (self.dig_p7 as f32)) / 16.0;

        Ok(p)
    }
}
