use embassy_stm32::exti::ExtiInput;
use embassy_stm32::mode::Async;
use embassy_time::Timer;

/// How long a mechanical contact keeps bouncing after it changes state.
const DEBOUNCE_MS: u64 = 20;

/// The blue B1 button on the Nucleo board (PC13, reads low while pressed).
pub struct UserButton<'d> {
    input: ExtiInput<'d, Async>,
}

impl<'d> UserButton<'d> {
    pub fn new(input: ExtiInput<'d, Async>) -> Self {
        Self { input }
    }

    /// Sleeps until the button is pressed again, counting each press once.
    pub async fn wait_for_press(&mut self) {
        self.wait_for_stable_release().await;
        self.wait_for_stable_press().await;
    }

    async fn wait_for_stable_release(&mut self) {
        loop {
            self.input.wait_for_high().await;
            Timer::after_millis(DEBOUNCE_MS).await;
            if self.input.is_high() {
                return;
            }
        }
    }

    async fn wait_for_stable_press(&mut self) {
        loop {
            self.input.wait_for_low().await;
            Timer::after_millis(DEBOUNCE_MS).await;
            if self.input.is_low() {
                return;
            }
        }
    }
}
