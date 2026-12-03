const BASE_BLINK_MS: u32 = 1000;
/// Each button press moves one step: /2 four times, then x2 four times.
const BLINK_DIVISORS: [u32; 8] = [1, 2, 4, 8, 16, 8, 4, 2];

/// Cycles the blink time through BASE_BLINK_MS / BLINK_DIVISORS.
pub struct BlinkSchedule {
    step: usize,
}

impl BlinkSchedule {
    pub const fn new() -> Self {
        Self { step: 0 }
    }

    pub fn advance(&mut self) {
        self.step = (self.step + 1) % BLINK_DIVISORS.len();
    }

    pub const fn blink_ms(&self) -> u32 {
        BASE_BLINK_MS / BLINK_DIVISORS[self.step]
    }
}
