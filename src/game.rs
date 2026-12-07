//! Top-level game state: owns everything and runs it each frame.
//!
//! The game is always in exactly one [`Mode`], which decides what input
//! does and what extra interface is shown. To add a new screen (a shop, a
//! pause menu...), add a variant, an `update_*` method for it, and a case
//! in `draw_interface`.

use std::path::Path;

use macroquad::camera::{set_camera, set_default_camera, Camera2D};
use macroquad::math::Vec2;
use macroquad::time::{get_frame_time, get_time};
use macroquad::window::{clear_background, screen_height, screen_width};

use crate::camera;
use crate::config::{ITEM_SIZE, NPC_RADIUS, SAVE_FILE, VOID_COLOR};
use crate::content::Content;
use crate::dialogue::{ChoiceOutcome, Conversation};
use crate::geometry::Circle;
use crate::ids::ItemId;
use crate::input::{Actions, CONTROLS_HINT, INTERACT_HINT};
use crate::notifications::Notifications;
use crate::npc::{self, Npc};
use crate::player::Player;
use crate::progress::{Effect, Progress};
use crate::save::SaveData;
use crate::ui::{dialogue_box, hud, inventory_panel};

/// Shown as the only choice when a dialogue node has none.
const LEAVE_LABEL: &str = "[Leave]";

enum Mode {
    /// Walking around the world.
    Exploring,
    /// Talking to someone; the world is paused.
    Talking(Conversation),
    /// Looking at the inventory; the world is paused.
    Inventory,
}

pub struct Game {
    content: Content,
    player: Player,
    progress: Progress,
    mode: Mode,
    notifications: Notifications,
}

impl Game {
    pub fn new(content: Content) -> Self {
        let player = Player::new(content.world.player_start);
        Self {
            content,
            player,
            progress: Progress::default(),
            mode: Mode::Exploring,
            notifications: Notifications::default(),
        }
    }

    // ----- Update -------------------------------------------------------

    /// Advances the game by one frame.
    pub fn update(&mut self) {
        let actions = Actions::read();
        let dt = get_frame_time();

        if actions.save {
            self.save();
        }
        if actions.load {
            self.load();
        }

        // Take the mode out so each handler can freely use `self`, then put
        // back whatever mode the handler says comes next.
        let mode = std::mem::replace(&mut self.mode, Mode::Exploring);
        self.mode = match mode {
            Mode::Exploring => self.update_exploring(&actions, dt),
            Mode::Talking(conversation) => self.update_talking(conversation, &actions),
            Mode::Inventory => self.update_inventory(&actions),
        };

        self.notifications.update(dt);
    }

    fn update_exploring(&mut self, actions: &Actions, dt: f32) -> Mode {
        if actions.toggle_inventory {
            return Mode::Inventory;
        }

        let obstacles: Vec<Circle> = self.content.world.npcs.iter().map(Npc::collider).collect();
        let bounds = self.content.world.bounds();
        self.player.update(actions.movement, dt, &obstacles, bounds);
        self.pick_up_touched_items();

        if actions.interact {
            if let Some(conversation) = self.start_conversation() {
                return Mode::Talking(conversation);
            }
        }
        Mode::Exploring
    }

    fn update_talking(&mut self, mut conversation: Conversation, actions: &Actions) -> Mode {
        if actions.cancel {
            return Mode::Exploring;
        }

        let dialogue = &self.content.dialogues[&conversation.dialogue];
        // With zero or one choice, the interact key works too, so the player
        // can click through simple lines without reaching for number keys.
        let single_choice = conversation.visible_choices(dialogue, &self.progress).len() <= 1;
        let picked = actions
            .choice
            .or((actions.interact && single_choice).then_some(0));
        let Some(index) = picked else {
            return Mode::Talking(conversation);
        };

        match conversation.choose(index, dialogue, &mut self.progress) {
            ChoiceOutcome::Invalid => Mode::Talking(conversation),
            ChoiceOutcome::Continued(effects) => {
                self.announce(&effects);
                Mode::Talking(conversation)
            }
            ChoiceOutcome::Ended(effects) => {
                self.announce(&effects);
                Mode::Exploring
            }
        }
    }

    fn update_inventory(&mut self, actions: &Actions) -> Mode {
        if actions.toggle_inventory || actions.cancel {
            Mode::Exploring
        } else {
            Mode::Inventory
        }
    }

    fn pick_up_touched_items(&mut self) {
        let player = self.player.collider();
        for placement in &self.content.world.items {
            if !self.progress.is_collected(&placement.id) && placement.collider().overlaps(&player)
            {
                self.progress.collect(&placement.id, &placement.item);
                let name = self.content.item_name(&placement.item);
                self.notifications.push(format!("Picked up {name}"));
            }
        }
    }

    fn start_conversation(&self) -> Option<Conversation> {
        let npc = npc::nearest_in_reach(&self.content.world.npcs, &self.player.collider())?;
        let dialogue = &self.content.dialogues[&npc.dialogue];
        Conversation::start(&npc.name, &npc.dialogue, dialogue, &self.progress)
    }

    /// Tells the player about effects they should notice (items changing hands).
    fn announce(&mut self, effects: &[Effect]) {
        for effect in effects {
            let message = match effect {
                Effect::GiveItem(item, count) => {
                    format!("Received {}", self.describe(item, *count))
                }
                Effect::TakeItem(item, count) => {
                    format!("Handed over {}", self.describe(item, *count))
                }
                Effect::SetFlag(_) => continue,
            };
            self.notifications.push(message);
        }
    }

    /// "Apple" or "3 x Apple".
    fn describe(&self, item: &ItemId, count: u32) -> String {
        let name = self.content.item_name(item);
        if count == 1 {
            name.to_owned()
        } else {
            format!("{count} x {name}")
        }
    }

    // ----- Saving -------------------------------------------------------

    fn save(&mut self) {
        let data = SaveData::new(self.player.position, self.progress.clone());
        match data.write_to(Path::new(SAVE_FILE)) {
            Ok(()) => self.notifications.push("Game saved"),
            Err(error) => self.notifications.push(format!("Could not save: {error}")),
        }
    }

    fn load(&mut self) {
        match SaveData::read_from(Path::new(SAVE_FILE)) {
            Ok(data) => {
                self.player.position = data.player_position;
                self.progress = data.progress;
                self.mode = Mode::Exploring;
                self.notifications.push("Game loaded");
            }
            Err(error) => self.notifications.push(format!("Could not load: {error}")),
        }
    }

    // ----- Drawing ------------------------------------------------------

    /// Renders the current frame: first the world through the camera,
    /// then the interface on top in screen coordinates.
    pub fn draw(&self) {
        clear_background(VOID_COLOR);

        let screen = Vec2::new(screen_width(), screen_height());
        let view = camera::view_rect(self.player.position, screen, self.content.world.size);
        let camera = camera::camera_for(view);

        set_camera(&camera);
        self.draw_world();
        set_default_camera();
        self.draw_interface(&camera);
    }

    /// Draw order is back to front.
    fn draw_world(&self) {
        let world = &self.content.world;
        world.draw_ground();

        let time = get_time() as f32;
        for placement in &world.items {
            if !self.progress.is_collected(&placement.id) {
                self.content.items[&placement.item].draw(placement.position, ITEM_SIZE, time);
            }
        }
        for npc in &world.npcs {
            npc.draw(self.player.position);
        }
        self.player.draw();
    }

    fn draw_interface(&self, camera: &Camera2D) {
        let npcs = &self.content.world.npcs;
        for npc in npcs {
            let above_head = npc.position - Vec2::new(0.0, NPC_RADIUS + 8.0);
            hud::draw_name(camera.world_to_screen(above_head), &npc.name);
        }

        match &self.mode {
            Mode::Exploring => {
                if let Some(npc) = npc::nearest_in_reach(npcs, &self.player.collider()) {
                    let below_feet = npc.position + Vec2::new(0.0, NPC_RADIUS + 40.0);
                    hud::draw_prompt(camera.world_to_screen(below_feet), INTERACT_HINT, "Talk");
                }
                hud::draw_controls(CONTROLS_HINT);
            }
            Mode::Talking(conversation) => self.draw_conversation(conversation),
            Mode::Inventory => self.draw_inventory(),
        }

        hud::draw_notifications(self.notifications.visible());
    }

    fn draw_conversation(&self, conversation: &Conversation) {
        let dialogue = &self.content.dialogues[&conversation.dialogue];
        let mut choices: Vec<&str> = conversation
            .visible_choices(dialogue, &self.progress)
            .iter()
            .map(|choice| choice.text.as_str())
            .collect();
        if choices.is_empty() {
            choices.push(LEAVE_LABEL);
        }
        let text = &conversation.node(dialogue).text;
        dialogue_box::draw(&conversation.speaker, text, &choices);
    }

    fn draw_inventory(&self) {
        let entries: Vec<inventory_panel::Entry> = self
            .progress
            .inventory
            .iter()
            .filter_map(|(item, count)| {
                let def = self.content.items.get(item)?;
                Some(inventory_panel::Entry {
                    name: &def.name,
                    description: &def.description,
                    count,
                    shape: def.shape,
                    color: def.color.into(),
                })
            })
            .collect();
        inventory_panel::draw(&entries);
    }
}
