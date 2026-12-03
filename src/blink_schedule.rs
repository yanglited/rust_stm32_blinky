const BASE_BLINK_MS: u32 = 1000;
/// Each button press moves one step: /2 three times, then x2 three times.
const BLINK_DIVISORS: [u32; 6] = [1, 2, 4, 8, 4, 2];

/// Cycles the blink time through BASE_BLINK_MS / BLINK_DIVISORS.
pub struct BlinkSchedule {
    step: usize,
}

impl BlinkSchedule {
    pub fn new() -> Self {
        Self { step: 0 }
    }

    pub fn advance(&mut self) {
        self.step = (self.step + 1) % BLINK_DIVISORS.len();
    }

    pub fn blink_ms(&self) -> u32 {
        BASE_BLINK_MS / BLINK_DIVISORS[self.step]
    }
}
