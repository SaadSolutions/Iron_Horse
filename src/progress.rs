//! The player's progress through the game: everything that changes as you
//! play and therefore needs saving (apart from the player's position).
//!
//! Content (dialogue, and later quests, doors, shops...) talks to progress
//! through two small vocabularies defined here:
//! - [`Condition`]: a question about progress ("does the player have 3 apples?").
//! - [`Effect`]: a change to progress ("give the player 5 coins").
//!
//! To add a new kind of condition or effect, add a variant and handle it in
//! [`Progress::meets`] / [`Progress::apply`]; the compiler will point out
//! anything else that needs updating.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::ids::{FlagId, ItemId, PlacementId};
use crate::inventory::Inventory;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum Condition {
    /// The player carries at least this many of the item.
    HasItem(ItemId, u32),
    /// The flag has been set.
    Flag(FlagId),
    /// The flag has not been set.
    NotFlag(FlagId),
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum Effect {
    GiveItem(ItemId, u32),
    TakeItem(ItemId, u32),
    SetFlag(FlagId),
}

impl Condition {
    /// The item this condition refers to, if any (used to validate content).
    pub fn item(&self) -> Option<&ItemId> {
        match self {
            Condition::HasItem(item, _) => Some(item),
            Condition::Flag(_) | Condition::NotFlag(_) => None,
        }
    }
}

impl Effect {
    /// The item this effect refers to, if any (used to validate content).
    pub fn item(&self) -> Option<&ItemId> {
        match self {
            Effect::GiveItem(item, _) | Effect::TakeItem(item, _) => Some(item),
            Effect::SetFlag(_) => None,
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct Progress {
    pub inventory: Inventory,
    flags: BTreeSet<FlagId>,
    /// World items that have already been picked up (so they stay gone).
    collected: BTreeSet<PlacementId>,
}

impl Progress {
    pub fn has_flag(&self, flag: &FlagId) -> bool {
        self.flags.contains(flag)
    }

    pub fn is_collected(&self, placement: &PlacementId) -> bool {
        self.collected.contains(placement)
    }

    /// Records that a world item was picked up and adds it to the inventory.
    pub fn collect(&mut self, placement: &PlacementId, item: &ItemId) {
        if self.collected.insert(placement.clone()) {
            self.inventory.add(item, 1);
        }
    }

    pub fn meets(&self, condition: &Condition) -> bool {
        match condition {
            Condition::HasItem(item, count) => self.inventory.count(item) >= *count,
            Condition::Flag(flag) => self.has_flag(flag),
            Condition::NotFlag(flag) => !self.has_flag(flag),
        }
    }

    pub fn meets_all(&self, conditions: &[Condition]) -> bool {
        conditions.iter().all(|condition| self.meets(condition))
    }

    pub fn apply(&mut self, effect: &Effect) {
        match effect {
            Effect::GiveItem(item, count) => self.inventory.add(item, *count),
            Effect::TakeItem(item, count) => {
                self.inventory.remove(item, *count);
            }
            Effect::SetFlag(flag) => {
                self.flags.insert(flag.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collecting_twice_only_counts_once() {
        let mut progress = Progress::default();
        let spot = PlacementId::from("apple_1");
        let apple = ItemId::from("apple");
        progress.collect(&spot, &apple);
        progress.collect(&spot, &apple);
        assert!(progress.is_collected(&spot));
        assert_eq!(progress.inventory.count(&apple), 1);
    }

    #[test]
    fn conditions_follow_effects() {
        let mut progress = Progress::default();
        let has_coins = Condition::HasItem("coin".into(), 5);
        let met_smith = Condition::Flag("met_smith".into());
        let not_met_smith = Condition::NotFlag("met_smith".into());

        assert!(!progress.meets(&has_coins));
        assert!(progress.meets(&not_met_smith));

        progress.apply(&Effect::GiveItem("coin".into(), 5));
        progress.apply(&Effect::SetFlag("met_smith".into()));

        assert!(progress.meets_all(&[has_coins.clone(), met_smith]));
        assert!(!progress.meets(&not_met_smith));

        progress.apply(&Effect::TakeItem("coin".into(), 1));
        assert!(!progress.meets(&has_coins));
    }
}
