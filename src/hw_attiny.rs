pub(crate) use arduino_hal_attiny as arduino_hal;

use crate::FadingLed;
pub(crate) use arduino_hal::{
    entry,
    port::{mode, Pin, PinOps},
};

pub(crate) fn delay_us(us: u32) {
    arduino_hal::delay_us(us);
}

#[cfg(feature = "debug")]
pub(crate) fn delay_ms(ms: u32) {
    arduino_hal::delay_ms(ms);
}

pub(crate) fn leds(pins: arduino_hal_attiny::Pins) -> [FadingLed<impl PinOps>; 5] {
    [
        FadingLed::new(pins.d0.into_output().downgrade(), 67),
        FadingLed::new(pins.d1.into_output().downgrade(), 71),
        FadingLed::new(pins.d2.into_output().downgrade(), 73),
        FadingLed::new(pins.d3.into_output().downgrade(), 61),
        FadingLed::new(pins.d4.into_output().downgrade(), 53),
    ]
}
