// gp/group/default/set.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType},
    commands::CommandHandler,
    server::{Player, Server},
};

use crate::{
    config::PluginConfig, data::PluginData, language::Language, utils::update_player_permissions,
};

// /gp group default set
pub fn set_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut set_cmd = CommandNode::literal("set");

    let arg1 = CommandNode::argument("default", &ArgumentType::Bool).execute(
        SetGroupDefaultCommandHandler {
            plugin_data,
            plugin_config,
        },
    );

    set_cmd = set_cmd.then(arg1);

    set_cmd
}

pub struct SetGroupDefaultCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for SetGroupDefaultCommandHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.group").await?;
        let group = args.get_value("group_name");
        let default = args.get_value("default");

        match (group, default) {
            (Arg::Simple(group_str), Arg::Bool(default)) => {
                if let Some(mut group) = self.plugin_data.get_group(&group_str) {
                    group.set_default(default);
                    self.plugin_data
                        .save_group(&group_str, &group)
                        .expect("failed to save group.");

                    // update permission for all online players in group
                    update_player_permissions(
                        Arc::clone(&self.plugin_data),
                        server.get_all_players().iter().collect::<Vec<&Player>>(),
                    )
                    .await;

                    let key = if default {
                        "group.default.enabled"
                    } else {
                        "group.default.disabled"
                    };
                    sender.send_message(lang.message(key, &[("group", &group_str)]));

                    Ok(1)
                } else {
                    Err(lang.error("error.invalid_group"))
                }
            }
            _ => Err(lang.error("error.invalid_arguments")),
        }
    }
}
