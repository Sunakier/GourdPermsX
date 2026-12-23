// gp/user/suffix/get.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::Arg,
    commands::CommandHandler,
    server::Server,
};

use crate::{config::PluginConfig, data::PluginData, language::Language, text::parse_message};

// /gp user suffix get
pub fn get_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    CommandNode::literal("get").execute(GetSuffixCommandHandler {
        plugin_data,
        plugin_config,
    })
}

pub struct GetSuffixCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for GetSuffixCommandHandler {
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
                            lang.message("user.suffix.get", &[("player", &player.get_name())]);

                        let suffix = player_data
                            .meta
                            .suffix
                            .as_deref()
                            .map_or_else(|| lang.message("suffix.not_set", &[]), parse_message);
                        sender.send_message(message.add_child(suffix));
                    }
                }

                Ok(1)
            }
            _ => Err(lang.error("error.invalid_arguments")),
        }
    }
}
