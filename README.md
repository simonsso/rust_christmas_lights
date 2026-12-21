## Digispark ATtiny85 Christmas light

This is a rust reimplementaion for https://github.com/simonsso/christmas_lights targeting only the Digispark ATtiny low cost hardware platform.

This project is created using [Tomasz Wiszkowski's templates](https://github.com/tomasz-wiszkowski/rust-attiny85-blink)

It supports:
* Digispark ATtiny85 (default)
* TECNOIOT/CJMCU Beetle ATmega32U4 (Arduino Micro-compatible pinout)

### Requirements

To use this, you need to 
* download  `micronucleus` from [Github repo](https://github.com/micronucleus/micronucleus/tree/master). 
* install Rust nightly from 2022
* install AVR GCC

```
rustup toolchain add nightly-2026-11-29
rustup component add rust-src --toolchain nightly-2026-11-29-x86_64-unknown-linux-gnu
sudo apt-get install avr-libc gcc-avr
curl https://raw.githubusercontent.com/micronucleus/micronucleus/refs/heads/master/commandline/49-micronucleus.rules > 49-micronucleus.rules
sudo mv 49-micronucleus.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger
```

### ATTiny85 notes

Due to limitations of the programmable memory on this microcontroller,
* be sure to build and run `---release` version (`cargo build --release` or `cargo run --release`) - otherwise your code just won't fit.
* the code interfaces registers directly to preserve programmable memory (believe it or not, it's also faster this way)

### Other notes
* This has only been used on Linux. Not sure how this will work on other platforms.
* When using Arduino IDE, replace the Digispark-shipped `micronucleus` with the one you built. 
* `micronucleus` repo has bootrom upgrades that can be used to update your `attiny85`
* Updated `attiny85` won't work with obsolete version shipped by Digispark.

### Build run and flash
```
cargo flashattiny
```

### TECNOIOT/CJMCU Beetle ATmega32U4

The Beetle firmware fades LEDs connected to all 13 signal pads exposed on the
PCB: D0, D1, D2/SDA, D3/SCL, D9, D10, D11, A0, A1, A2, D14/MISO, D15/SCK,
and D16/MOSI. D12 and D13 are not broken out on this board. The I2C, UART, and
SPI pins are used as GPIO because this firmware does not initialize those
peripherals. The Beetle's PWM tick delay is shortened to 11 µs to roughly
compensate for updating 13 LEDs instead of the ATtiny's 5. Put a
current-limiting resistor in series with each LED.

Flash through the Caterina bootloader:
```
cargo beetle
```

This uses `/dev/ttyACM0` by default. Override the port when needed:
```
BEETLE_PORT=/dev/ttyACM1 cargo beetle
```
