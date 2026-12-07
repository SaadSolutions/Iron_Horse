//! What the player is carrying: a count per item kind.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::ids::ItemId;

/// Items stack: carrying three apples is one entry with a count of 3.
/// A `BTreeMap` keeps the listing in a stable (alphabetical by id) order.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Inventory {
    counts: BTreeMap<ItemId, u32>,
}

impl Inventory {
    pub fn add(&mut self, item: &ItemId, count: u32) {
        if count > 0 {
            *self.counts.entry(item.clone()).or_insert(0) += count;
        }
    }

    /// Removes `count` of `item`. Removes nothing and returns `false`
    /// if the player does not have enough.
    pub fn remove(&mut self, item: &ItemId, count: u32) -> bool {
        let held = self.count(item);
        if held < count {
            return false;
        }
        if held == count {
            self.counts.remove(item);
        } else {
            self.counts.insert(item.clone(), held - count);
        }
        true
    }

    pub fn count(&self, item: &ItemId) -> u32 {
        self.counts.get(item).copied().unwrap_or(0)
    }

    /// Every carried item kind with its count.
    pub fn iter(&self) -> impl Iterator<Item = (&ItemId, u32)> {
        self.counts.iter().map(|(item, &count)| (item, count))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_stack() {
        let mut inventory = Inventory::default();
        let apple = ItemId::from("apple");
        inventory.add(&apple, 2);
        inventory.add(&apple, 1);
        assert_eq!(inventory.count(&apple), 3);
        assert_eq!(inventory.iter().count(), 1);
    }

    #[test]
    fn cannot_remove_more_than_held() {
        let mut inventory = Inventory::default();
        let coin = ItemId::from("coin");
        inventory.add(&coin, 2);
        assert!(!inventory.remove(&coin, 3));
        assert_eq!(inventory.count(&coin), 2);
    }

    #[test]
    fn removing_everything_clears_the_entry() {
        let mut inventory = Inventory::default();
        let coin = ItemId::from("coin");
        inventory.add(&coin, 2);
        assert!(inventory.remove(&coin, 2));
        assert_eq!(inventory.iter().count(), 0);
    }
}
