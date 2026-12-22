#![no_std]
#![no_main]

const INTERNAL_MAX: i32 = 0x1FF00;
const PWM_TICK_DELAY_US: u32 = 11;
extern crate panic_halt;

#[cfg(not(any(target_vendor = "digispark", target_vendor = "tecnoiot")))]
compile_error!("Select attiny85.json or atmega32u4.json as the build target");

#[cfg(target_vendor = "digispark")]
#[path = "hw_attiny.rs"]
mod hw;
#[cfg(target_vendor = "tecnoiot")]
#[path = "hw_beetle.rs"]
mod hw;

use deposit_iter::Deposit;
use hw::{mode, Pin, PinOps};

#[hw::entry]
fn main() -> ! {
    let dp = hw::arduino_hal::Peripherals::take().unwrap();
    let pins = hw::arduino_hal::pins!(dp);
    let mut leds = hw::leds(pins);

    #[cfg(feature = "debug")]
    leds.iter_mut().for_each(|l| {
        l.blink(10);
    });

    loop {
        for _ in 0..260 {
            leds.iter_mut().for_each(|l| l.tick_pwm());
            hw::delay_us(PWM_TICK_DELAY_US);
        }
        leds.iter_mut().for_each(|l| l.start_pwm_cycle());
        leds.iter_mut().for_each(|l| l.advance_fade());
    }
}

pub(crate) struct FadingLed<PIN: PinOps> {
    pin: Pin<mode::Output, PIN>,
    internal: i32,
    increment: i32,
    pwm: Deposit,
}
impl<PIN: PinOps> FadingLed<PIN> {
    pub(crate) fn new(mut pin: Pin<mode::Output, PIN>, increment: i32) -> Self {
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
            hw::delay_ms(100);
            self.pin.set_low();
            hw::delay_ms(100);
        }
    }
}
