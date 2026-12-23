// gp/user/prefix/get.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::Arg,
    commands::CommandHandler,
    server::Server,
};

use crate::{config::PluginConfig, data::PluginData, language::Language, text::parse_message};

// /gp user prefix get
pub fn get_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    CommandNode::literal("get").execute(GetPrefixCommandHandler {
        plugin_data,
        plugin_config,
    })
}

pub struct GetPrefixCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for GetPrefixCommandHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.user.meta").await?;
        let players = args.get_value("players");

        match players {
            Arg::Players(players) => {
                for player in players {
                    let uid = player.get_id().to_string();
                    if let Some(player_data) = self.plugin_data.get_player(&uid) {
                        let message =
                            lang.message("user.prefix.get", &[("player", &player.get_name())]);

                        let prefix = player_data
                            .meta
                            .prefix
                            .as_deref()
                            .map_or_else(|| lang.message("prefix.not_set", &[]), parse_message);
                        sender.send_message(message.add_child(prefix));
                    }
                }

                Ok(1)
            }
            _ => Err(lang.error("error.invalid_arguments")),
        }
    }
}
