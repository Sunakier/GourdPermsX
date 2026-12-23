// gp/user/permission/check.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::Server,
};

use crate::{config::PluginConfig, language::Language};

// /gp user permission check
pub fn check_cmd(plugin_config: Arc<RwLock<PluginConfig>>) -> CommandNode {
    let mut check_cmd = CommandNode::literal("check");

    let arg1 = CommandNode::argument("node", &ArgumentType::String(StringType::SingleWord))
        .execute(CheckPermissionCommandHandler { plugin_config });

    check_cmd = check_cmd.then(arg1);

    check_cmd
}

pub struct CheckPermissionCommandHandler {
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for CheckPermissionCommandHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.user.permission")
            .await?;
        let players = args.get_value("players");
        let node = args.get_value("node");

        match (players, node) {
            (Arg::Players(players), Arg::Simple(node)) => {
                for player in players {
                    sender.send_message(lang.message(
                        "user.permission.check",
                        &[
                            ("node", &node),
                            ("player", &player.get_name()),
                            (
                                "status",
                                &lang.permission_value(player.has_permission(node.clone()).await),
                            ),
                        ],
                    ));
                }
            }
            _ => return Err(lang.error("error.invalid_arguments")),
        }

        Ok(1)
    }
}
