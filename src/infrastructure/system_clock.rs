use chrono::{DateTime, Utc};

use crate::ports::clock::Clock;

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_clock_returns_recent_timestamp() {
        let before = Utc::now();
        let ts = SystemClock.now();
        let after = Utc::now();
        assert!(ts >= before);
        assert!(ts <= after);
    }
}
