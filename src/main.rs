#![no_std]
#![no_main]

mod blink_schedule;
mod button;

use blink_schedule::BlinkSchedule;
use button::UserButton;
use cortex_m_rt::entry;
use panic_halt as _;
use stm32l4xx_hal::{delay::Delay, pac, prelude::*};

/// How often the main loop wakes up to check the button.
const POLL_INTERVAL_MS: u32 = 10;

#[entry]
fn main() -> ! {
    let core = cortex_m::Peripherals::take().unwrap();
    let dp = pac::Peripherals::take().unwrap();

    let mut flash = dp.FLASH.constrain();
    let mut rcc = dp.RCC.constrain();
    let mut pwr = dp.PWR.constrain(&mut rcc.apb1r1);
    let clocks = rcc.cfgr.freeze(&mut flash.acr, &mut pwr);

    let mut gpioa = dp.GPIOA.split(&mut rcc.ahb2);
    let mut gpioc = dp.GPIOC.split(&mut rcc.ahb2);

    let mut led = gpioa
        .pa5
        .into_push_pull_output(&mut gpioa.moder, &mut gpioa.otyper);
    let mut button = UserButton::new(
        gpioc
            .pc13
            .into_floating_input(&mut gpioc.moder, &mut gpioc.pupdr),
    );
    let mut delay = Delay::new(core.SYST, clocks);

    let mut schedule = BlinkSchedule::new();
    let mut ms_since_toggle = 0;

    loop {
        if button.was_just_pressed() {
            schedule.advance();
        }
        if ms_since_toggle >= schedule.blink_ms() {
            led.toggle();
            ms_since_toggle = 0;
        }
        delay.delay_ms(POLL_INTERVAL_MS);
        ms_since_toggle += POLL_INTERVAL_MS;
    }
}
