use stm32l4xx_hal::gpio::{Floating, Input, PC13};

/// The blue B1 button on the Nucleo board (PC13, reads low while pressed).
pub struct UserButton {
    pin: PC13<Input<Floating>>,
    was_pressed: bool,
}

impl UserButton {
    pub fn new(pin: PC13<Input<Floating>>) -> Self {
        Self {
            pin,
            was_pressed: false,
        }
    }

    /// True only once per press: on the poll where it goes from released to pressed.
    pub fn was_just_pressed(&mut self) -> bool {
        let is_pressed = self.pin.is_low();
        let just_pressed = is_pressed && !self.was_pressed;
        self.was_pressed = is_pressed;
        just_pressed
    }
}
