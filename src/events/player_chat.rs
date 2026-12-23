use std::sync::{Arc, RwLock};

use crate::text::parse_message;
use pumpkin_plugin_api::{
    EventHandler, Server,
    events::{EventRef, PlayerChatEvent},
    ipc,
    permission::PermissionLevel,
    text::TextComponent,
};
use tracing::error;

use crate::{config::PluginConfig, data::PluginData, utils::resolve_meta};

pub struct PlayerChatHandler {
    pub plugin_config: Arc<RwLock<PluginConfig>>,
    pub plugin_data: Arc<PluginData>,
}

impl EventHandler<PlayerChatEvent> for PlayerChatHandler {
    async fn handle(&self, server: Server, event_ref: EventRef<'_, PlayerChatEvent>) {
        let template = {
            let config = self.plugin_config.read().unwrap();
            if !config.chat.handle_chat_formatting {
                return;
            }
            config.chat.message_template.clone()
        };
        let Ok(mut event) = event_ref.get() else {
            error!("Could not read the player chat event");
            return;
        };
        let id = event.player.get_id().to_string();
        let player_data = self.plugin_data.get_player(&id).unwrap_or_default();
        let resolved = resolve_meta(&self.plugin_data, &player_data);

        let prefix = resolved.prefix.unwrap_or_default();
        let suffix = resolved.suffix.unwrap_or_default();

        let uses_faction = template.contains("%FACTION%");

        let faction_name = if uses_faction {
            if let Ok(resp) =
                ipc::send_ipc_message("Factions".into(), format!("get_faction^{id}").into_bytes())
                    .await
            {
                match resp {
                    Ok(name) => String::from_utf8(name).unwrap_or_else(|_| "".to_string()),
                    Err(err) => {
                        error!("Error sending IPC message to Factions: {:?}", err);
                        String::new()
                    }
                }
            } else {
                String::new()
            }
        } else {
            String::new()
        };

        let template = template
            .replace("%PREFIX%", &prefix)
            .replace("%SUFFIX%", &suffix)
            .replace("%USER%", &event.player.get_name())
            .replace("%FACTION%", &faction_name);

        // split around %MSG% so the message isn't always parsed
        let (head, tail) = template
            .split_once("%MSG%")
            .unwrap_or((template.as_str(), ""));

        let can_format = event
            .player
            .has_permission("GourdPermsX:chat_formatting".into())
            .await
            || event
                .player
                .has_permission("GourdPerms:chat_formatting".into())
                .await
            || event.player.get_permission_level() == PermissionLevel::Four;

        let message = event.message.clone();
        event.cancelled = true;
        if let Err(err) = event_ref.set(event) {
            error!("Could not cancel the default chat message: {err}");
            return;
        }
        let build_message = || {
            // only format %MSG% if player has permission.
            let msg = if can_format {
                parse_message(&message)
            } else {
                TextComponent::text(&message)
            };

            parse_message(head)
                .add_child(msg)
                .add_child(parse_message(tail))
        };

        for server_player in server.get_all_players() {
            server_player.send_system_message(build_message(), false);
        }
    }
}
