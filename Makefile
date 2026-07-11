.PHONY: build flash monitor hex

build:
	cargo build --release

flash:
	cargo run --release

monitor:
	ravedude uno

hex: build
	avr-objcopy -O ihex target/avr-unknown-gnu-atmega328/release/Termometer.elf \
		target/avr-unknown-gnu-atmega328/release/Termometer.hex

clean:
	cargo clean
