// gp/user/suffix/ununset.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::Arg,
    commands::CommandHandler,
    server::Server,
};

use crate::{config::PluginConfig, data::PluginData, language::Language};

// /gp user suffix unset
pub fn unset_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    CommandNode::literal("unset").execute(UnsetSuffixCommandHandler {
        plugin_data,
        plugin_config,
    })
}

pub struct UnsetSuffixCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for UnsetSuffixCommandHandler {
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
                    if let Some(mut player_data) = self.plugin_data.get_player(&uid) {
                        player_data.unset_suffix();

                        sender.send_message(
                            lang.message("user.suffix.unset", &[("player", &player.get_name())]),
                        );

                        self.plugin_data
                            .save_player(&uid, &player_data)
                            .expect("Failed to save player.");
                    }
                }

                Ok(1)
            }
            _ => Err(lang.error("error.invalid_arguments")),
        }
    }
}
