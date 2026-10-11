use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    EventHandler, Server,
    events::{EventData, PlayerChatEvent},
    permission::PermissionLevel,
    text::TextComponent,
};
use pumpkin_text_parser::parse_message;

use crate::{config::PluginConfig, data::PluginData, utils::resolve_meta};

pub struct PlayerChatHandler {
    pub plugin_config: Arc<RwLock<PluginConfig>>,
    pub plugin_data: Arc<PluginData>,
}

impl EventHandler<PlayerChatEvent> for PlayerChatHandler {
    fn handle(
        &self,
        server: Server,
        mut event: EventData<PlayerChatEvent>,
    ) -> EventData<PlayerChatEvent> {
        let plugin_config = self.plugin_config.read().unwrap();

        if plugin_config.chat.handle_chat_formatting {
            // don't send default message format
            event.cancelled = true;

            let id = event.player.get_id().to_string();
            let player_data = self.plugin_data.get_player(&id).unwrap_or_default();
            let resolved = resolve_meta(&self.plugin_data, &player_data);

            let prefix = resolved.prefix.unwrap_or_default();
            let suffix = resolved.suffix.unwrap_or_default();

            let template = plugin_config
                .chat
                .message_template
                .replace("%PREFIX%", &prefix)
                .replace("%SUFFIX%", &suffix)
                .replace("%USER%", &event.player.get_name());

            // split around %MSG% so the message isn't always parsed
            let (head, tail) = template
                .split_once("%MSG%")
                .unwrap_or((template.as_str(), ""));

            let can_format = event.player.has_permission("GourdPerms:chat_formatting")
                || event.player.get_permission_level() == PermissionLevel::Four;

            let build_message = || {
                // only format %MSG% if player has permission.
                let msg = if can_format {
                    parse_message(&event.message)
                } else {
                    TextComponent::text(&event.message)
                };

                parse_message(head)
                    .add_child(msg)
                    .add_child(parse_message(tail))
            };

            for server_player in server.get_all_players() {
                server_player.send_system_message(build_message(), false);
            }
        }

        event
    }
}
