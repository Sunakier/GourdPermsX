// gp/user/permission/set.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::Server,
};

use crate::{config::PluginConfig, data::PluginData, language::Language};

// /gp user permission set
pub fn set_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut set_cmd = CommandNode::literal("set");

    let mut arg1 = CommandNode::argument("node", &ArgumentType::String(StringType::Quotable));
    let arg2 =
        CommandNode::argument("value", &ArgumentType::Bool).execute(SetPermissionCommandHandler {
            plugin_data,
            plugin_config,
        });

    arg1 = arg1.then(arg2);
    set_cmd = set_cmd.then(arg1);

    set_cmd
}

pub struct SetPermissionCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for SetPermissionCommandHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        let players = args.get_value("players");
        let node = args.get_value("node");
        let value = args.get_value("value");

        match (players, node, value) {
            (Arg::Players(players), Arg::Simple(node), Arg::Bool(value)) => {
                for player in players {
                    let uid = player.get_id().to_string();
                    if let Some(mut player_data) = self.plugin_data.get_player(&uid) {
                        player.set_permission(&node, value);
                        player_data.set_permission(&node, value);

                        sender.send_message(lang.message(
                            "user.permission.set",
                            &[
                                ("node", &node),
                                ("player", &player.get_name()),
                                ("value", &lang.permission_value(value)),
                            ],
                        ));

                        self.plugin_data
                            .save_player(&uid, &player_data)
                            .expect("failed to save player data");
                    } else {
                        return Err(lang.error_with(
                            "user.permission.set_failed",
                            &[("player", &player.get_name())],
                        ));
                    }
                }

                Ok(1)
            }
            _ => Err(lang.error("error.invalid_arguments")),
        }
    }
}
