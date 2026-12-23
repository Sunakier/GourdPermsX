// gp/group/permission/list.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::Arg,
    commands::CommandHandler,
    server::Server,
};

use crate::{config::PluginConfig, data::PluginData, language::Language};

// /gp group permission list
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
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.group").await?;
        let group_value = args.get_value("group_name");

        match group_value {
            Arg::Simple(group) => {
                if let Some(group_data) = self.plugin_data.get_group(&group) {
                    let mut message = lang.message("group.permission.list", &[("group", &group)]);

                    for (node, value) in group_data.permissions.iter() {
                        message = message.add_child(lang.message(
                            "permission.entry",
                            &[("node", node), ("value", &lang.permission_value(*value))],
                        ));
                    }
                    for (node, assignment) in group_data.nodes.iter() {
                        message = message.add_child(lang.message(
                            "permission.entry",
                            &[
                                ("node", node),
                                ("value", &lang.permission_value(assignment.value)),
                            ],
                        ));
                    }

                    sender.send_message(message);

                    return Ok(1);
                }

                Err(lang.error("error.invalid_group"))
            }
            _ => Err(lang.error("error.invalid_arguments")),
        }
    }
}
