// gp/user/permission/list.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::Arg,
    commands::CommandHandler,
    server::Server,
};

use crate::{config::PluginConfig, data::PluginData, language::Language};

// /gp user permission list
pub fn list_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    CommandNode::literal("list").execute(ListPermissionsCommandHandler {
        plugin_data,
        plugin_config,
    })
}

pub struct ListPermissionsCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for ListPermissionsCommandHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        let players_value = args.get_value("players");

        match players_value {
            Arg::Players(players) => {
                if players.len() > 1 {
                    return Err(lang.error("user.permission.single_player"));
                }

                if let Some(player_data) = self
                    .plugin_data
                    .get_player(&players[0].get_id().to_string())
                {
                    let mut message = lang.message(
                        "user.permission.list",
                        &[("player", &players[0].get_name())],
                    );

                    for (node, value) in player_data.permissions.iter() {
                        message = message.add_child(lang.message(
                            "permission.entry",
                            &[("node", node), ("value", &lang.permission_value(*value))],
                        ));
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
