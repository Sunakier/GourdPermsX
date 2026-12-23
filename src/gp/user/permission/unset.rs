// gp/user/permission/unset.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::Server,
};

use crate::{config::PluginConfig, data::PluginData, language::Language};

// /gp user permission unset
pub fn unset_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut unset_cmd = CommandNode::literal("unset");
    let arg1 = CommandNode::argument("node", &ArgumentType::String(StringType::SingleWord))
        .execute(UnsetPermissionCommandHandler {
            plugin_data,
            plugin_config,
        });

    unset_cmd = unset_cmd.then(arg1);

    unset_cmd
}

pub struct UnsetPermissionCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for UnsetPermissionCommandHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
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
                    let uid = player.get_id().to_string();
                    if let Some(mut player_data) = self.plugin_data.get_player(&uid) {
                        player.unset_permission(&node);
                        player_data.unset_permission(&node);
                        sender.send_message(lang.message(
                            "user.permission.unset",
                            &[("node", &node), ("player", &player.get_name())],
                        ));

                        self.plugin_data
                            .save_player(&uid, &player_data)
                            .expect("failed to save player data");

                        crate::utils::update_player_permissions(
                            Arc::clone(&self.plugin_data),
                            server.get_all_players().iter().collect(),
                        )
                        .await;
                    } else {
                        return Err(lang.error("user.permission.unset_failed"));
                    }
                }

                Ok(1)
            }
            _ => Err(lang.error("error.invalid_arguments")),
        }
    }
}
