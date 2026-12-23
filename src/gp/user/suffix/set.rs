// gp/user/suffix/set.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::Server,
};

use crate::{config::PluginConfig, data::PluginData, language::Language};

// /gp user suffix set
pub fn set_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut set_cmd = CommandNode::literal("set");

    let arg1 = CommandNode::argument("suffix", &ArgumentType::String(StringType::Quotable))
        .execute(SetSuffixCommandHandler {
            plugin_data,
            plugin_config,
        });

    set_cmd = set_cmd.then(arg1);

    set_cmd
}

pub struct SetSuffixCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for SetSuffixCommandHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.user.meta").await?;
        let players = args.get_value("players");
        let suffix = args.get_value("suffix");

        match (players, suffix) {
            (Arg::Players(players), Arg::Simple(suffix)) => {
                for player in players {
                    let uid = player.get_id().to_string();
                    if let Some(mut player_data) = self.plugin_data.get_player(&uid) {
                        player_data.set_suffix(&suffix);

                        sender.send_message(lang.message(
                            "user.suffix.set",
                            &[("player", &player.get_name()), ("suffix", &suffix)],
                        ));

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
