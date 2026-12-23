pub(crate) use atmega_hal as arduino_hal;
use embedded_hal::delay::DelayNs;

use crate::FadingLed;
pub(crate) use arduino_hal::{
    entry,
    port::{mode, Pin, PinOps},
};

pub(crate) fn delay_us(us: u32) {
    arduino_hal::delay::Delay::<arduino_hal::clock::MHz16>::new().delay_us(us);
}

#[cfg(feature = "debug")]
pub(crate) fn delay_ms(ms: u32) {
    arduino_hal::delay::Delay::<arduino_hal::clock::MHz16>::new().delay_ms(ms);
}

pub(crate) fn leds(pins: arduino_hal::Pins) -> [FadingLed<impl PinOps>; 13] {
    [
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
    ]
}
