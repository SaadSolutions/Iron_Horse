//! Short messages that appear on screen for a few seconds
//! ("Picked up Apple", "Game saved", ...).

use crate::config::NOTIFICATION_DURATION;

#[derive(Debug, Default)]
pub struct Notifications {
    messages: Vec<Message>,
}

#[derive(Debug)]
struct Message {
    text: String,
    seconds_left: f32,
}

impl Notifications {
    pub fn push(&mut self, text: impl Into<String>) {
        self.messages.push(Message {
            text: text.into(),
            seconds_left: NOTIFICATION_DURATION,
        });
    }

    /// Ages messages by `dt` seconds and drops expired ones.
    pub fn update(&mut self, dt: f32) {
        for message in &mut self.messages {
            message.seconds_left -= dt;
        }
        self.messages.retain(|message| message.seconds_left > 0.0);
    }

    /// Visible messages, oldest first, with their opacity (fades out at the end).
    pub fn visible(&self) -> impl Iterator<Item = (&str, f32)> {
        self.messages
            .iter()
            .map(|message| (message.text.as_str(), message.seconds_left.min(1.0)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_expire() {
        let mut notifications = Notifications::default();
        notifications.push("hello");
        notifications.update(NOTIFICATION_DURATION / 2.0);
        assert_eq!(notifications.visible().count(), 1);
        notifications.update(NOTIFICATION_DURATION);
        assert_eq!(notifications.visible().count(), 0);
    }
}
