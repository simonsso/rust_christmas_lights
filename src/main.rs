#![no_std]
#![no_main]

const INTERNAL_MAX: i32 = 0x1FF00;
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

    #[cfg(feature = "debug")]
    leds.iter_mut().for_each(|l| {
        l.blink(10);
    });

    loop {
        for _ in 0..260 {
            leds.iter_mut().for_each(|l| l.tick_pwm());
            arduino_hal::delay_us(30);
        }
        leds.iter_mut().for_each(|l| l.start_pwm_cycle());
        leds.iter_mut().for_each(|l| l.advance_fade());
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
            internal: 0,
            increment,
            pwm: Deposit::default(),
        }
    }

    #[cfg(feature = "debug")]
    fn on(&mut self) {
        self.pin.set_high();
    }

    #[cfg(feature = "debug")]
    fn off(&mut self) {
        self.pin.set_low();
    }

    fn brightness(&self) -> u16 {
        // SINE[(self.internal.abs() as u32).to_le_bytes()[1] as usize]
        ((self.internal.abs() as u32) >> 12) as u16
    }

    fn start_pwm_cycle(&mut self) {
        self.pwm = Deposit::new(self.brightness().into());
        self.pin.set_high();
    }

    fn tick_pwm(&mut self) {
        if self.pwm.next() == Some(true) {
            self.pin.set_low();
        }
    }

    fn advance_fade(&mut self) {
        self.internal += self.increment;

        if self.internal > INTERNAL_MAX {
            self.internal = -INTERNAL_MAX;
            #[cfg(feature = "debug")]
            self.blink(3);
        }
    }

    #[cfg(feature = "debug")]
    fn blink(&mut self, times: usize) {
        for _ in 0..times {
            self.pin.set_high();
            arduino_hal::delay_ms(100);
            self.pin.set_low();
            arduino_hal::delay_ms(100);
        }
    }
}
