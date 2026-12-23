use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    TextComponent,
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    player::Player,
    server::Server,
};

use crate::{
    config::PluginConfig, data::PluginData, language::Language, utils::update_player_permissions,
};

pub fn track_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut root = CommandNode::literal("track");
    root = root.then(CommandNode::literal("promote").then(
        CommandNode::argument("track", &ArgumentType::String(StringType::SingleWord)).execute(
            Promote {
                plugin_data: Arc::clone(&plugin_data),
                plugin_config: Arc::clone(&plugin_config),
            },
        ),
    ));
    root = root.then(CommandNode::literal("demote").then(
        CommandNode::argument("track", &ArgumentType::String(StringType::SingleWord)).execute(
            Demote {
                plugin_data,
                plugin_config,
            },
        ),
    ));
    root
}

fn move_on_track(
    data: &PluginData,
    player: &Player,
    track_name: &str,
    direction: i32,
) -> Result<String, String> {
    let Some(track) = data.get_track(track_name) else {
        return Err("Track does not exist.".to_string());
    };
    if track.groups.is_empty() {
        return Err("Track has no groups.".to_string());
    }
    let id = player.get_id().to_string();
    let mut player_data = data.get_or_create_player(&id).map_err(|e| e.to_string())?;
    let current = track
        .groups
        .iter()
        .rposition(|group| player_data.groups.contains(group));
    let index = match (current, direction) {
        (None, 1) => 0,
        (None, -1) => track.groups.len().saturating_sub(1),
        (Some(index), 1) => (index + 1).min(track.groups.len().saturating_sub(1)),
        (Some(index), -1) => index.saturating_sub(1),
        _ => 0,
    };
    for group in &track.groups {
        player_data.groups.remove(group);
    }
    let selected = track.groups[index].clone();
    player_data.groups.insert(selected.clone());
    player_data.primary_group = Some(selected.clone());
    data.save_player(&id, &player_data)
        .map_err(|e| e.to_string())?;
    Ok(selected)
}

struct Promote {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}
impl CommandHandler for Promote {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.track").await?;
        let (Arg::Players(players), Arg::Simple(track)) =
            (args.get_value("players"), args.get_value("track"))
        else {
            return Err(lang.error("error.invalid_arguments"));
        };
        for player in players {
            match move_on_track(&self.plugin_data, &player, &track, 1) {
                Ok(group) => sender.send_message(TextComponent::text(&format!(
                    "Promoted {} to {group}.",
                    player.get_name()
                ))),
                Err(error) => sender.send_message(TextComponent::text(&error)),
            }
        }
        update_player_permissions(
            Arc::clone(&self.plugin_data),
            server.get_all_players().iter().collect(),
        )
        .await;
        Ok(1)
    }
}

struct Demote {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}
impl CommandHandler for Demote {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.track").await?;
        let (Arg::Players(players), Arg::Simple(track)) =
            (args.get_value("players"), args.get_value("track"))
        else {
            return Err(lang.error("error.invalid_arguments"));
        };
        for player in players {
            match move_on_track(&self.plugin_data, &player, &track, -1) {
                Ok(group) => sender.send_message(TextComponent::text(&format!(
                    "Demoted {} to {group}.",
                    player.get_name()
                ))),
                Err(error) => sender.send_message(TextComponent::text(&error)),
            }
        }
        update_player_permissions(
            Arc::clone(&self.plugin_data),
            server.get_all_players().iter().collect(),
        )
        .await;
        Ok(1)
    }
}
