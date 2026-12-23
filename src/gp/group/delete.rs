// gp/group/delete.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::{Player, Server},
};

use crate::{
    config::PluginConfig, data::PluginData, language::Language, utils::update_player_permissions,
};

// /gp group delete
pub fn delete_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut delete_cmd = CommandNode::literal("delete");
    let arg1 = CommandNode::argument("group_name", &ArgumentType::String(StringType::SingleWord))
        .execute(DeleteGroupCommandHandler {
            plugin_data,
            plugin_config,
        });

    delete_cmd = delete_cmd.then(arg1);

    delete_cmd
}

pub struct DeleteGroupCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for DeleteGroupCommandHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.group").await?;
        let group_name_value = args.get_value("group_name");

        match group_name_value {
            Arg::Simple(group_name) => {
                if self
                    .plugin_data
                    .remove_group(&group_name)
                    .expect("failed to remove group")
                {
                    for (uid, mut player) in self
                        .plugin_data
                        .get_all_players()
                        .expect("failed to get players")
                    {
                        if player.groups.remove(&group_name) {
                            self.plugin_data
                                .save_player(&uid, &player)
                                .expect("failed to save player data");
                        }
                    }
                    for mut other_group in self.plugin_data.get_all_groups().unwrap_or_default() {
                        if other_group.name != group_name
                            && other_group
                                .parents
                                .iter()
                                .any(|parent| parent == &group_name)
                        {
                            other_group.parents.retain(|parent| parent != &group_name);
                            self.plugin_data
                                .save_group(&other_group.name, &other_group)
                                .expect("failed to remove deleted group from parent links");
                        }
                    }
                    for mut track in self.plugin_data.get_all_tracks().unwrap_or_default() {
                        if track.groups.iter().any(|entry| entry == &group_name) {
                            track.groups.retain(|entry| entry != &group_name);
                            self.plugin_data
                                .save_track(&track)
                                .expect("failed to remove deleted group from track");
                        }
                    }

                    sender.send_message(lang.message("group.delete", &[("group", &group_name)]));
                } else {
                    sender.send_message(lang.message("group.missing", &[]));
                }

                // update permission for all online players in group
                update_player_permissions(
                    Arc::clone(&self.plugin_data),
                    server.get_all_players().iter().collect::<Vec<&Player>>(),
                )
                .await;

                Ok(1)
            }
            _ => Err(lang.error("error.invalid_arguments")),
        }
    }
}
