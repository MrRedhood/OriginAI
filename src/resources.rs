use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Ledger {
    original: u32,
    capacity: u32,
    wild: u32,
    pub(super) stock: u32,
    consumed: u32,
    regenerated: u32,
    renewed: bool,
}
impl Ledger {
    pub(super) fn new(original: u32) -> Self {
        Self {
            original,
            capacity: original,
            wild: original,
            stock: 0,
            consumed: 0,
            regenerated: 0,
            renewed: false,
        }
    }
    pub(super) fn transfer(&mut self, amount: u32) -> u32 {
        let actual = amount.min(self.wild);
        self.wild -= actual;
        self.stock += actual;
        actual
    }
    pub(super) fn consume(&mut self) -> bool {
        if self.stock == 0 {
            return false;
        }
        self.stock -= 1;
        self.consumed += 1;
        true
    }
    pub(super) fn renew(&mut self) {
        self.capacity = 2 * self.original;
        self.renewed = true;
        self.regenerate();
    }
    fn regenerate(&mut self) {
        if self.renewed && self.wild + self.stock < self.capacity {
            self.wild += 1;
            self.regenerated += 1;
        }
    }
    pub(super) fn valid(&self) -> bool {
        self.wild + self.stock <= self.capacity
            && self.wild + self.stock + self.consumed == self.original + self.regenerated
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transfers_and_regeneration_are_bounded() {
        let mut food = Ledger::new(3);
        assert!(!food.consume());
        assert_eq!(food.transfer(10), 3);
        assert_eq!(food.transfer(1), 0);
        assert!(food.consume());
        food.regenerate();
        assert_eq!(food.regenerated, 0);
        food.renew();
        for _ in 0..100 {
            food.regenerate();
            assert!(food.valid());
        }
        assert_eq!(
            (food.capacity, food.stock, food.wild, food.regenerated),
            (6, 2, 4, 4)
        );
    }
}
