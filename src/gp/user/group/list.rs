// gp/user/group/list.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::Arg,
    commands::CommandHandler,
    server::Server,
};

use crate::{config::PluginConfig, data::PluginData, language::Language};

// /gp user group list
pub fn list_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    CommandNode::literal("list").execute(PlayerGroupListCommandHandler {
        plugin_data,
        plugin_config,
    })
}

pub struct PlayerGroupListCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for PlayerGroupListCommandHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.user.group").await?;
        let players_value = args.get_value("players");

        match players_value {
            Arg::Players(players) => {
                if players.is_empty() {
                    return Err(lang.error("user.data_failed"));
                }
                if players.len() > 1 {
                    return Err(lang.error("user.group.single_player"));
                }

                if let Some(player_data) = self
                    .plugin_data
                    .get_player(&players[0].get_id().to_string())
                {
                    let mut message =
                        lang.message("user.group.list", &[("player", &players[0].get_name())]);

                    for group in player_data
                        .groups
                        .iter()
                        .map(|v| self.plugin_data.get_group(v).expect("could not find group"))
                    {
                        message = message
                            .add_child(lang.message("user.group.entry", &[("group", &group.name)]));
                    }

                    sender.send_message(message);

                    return Ok(1);
                }

                Err(lang.error("user.data_failed"))
            }
            _ => Err(lang.error("error.invalid_arguments")),
        }
    }
}
