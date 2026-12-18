#![no_std]
#![no_main]

const INTERNAL_MAX: i32 = 0xFF00;
extern crate panic_halt;

use arduino_hal::port::{mode, Pin, PinOps};
use deposit_iter::Deposit;

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);

    let mut leds = [
        FadingLed::new(pins.d0.into_output().downgrade(), 29),
        FadingLed::new(pins.d1.into_output().downgrade(), 13),
        FadingLed::new(pins.d2.into_output().downgrade(), 17),
        FadingLed::new(pins.d3.into_output().downgrade(), 23),
        FadingLed::new(pins.d4.into_output().downgrade(), 37),
    ];
    for _ in 0..3 {
        leds.iter_mut().for_each(|l| l.on());
        arduino_hal::delay_ms(400);
        leds.iter_mut().for_each(|l| l.off());
        arduino_hal::delay_ms(400);
    }
    loop {
        for _ in 0..256 {
            leds.iter_mut().for_each(|l| l.tick_pwm());
            arduino_hal::delay_us(30);
        }
        leds.iter_mut().for_each(|l| l.start_pwm_cycle());

        arduino_hal::delay_ms(2);
    }
}

struct FadingLed<PIN: PinOps> {
    pin: Pin<mode::Output, PIN>,
    internal: i32,
    increment: i32,
    pwm: Deposit,
}
impl<PIN: PinOps> FadingLed<PIN> {
    fn new(mut pin: Pin<mode::Output, PIN>, increment: i32) -> Self {
        pin.set_low();
        FadingLed {
            pin,
            internal: -INTERNAL_MAX,
            increment,
            pwm: Deposit::default(),
        }
    }

    fn on(&mut self) {
        self.pin.set_high();
    }

    fn off(&mut self) {
        self.pin.set_low();
    }

    fn brightness(&self) -> u8 {
        // SINE[(self.internal.abs() as u32).to_le_bytes()[1] as usize]
        (self.internal.abs() as u32).to_le_bytes()[1] / 2
    }

    fn start_pwm_cycle(&mut self) {
        self.pwm = Deposit::new(self.brightness().into());
        self.pin.set_high();
        self.advance_fade();
    }

    fn tick_pwm(&mut self) {
        if self.pwm.next() == Some(true) {
            self.pin.set_low();
        }
    }

    fn advance_fade(&mut self) {
        if self.internal + self.increment > INTERNAL_MAX {
            self.internal = -self.internal;
        }
        self.internal += self.increment;
    }
}
