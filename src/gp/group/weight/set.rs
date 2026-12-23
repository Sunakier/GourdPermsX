// gp/group/weight/set.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, Number},
    commands::CommandHandler,
    server::{Player, Server},
};

use crate::{
    config::PluginConfig, data::PluginData, language::Language, utils::update_player_permissions,
};

// /gp group weight set
pub fn set_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut set_cmd = CommandNode::literal("set");

    let arg1 = CommandNode::argument("weight", &ArgumentType::Integer((Some(0), Some(65535))))
        .execute(SetGroupWeightCommandHandler {
            plugin_data,
            plugin_config,
        });

    set_cmd = set_cmd.then(arg1);

    set_cmd
}

pub struct SetGroupWeightCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for SetGroupWeightCommandHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.group").await?;
        let group = args.get_value("group_name");
        let weight = args.get_value("weight");

        match (group, weight) {
            (Arg::Simple(group_str), Arg::Num(weight)) => {
                if let Ok(weight) = weight {
                    match weight {
                        Number::Int32(num) => {
                            if let Some(mut group) = self.plugin_data.get_group(&group_str) {
                                group.set_weight(num as u16);
                                self.plugin_data
                                    .save_group(&group_str, &group)
                                    .expect("failed to save group.");

                                update_player_permissions(
                                    Arc::clone(&self.plugin_data),
                                    server.get_all_players().iter().collect::<Vec<&Player>>(),
                                )
                                .await;

                                sender.send_message(lang.message(
                                    "group.weight.set",
                                    &[("group", &group_str), ("weight", &num.to_string())],
                                ));

                                Ok(1)
                            } else {
                                Err(lang
                                    .error_with("group.lookup_failed", &[("group", &group_str)]))
                            }
                        }
                        _ => Err(lang.error("group.weight.not_integer")),
                    }
                } else {
                    Err(lang.error("group.weight.out_of_range"))
                }
            }
            _ => Err(lang.error("error.invalid_arguments")),
        }
    }
}
