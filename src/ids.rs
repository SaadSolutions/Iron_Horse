//! Typed identifiers used to refer to game content by name.
//!
//! Every id is a string under the hood (so content files stay readable),
//! but each kind gets its own type so the compiler stops us from, say,
//! passing an item id where a dialogue id is expected.

use std::fmt;

use serde::{Deserialize, Serialize};

/// Declares a string-backed id type.
macro_rules! string_id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub String);

        impl From<&str> for $name {
            fn from(value: &str) -> Self {
                Self(value.to_owned())
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

string_id!(
    /// A kind of item, e.g. `"apple"`. Defined in `assets/items.ron`.
    ItemId
);
string_id!(
    /// One specific item lying in the world, e.g. `"apple_by_well"`.
    PlacementId
);
string_id!(
    /// A character in the world. Defined in `assets/world.ron`.
    NpcId
);
string_id!(
    /// A conversation tree. Defined in `assets/dialogue.ron`.
    DialogueId
);
string_id!(
    /// One step (node) inside a conversation tree.
    NodeId
);
string_id!(
    /// A named story fact, e.g. `"returned_hammer"`. Flags are created simply by setting them.
    FlagId
);
