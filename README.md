# Thermometer

Самодельный термометр на Arduino Uno с датчиками температуры, давления и влажности. Написан на Rust.  
В будущем — корпус (3D-печать) и дальнейшие модернизации.

## Стек

- **Плата:** Arduino Uno (ATmega328P)
- **Язык:** Rust nightly + `avr-unknown-gnu-atmega328`
- **Фреймворк:** `arduino-hal` (Rahix/avr-hal)
- **Прошивка:** `ravedude` (автоопределение порта)

## Датчики

- **BMP280** (I2C, адрес `0x76`) — температура (±1 °C) и давление (±1 hPa).
  Собственный драйвер на `embedded-hal` 0.2 (без внешних зависимостей).

- **DHT11** (однопроводной, D2) — температура (±2 °C) и влажность (±5 %).
  Собственный драйвер через регистры AVR (`PORTD` / `DDRD` / `PIND`), без внешних крейт.

## Требования

```bash
rustup toolchain install nightly
cargo install ravedude
# AVR-тулчейн (Ubuntu/Debian):
sudo apt install avr-gcc avr-libc avrdude binutils-avr
# Права на serial-порт:
sudo usermod -a -G uucp $USER
# перелогиниться
```

## Быстрый старт

```bash
# Собрать и прошить
cargo flash

# Только сборка
cargo build --release

# Собрать HEX-файл
make hex

# Открыть монитор порта
make monitor

# Прошить с другим портом
RAVEDUDE_PORT=/dev/ttyACM0 cargo flash
```

## Запуск из VS Code

| Действие | Клавиши |
|---|---|
| Собрать и прошить | Ctrl+Shift+B |
| Прошить (через отладку) | F5 |

## Подключение (пины)

### BMP280 (I2C)

| BMP280 | Arduino Uno |
|--------|-------------|
| VCC    | VIN         |
| GND    | GND         |
| SDA    | A4 (SDA)    |
| SCL    | A5 (SCL)    |

Адрес I2C: `0x76`. Подтягивающие резисторы SDA/SCL — встроенные в модуль.

### DHT11

| DHT11 | Arduino Uno |
|-------|-------------|
| VCC   | 5V          |
| DATA  | D2          |
| GND   | GND         |

Между DATA и VCC необходима подтяжка 4.7–10 кОм (на модулях уже впаяна).

## Планы

- [x] BMP280 (температура, давление) + DHT11 (температура, влажность)
- [ ] Дисплей (I2C OLED/LCD)
- [ ] Корпус (3D-печать)
- [ ] Логирование на SD-карту
- [ ] Калибровка датчиков
