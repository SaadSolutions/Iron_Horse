//! Loads the game's content (items, world layout, dialogue) from the RON
//! files in `assets/` and checks that they fit together.
//!
//! The files are embedded into the executable at compile time, so the game
//! runs from any directory. Validation catches typos such as a dialogue
//! choice pointing at a node that does not exist; the test at the bottom
//! runs it on the real assets, so `cargo test` checks content edits too.

use std::collections::{BTreeMap, HashSet};
use std::fmt;

use serde::de::DeserializeOwned;

use crate::dialogue::Dialogue;
use crate::ids::{DialogueId, ItemId};
use crate::item::ItemDef;
use crate::progress::{Condition, Effect};
use crate::world::World;

const ITEMS_FILE: &str = include_str!("../assets/items.ron");
const WORLD_FILE: &str = include_str!("../assets/world.ron");
const DIALOGUE_FILE: &str = include_str!("../assets/dialogue.ron");

pub struct Content {
    pub items: BTreeMap<ItemId, ItemDef>,
    pub dialogues: BTreeMap<DialogueId, Dialogue>,
    pub world: World,
}

impl Content {
    /// Loads the content bundled with the game.
    pub fn load() -> Result<Self, ContentError> {
        Self::parse(ITEMS_FILE, WORLD_FILE, DIALOGUE_FILE)
    }

    pub fn parse(items: &str, world: &str, dialogues: &str) -> Result<Self, ContentError> {
        let content = Self {
            items: parse_file("items.ron", items)?,
            world: parse_file("world.ron", world)?,
            dialogues: parse_file("dialogue.ron", dialogues)?,
        };
        let problems = content.validate();
        if problems.is_empty() {
            Ok(content)
        } else {
            Err(ContentError::Invalid(problems))
        }
    }

    /// The display name of an item, falling back to its id.
    pub fn item_name<'a>(&'a self, item: &'a ItemId) -> &'a str {
        self.items.get(item).map_or(&item.0, |def| &def.name)
    }

    /// Returns a description of every problem found (empty means all good).
    fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();
        let check_item = |item: &ItemId, context: &str, problems: &mut Vec<String>| {
            if !self.items.contains_key(item) {
                problems.push(format!("{context}: unknown item \"{item}\""));
            }
        };

        let mut placement_ids = HashSet::new();
        for placement in &self.world.items {
            if !placement_ids.insert(&placement.id) {
                problems.push(format!("world item \"{}\" is listed twice", placement.id));
            }
            check_item(
                &placement.item,
                &format!("world item \"{}\"", placement.id),
                &mut problems,
            );
        }

        let mut npc_ids = HashSet::new();
        for npc in &self.world.npcs {
            if !npc_ids.insert(&npc.id) {
                problems.push(format!("npc \"{}\" is listed twice", npc.id));
            }
            if !self.dialogues.contains_key(&npc.dialogue) {
                problems.push(format!(
                    "npc \"{}\": unknown dialogue \"{}\"",
                    npc.id, npc.dialogue
                ));
            }
        }

        for (dialogue_id, dialogue) in &self.dialogues {
            let context = format!("dialogue \"{dialogue_id}\"");
            if !dialogue
                .entries
                .iter()
                .any(|entry| entry.requires.is_empty())
            {
                problems.push(format!(
                    "{context}: needs an entry without conditions as a fallback"
                ));
            }
            let check_node = |node, place: &str, problems: &mut Vec<String>| {
                if !dialogue.nodes.contains_key(node) {
                    problems.push(format!("{context}, {place}: unknown node \"{node}\""));
                }
            };
            for entry in &dialogue.entries {
                check_node(&entry.node, "entry", &mut problems);
                for item in entry.requires.iter().filter_map(Condition::item) {
                    check_item(item, &format!("{context}, entry"), &mut problems);
                }
            }
            for (node_id, node) in &dialogue.nodes {
                for choice in &node.choices {
                    let place = format!("node \"{node_id}\", choice \"{}\"", choice.text);
                    if let Some(next) = &choice.next {
                        check_node(next, &place, &mut problems);
                    }
                    let items = (choice.requires.iter().filter_map(Condition::item))
                        .chain(choice.effects.iter().filter_map(Effect::item));
                    for item in items {
                        check_item(item, &format!("{context}, {place}"), &mut problems);
                    }
                }
            }
        }
        problems
    }
}

fn parse_file<T: DeserializeOwned>(file: &'static str, text: &str) -> Result<T, ContentError> {
    ron::from_str(text).map_err(|error| ContentError::Parse {
        file,
        message: error.to_string(),
    })
}

#[derive(Debug)]
pub enum ContentError {
    Parse { file: &'static str, message: String },
    Invalid(Vec<String>),
}

impl fmt::Display for ContentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ContentError::Parse { file, message } => {
                write!(f, "could not read assets/{file}: {message}")
            }
            ContentError::Invalid(problems) => {
                writeln!(f, "game content has problems:")?;
                for problem in problems {
                    writeln!(f, "  - {problem}")?;
                }
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_content_is_valid() {
        if let Err(error) = Content::load() {
            panic!("{error}");
        }
    }

    /// Plays through Greta's hammer quest using the real content files.
    #[test]
    fn greta_rewards_returning_the_hammer() {
        use crate::dialogue::{ChoiceOutcome, Conversation};
        use crate::progress::Progress;

        let content = Content::load().unwrap();
        let id = DialogueId::from("greta");
        let dialogue = &content.dialogues[&id];
        let mut progress = Progress::default();

        // First meeting: promise to look for the hammer.
        let mut talk = Conversation::start("Greta", &id, dialogue, &progress).unwrap();
        talk.choose(0, dialogue, &mut progress);

        // Find the hammer and come back.
        progress.inventory.add(&ItemId::from("hammer"), 1);
        let mut talk = Conversation::start("Greta", &id, dialogue, &progress).unwrap();
        assert_eq!(
            talk.visible_choices(dialogue, &progress)[0].text,
            "Here it is."
        );
        assert!(matches!(
            talk.choose(0, dialogue, &mut progress),
            ChoiceOutcome::Continued(_)
        ));

        assert_eq!(progress.inventory.count(&ItemId::from("hammer")), 0);
        assert_eq!(progress.inventory.count(&ItemId::from("coin")), 5);
        assert!(progress.has_flag(&"returned_hammer".into()));
    }

    #[test]
    fn broken_references_are_reported() {
        let items =
            r#"{ "apple": (name: "Apple", description: "", shape: Circle, color: (1, 0, 0)) }"#;
        let world = r#"(
            size: (100, 100), player_start: (50, 50),
            npcs: [(id: "bob", name: "Bob", position: (10, 10), color: (1, 1, 1), dialogue: "missing")],
            items: [(id: "pear_1", item: "pear", position: (20, 20))],
        )"#;
        let dialogues = r#"{
            "talk": (
                entries: [(requires: [Flag("x")], node: "start")],
                nodes: { "start": (text: "Hi", choices: [(text: "Go", next: Some("nowhere"))]) },
            ),
        }"#;
        let Err(ContentError::Invalid(problems)) = Content::parse(items, world, dialogues) else {
            panic!("expected validation problems");
        };
        let all = problems.join("\n");
        assert!(all.contains("unknown item \"pear\""), "{all}");
        assert!(all.contains("unknown dialogue \"missing\""), "{all}");
        assert!(all.contains("fallback"), "{all}");
        assert!(all.contains("unknown node \"nowhere\""), "{all}");
    }
}
