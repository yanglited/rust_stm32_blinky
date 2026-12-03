#![no_std]
#![no_main]

mod blink_schedule;
mod button;

use core::sync::atomic::{AtomicU32, Ordering};

use blink_schedule::BlinkSchedule;
use button::UserButton;
use defmt::info;
use embassy_executor::Spawner;
use embassy_stm32::exti::{self, ExtiInput};
use embassy_stm32::gpio::{Level, Output, Pull, Speed};
use embassy_stm32::{bind_interrupts, interrupt};
use embassy_time::Timer;
use {defmt_rtt as _, panic_probe as _};

bind_interrupts!(struct Irqs {
    EXTI15_10 => exti::InterruptHandler<interrupt::typelevel::EXTI15_10>;
});

/// Current blink time: written on each button press, read by the blink task.
static BLINK_MS: AtomicU32 = AtomicU32::new(BlinkSchedule::new().blink_ms());

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_stm32::init(Default::default());

    let led = Output::new(p.PA5, Level::Low, Speed::Low);
    // The board has an external pull-up on PC13, so no internal pull is needed.
    let button = UserButton::new(ExtiInput::new(p.PC13, p.EXTI13, Pull::None, Irqs));

    spawner.spawn(blink(led).unwrap());
    change_blink_time_on_each_press(button).await;
}

#[embassy_executor::task]
async fn blink(mut led: Output<'static>) {
    loop {
        led.toggle();
        Timer::after_millis(BLINK_MS.load(Ordering::Relaxed).into()).await;
    }
}

async fn change_blink_time_on_each_press(mut button: UserButton<'static>) -> ! {
    let mut schedule = BlinkSchedule::new();
    info!("blink time: {} ms", schedule.blink_ms());
    loop {
        button.wait_for_press().await;
        schedule.advance();
        BLINK_MS.store(schedule.blink_ms(), Ordering::Relaxed);
        info!("button pressed, blink time: {} ms", schedule.blink_ms());
    }
}
