use std::sync::atomic::{AtomicUsize, Ordering};

use fend_core::Interrupt;

const MAX_CHECKS: usize = 2048;

pub(super) struct Budget(AtomicUsize);

impl Budget {
    pub(super) fn new() -> Self {
        Self(AtomicUsize::new(MAX_CHECKS))
    }

    pub(super) fn exhausted(&self) -> bool {
        self.0.load(Ordering::Relaxed) == 0
    }
}

impl Interrupt for Budget {
    fn should_interrupt(&self) -> bool {
        self.0
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1))
            .is_err()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhausted_budget_stays_interrupted() {
        let budget = Budget::new();
        for _ in 0..MAX_CHECKS {
            assert!(!budget.should_interrupt());
        }
        assert!(budget.exhausted());
        assert!(budget.should_interrupt());
        assert!(budget.should_interrupt());
    }
}
