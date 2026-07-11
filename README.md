# Termometer

Самодельный термометр на Arduino Uno с датчиками температуры, давления и влажности. Написан на Rust.  
В будущем — корпус (3D-печать) и дальнейшие модернизации.

## Стек

- **Плата:** Arduino Uno (ATmega328P)
- **Язык:** Rust nightly + `avr-unknown-gnu-atmega328`
- **Фреймворк:** `arduino-hal` (Rahix/avr-hal)
- **Прошивка:** `ravedude` (автоопределение порта)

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

*Будут добавлены после подключения датчиков.*

## Планы

- [ ] Подключение датчиков (температура, давление, влажность)
- [ ] Дисплей (I2C OLED/LCD)
- [ ] Корпус (3D-печать)
- [ ] Логирование на SD-карту
- [ ] Калибровка датчиков
