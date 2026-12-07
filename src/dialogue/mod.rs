//! Branching dialogue: the data model (loaded from `assets/dialogue.ron`)
//! and [`Conversation`], which walks through it.
//!
//! A [`Dialogue`] is a graph of [`Node`]s. Each node is a line spoken by
//! the character plus the [`Choice`]s the player can answer with. Choices
//! can require [`Condition`]s (hidden when unmet), trigger [`Effect`]s, and
//! lead to another node or end the conversation.

mod conversation;

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::ids::NodeId;
use crate::progress::{Condition, Effect, Progress};

pub use conversation::{ChoiceOutcome, Conversation};

#[derive(Debug, Clone, Deserialize)]
pub struct Dialogue {
    /// Where the conversation starts. The first entry whose conditions are
    /// met wins, so a character can greet you differently as the story moves on.
    /// The last entry should have no conditions, as a fallback.
    pub entries: Vec<Entry>,
    pub nodes: BTreeMap<NodeId, Node>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Entry {
    #[serde(default)]
    pub requires: Vec<Condition>,
    pub node: NodeId,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Node {
    /// What the character says.
    pub text: String,
    /// The player's possible replies. With none, the player can only leave.
    #[serde(default)]
    pub choices: Vec<Choice>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Choice {
    pub text: String,
    /// The choice is only shown if all of these are met.
    #[serde(default)]
    pub requires: Vec<Condition>,
    /// Applied when the choice is picked.
    #[serde(default)]
    pub effects: Vec<Effect>,
    /// The node to go to next; `None` ends the conversation.
    #[serde(default)]
    pub next: Option<NodeId>,
}

impl Dialogue {
    /// The node a new conversation should start at, given current progress.
    pub fn entry_node(&self, progress: &Progress) -> Option<&NodeId> {
        self.entries
            .iter()
            .find(|entry| progress.meets_all(&entry.requires))
            .map(|entry| &entry.node)
    }
}
