//! STOP as a latch: once pressed, stop frames keep going out until the drone acknowledges one.
//! A single frame can be lost on a serial line that also carries log text, and a stop that was
//! lost is the one failure this app must not have.

use std::collections::VecDeque;

/// Stop frames sent at once when STOP is pressed.
pub const STOP_BURST: usize = 3;
/// While no acknowledgement arrived, another stop goes out this often.
pub const STOP_RESEND_MS: u64 = 50;
/// Sequence numbers of unanswered stops remembered (the newest ones).
const REMEMBERED: usize = 64;

/// Where a stop is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopStatus {
    /// STOP was not pressed in this session.
    Idle,
    /// Pressed, and the drone has not answered: stops are still going out.
    Pending {
        /// When it was pressed.
        since_ms: u64,
    },
    /// The drone acknowledged a stop.
    Acknowledged {
        /// When the acknowledgement arrived.
        at_ms: u64,
        /// How long after the press.
        after_ms: u64,
    },
}

/// The latch. It only keeps time and sequence numbers; the session encodes the frames.
#[derive(Debug, Clone)]
pub struct StopLatch {
    status: StopStatus,
    last_sent_ms: u64,
    seqs: VecDeque<u16>,
}

impl Default for StopLatch {
    fn default() -> Self {
        Self::new()
    }
}

impl StopLatch {
    /// Not pressed.
    pub fn new() -> Self {
        Self {
            status: StopStatus::Idle,
            last_sent_ms: 0,
            seqs: VecDeque::new(),
        }
    }

    /// STOP was pressed. Returns how many stop frames to send now. Pressing again while a stop
    /// is pending sends another burst and keeps the time of the first press.
    pub fn press(&mut self, now_ms: u64) -> usize {
        if !matches!(self.status, StopStatus::Pending { .. }) {
            self.status = StopStatus::Pending { since_ms: now_ms };
        }
        self.last_sent_ms = now_ms;
        STOP_BURST
    }

    /// True when a pending stop has to be sent again now.
    pub fn due(&mut self, now_ms: u64) -> bool {
        let pending = matches!(self.status, StopStatus::Pending { .. });
        if pending && now_ms.saturating_sub(self.last_sent_ms) >= STOP_RESEND_MS {
            self.last_sent_ms = now_ms;
            return true;
        }
        false
    }

    /// A stop frame went into the outbox with this sequence number.
    pub fn sent(&mut self, seq: u16) {
        if self.seqs.len() == REMEMBERED {
            self.seqs.pop_front();
        }
        self.seqs.push_back(seq);
    }

    /// An acknowledgement arrived for the command with this sequence number. Returns true when
    /// it answers one of our stops; a pending stop is then over.
    pub fn acknowledge(&mut self, now_ms: u64, seq: u16) -> bool {
        if !self.seqs.contains(&seq) {
            return false;
        }
        if let StopStatus::Pending { since_ms } = self.status {
            self.status = StopStatus::Acknowledged {
                at_ms: now_ms,
                after_ms: now_ms.saturating_sub(since_ms),
            };
            self.seqs.clear();
        }
        true
    }

    /// Where the stop is.
    pub fn status(&self) -> StopStatus {
        self.status
    }

    /// True while stops are going out unanswered.
    pub fn pending(&self) -> bool {
        matches!(self.status, StopStatus::Pending { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_sends_a_burst_and_then_repeats_until_acknowledged() {
        let mut latch = StopLatch::new();
        assert!(!latch.due(1000), "nothing is sent before a press");
        assert_eq!(latch.press(1000), STOP_BURST);
        for seq in 1..=3 {
            latch.sent(seq);
        }
        assert!(!latch.due(1000 + STOP_RESEND_MS - 1));
        assert!(latch.due(1000 + STOP_RESEND_MS));
        latch.sent(4);
        assert!(!latch.due(1000 + STOP_RESEND_MS + 1), "one frame per period");
        assert!(latch.due(1000 + 2 * STOP_RESEND_MS));
        latch.sent(5);

        assert!(!latch.acknowledge(1120, 99), "an answer to something else");
        assert!(latch.pending());
        assert!(latch.acknowledge(1130, 4));
        assert_eq!(
            latch.status(),
            StopStatus::Acknowledged {
                at_ms: 1130,
                after_ms: 130
            }
        );
        assert!(!latch.due(5000), "it stops repeating once answered");
    }

    #[test]
    fn pressing_again_keeps_the_first_press_time_and_a_new_press_starts_over() {
        let mut latch = StopLatch::new();
        latch.press(100);
        latch.press(300);
        assert_eq!(latch.status(), StopStatus::Pending { since_ms: 100 });
        latch.sent(7);
        assert!(latch.acknowledge(350, 7));
        latch.press(900);
        assert_eq!(latch.status(), StopStatus::Pending { since_ms: 900 });
        assert!(
            !latch.acknowledge(950, 7),
            "an old answer does not end a new stop"
        );
    }

    #[test]
    fn with_a_dead_link_it_keeps_sending_and_forgets_only_the_oldest_numbers() {
        let mut latch = StopLatch::new();
        latch.press(0);
        let mut seq = 0u16;
        for k in 1..=200u64 {
            assert!(latch.due(k * STOP_RESEND_MS));
            seq += 1;
            latch.sent(seq);
        }
        assert!(latch.pending());
        assert!(!latch.acknowledge(20_000, 1), "long forgotten");
        assert!(latch.acknowledge(20_000, seq));
    }
}
