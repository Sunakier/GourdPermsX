// gp/user/group/remove.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    player::Player,
    server::Server,
};

use crate::{
    config::PluginConfig, data::PluginData, language::Language, utils::update_player_permissions,
};

// /gp user group remove
pub fn remove_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut remove_cmd = CommandNode::literal("remove");
    let arg1 = CommandNode::argument("group", &ArgumentType::String(StringType::SingleWord))
        .execute(RemoveFromGroupCommandHandler {
            plugin_data,
            plugin_config,
        });

    remove_cmd = remove_cmd.then(arg1);

    remove_cmd
}

pub struct RemoveFromGroupCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for RemoveFromGroupCommandHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.user.group").await?;
        let players_value = args.get_value("players");
        let group_value = args.get_value("group");

        match (players_value, group_value) {
            (Arg::Players(players), Arg::Simple(group_str)) => {
                if let Some(group) = self.plugin_data.get_group(&group_str) {
                    for player in players {
                        let uid = player.get_id().to_string();
                        if let Some(mut player_data) = self.plugin_data.get_player(&uid) {
                            player_data.remove_from_group(&group);

                            sender.send_message(lang.message(
                                "user.group.remove",
                                &[("player", &player.get_name()), ("group", &group_str)],
                            ));

                            self.plugin_data
                                .save_player(&uid, &player_data)
                                .expect("failed to save player data");

                            update_player_permissions(
                                Arc::clone(&self.plugin_data),
                                server.get_all_players().iter().collect::<Vec<&Player>>(),
                            )
                            .await;
                        }
                    }

                    return Ok(1);
                }

                Err(lang.error("user.group.invalid"))
            }
            _ => Err(lang.error("error.invalid_arguments")),
        }
    }
}
