//! A conversation in progress.

use crate::ids::{DialogueId, NodeId};
use crate::progress::{Effect, Progress};

use super::{Choice, Dialogue, Node};

/// Which dialogue we are in and where. It stores ids rather than
/// references so the game can keep it around without lifetime juggling;
/// pass the matching [`Dialogue`] back in when calling its methods.
#[derive(Debug, Clone, PartialEq)]
pub struct Conversation {
    pub speaker: String,
    pub dialogue: DialogueId,
    node: NodeId,
}

/// What happened after the player picked a choice.
#[derive(Debug, Clone, PartialEq)]
pub enum ChoiceOutcome {
    /// The index did not match any visible choice; nothing happened.
    Invalid,
    /// Moved to another node. Holds the effects that were applied.
    Continued(Vec<Effect>),
    /// The conversation is over. Holds the effects that were applied.
    Ended(Vec<Effect>),
}

impl Conversation {
    /// Starts talking, or returns `None` if no entry point applies.
    pub fn start(
        speaker: &str,
        dialogue_id: &DialogueId,
        dialogue: &Dialogue,
        progress: &Progress,
    ) -> Option<Self> {
        let node = dialogue.entry_node(progress)?.clone();
        Some(Self {
            speaker: speaker.to_owned(),
            dialogue: dialogue_id.clone(),
            node,
        })
    }

    pub fn node<'a>(&self, dialogue: &'a Dialogue) -> &'a Node {
        // Content validation guarantees every referenced node exists.
        &dialogue.nodes[&self.node]
    }

    /// The choices whose conditions are currently met, in order.
    pub fn visible_choices<'a>(
        &self,
        dialogue: &'a Dialogue,
        progress: &Progress,
    ) -> Vec<&'a Choice> {
        self.node(dialogue)
            .choices
            .iter()
            .filter(|choice| progress.meets_all(&choice.requires))
            .collect()
    }

    /// Picks the `index`-th visible choice (0-based), applying its effects.
    ///
    /// When a node has no visible choices, index 0 means "leave".
    pub fn choose(
        &mut self,
        index: usize,
        dialogue: &Dialogue,
        progress: &mut Progress,
    ) -> ChoiceOutcome {
        let choices = self.visible_choices(dialogue, progress);
        if choices.is_empty() {
            return if index == 0 {
                ChoiceOutcome::Ended(Vec::new())
            } else {
                ChoiceOutcome::Invalid
            };
        }
        let Some(choice) = choices.get(index) else {
            return ChoiceOutcome::Invalid;
        };

        for effect in &choice.effects {
            progress.apply(effect);
        }
        let effects = choice.effects.clone();
        match &choice.next {
            Some(next) => {
                self.node = next.clone();
                ChoiceOutcome::Continued(effects)
            }
            None => ChoiceOutcome::Ended(effects),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::ItemId;

    const SAMPLE: &str = r#"
        #![enable(implicit_some)]
        (
            entries: [
                (requires: [Flag("paid")], node: "thanks"),
                (node: "ask"),
            ],
            nodes: {
                "ask": (
                    text: "Got a coin?",
                    choices: [
                        (text: "Here.", requires: [HasItem("coin", 1)],
                         effects: [TakeItem("coin", 1), SetFlag("paid")], next: "thanks"),
                        (text: "No."),
                    ],
                ),
                "thanks": (text: "Thank you!"),
            },
        )
    "#;

    fn setup() -> (Dialogue, DialogueId) {
        (ron::from_str(SAMPLE).unwrap(), DialogueId::from("beggar"))
    }

    #[test]
    fn locked_choices_are_hidden() {
        let (dialogue, id) = setup();
        let progress = Progress::default();
        let conversation = Conversation::start("Beggar", &id, &dialogue, &progress).unwrap();
        let choices = conversation.visible_choices(&dialogue, &progress);
        assert_eq!(choices.len(), 1);
        assert_eq!(choices[0].text, "No.");
    }

    #[test]
    fn choosing_applies_effects_and_moves_on() {
        let (dialogue, id) = setup();
        let mut progress = Progress::default();
        progress.inventory.add(&ItemId::from("coin"), 1);

        let mut conversation = Conversation::start("Beggar", &id, &dialogue, &progress).unwrap();
        let outcome = conversation.choose(0, &dialogue, &mut progress);

        assert!(matches!(outcome, ChoiceOutcome::Continued(ref effects) if effects.len() == 2));
        assert_eq!(conversation.node(&dialogue).text, "Thank you!");
        assert_eq!(progress.inventory.count(&ItemId::from("coin")), 0);

        // A node without choices can only be left.
        assert_eq!(
            conversation.choose(1, &dialogue, &mut progress),
            ChoiceOutcome::Invalid
        );
        assert_eq!(
            conversation.choose(0, &dialogue, &mut progress),
            ChoiceOutcome::Ended(vec![])
        );
    }

    #[test]
    fn entry_point_depends_on_progress() {
        let (dialogue, id) = setup();
        let mut progress = Progress::default();
        progress.apply(&Effect::SetFlag("paid".into()));
        let conversation = Conversation::start("Beggar", &id, &dialogue, &progress).unwrap();
        assert_eq!(conversation.node(&dialogue).text, "Thank you!");
    }
}
