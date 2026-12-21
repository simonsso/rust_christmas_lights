#![no_std]
#![no_main]

const INTERNAL_MAX: i32 = 0x1FF00;
#[cfg(feature = "attiny85")]
const PWM_TICK_DELAY_US: u32 = 30;
#[cfg(feature = "beetle")]
const PWM_TICK_DELAY_US: u32 = 11;
extern crate panic_halt;

#[cfg(all(feature = "attiny85", feature = "beetle"))]
compile_error!("Select exactly one hardware target: attiny85 or beetle");

#[cfg(feature = "attiny85")]
use arduino_hal_attiny as arduino_hal;
#[cfg(feature = "beetle")]
use atmega_hal as arduino_hal;

use arduino_hal::port::{mode, Pin, PinOps};
use deposit_iter::Deposit;

#[cfg(feature = "beetle")]
use embedded_hal::delay::DelayNs;

#[cfg(feature = "beetle")]
fn delay_us(us: u32) {
    arduino_hal::delay::Delay::<arduino_hal::clock::MHz16>::new().delay_us(us);
}

#[cfg(feature = "beetle")]
fn delay_ms(ms: u32) {
    arduino_hal::delay::Delay::<arduino_hal::clock::MHz16>::new().delay_ms(ms);
}

#[cfg(feature = "attiny85")]
fn delay_us(us: u32) {
    arduino_hal::delay_us(us);
}

#[cfg(feature = "attiny85")]
fn delay_ms(ms: u32) {
    arduino_hal::delay_ms(ms);
}

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);

    #[cfg(feature = "attiny85")]
    let mut leds = [
        FadingLed::new(pins.d0.into_output().downgrade(), 13),
        FadingLed::new(pins.d1.into_output().downgrade(), 17),
        FadingLed::new(pins.d2.into_output().downgrade(), 19),
        FadingLed::new(pins.d3.into_output().downgrade(), 23),
        FadingLed::new(pins.d4.into_output().downgrade(), 29),
    ];
    #[cfg(feature = "beetle")]
    let mut leds = [
        FadingLed::new(pins.pd2.into_output().downgrade(), 31),
        FadingLed::new(pins.pd3.into_output().downgrade(), 37),
        FadingLed::new(pins.pd1.into_output().downgrade(), 41),
        FadingLed::new(pins.pd0.into_output().downgrade(), 43),
        FadingLed::new(pins.pb5.into_output().downgrade(), 47),
        FadingLed::new(pins.pb6.into_output().downgrade(), 53),
        FadingLed::new(pins.pb7.into_output().downgrade(), 59),
        FadingLed::new(pins.pf7.into_output().downgrade(), 61),
        FadingLed::new(pins.pf6.into_output().downgrade(), 67),
        FadingLed::new(pins.pf5.into_output().downgrade(), 71),
        FadingLed::new(pins.pb3.into_output().downgrade(), 73),
        FadingLed::new(pins.pb1.into_output().downgrade(), 79),
        FadingLed::new(pins.pb2.into_output().downgrade(), 83),
    ];

    #[cfg(feature = "debug")]
    leds.iter_mut().for_each(|l| {
        l.blink(10);
    });

    loop {
        for _ in 0..260 {
            leds.iter_mut().for_each(|l| l.tick_pwm());
            delay_us(PWM_TICK_DELAY_US);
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
            delay_ms(100);
            self.pin.set_low();
            delay_ms(100);
        }
    }
}
