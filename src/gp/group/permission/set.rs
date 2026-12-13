// gp/group/permission/set.rs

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

// /gp group permission set
pub fn set_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut set_cmd = CommandNode::literal("set");

    let mut arg1 = CommandNode::argument("node", &ArgumentType::String(StringType::Quotable));
    let arg2 = CommandNode::argument("value", &ArgumentType::Bool).execute(
        SetGroupPermissionCommandHandler {
            plugin_data,
            plugin_config,
        },
    );

    arg1 = arg1.then(arg2);
    set_cmd = set_cmd.then(arg1);

    set_cmd
}

pub struct SetGroupPermissionCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for SetGroupPermissionCommandHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        let group = args.get_value("group_name");
        let node = args.get_value("node");
        let value = args.get_value("value");

        match (group, node, value) {
            (Arg::Simple(group_str), Arg::Simple(node), Arg::Bool(value)) => {
                if let Some(mut group) = self.plugin_data.get_group(&group_str) {
                    group.set_permission(&node, value);

                    sender.send_message(lang.message(
                        "group.permission.set",
                        &[
                            ("node", &node),
                            ("group", &group_str),
                            ("value", &lang.permission_value(value)),
                        ],
                    ));

                    self.plugin_data
                        .save_group(&group_str, &group)
                        .expect("failed to save group");

                    // update permission for all online players in group
                    update_player_permissions(
                        Arc::clone(&self.plugin_data),
                        server.get_all_players().iter().collect::<Vec<&Player>>(),
                    );

                    return Ok(1);
                }

                Err(lang.error("error.invalid_group"))
            }
            _ => Err(lang.error("error.invalid_arguments")),
        }
    }
}
