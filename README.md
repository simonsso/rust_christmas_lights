## Digispark ATtiny85/ Beetle ATmega32U4  Christmas light

This is a rust reimplementaion for https://github.com/simonsso/christmas_lights targeting the Digispark ATtiny low cost hardware platform.

This project is created using [Tomasz Wiszkowski's templates](https://github.com/tomasz-wiszkowski/rust-attiny85-blink)

It supports:
* Digispark ATtiny85 (default)
* TECNOIOT/CJMCU Beetle ATmega32U4 (Arduino Micro-compatible pinout)

### Requirements

To use this, you need to
* download  `micronucleus` from [Github repo](https://github.com/micronucleus/micronucleus/tree/master) for attiny85 or avrdude for arduinio micro compatibles.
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
* be sure to build and run `---release` version - otherwise your code just won't fit.
* the code interfaces registers directly to preserve programmable memory (believe it or not, it's also faster this way)


### Build run and flash
```
cargo flashattiny
```
or
```
cargo flashbeetle
```

### Build

```
cargo build --release --target attiny85.json
cargo build --release --target atmega32u4.json
```

