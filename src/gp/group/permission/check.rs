// gp/group/permission/check.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::Server,
};

use crate::{config::PluginConfig, data::PluginData, language::Language};

// /lp group permission check
pub fn check_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut check_cmd = CommandNode::literal("check");

    let arg1 = CommandNode::argument("node", &ArgumentType::String(StringType::SingleWord))
        .execute(CheckGroupPermissionCommandHandler {
            plugin_data,
            plugin_config,
        });

    check_cmd = check_cmd.then(arg1);

    check_cmd
}

pub struct CheckGroupPermissionCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for CheckGroupPermissionCommandHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.group").await?;
        let group_arg = args.get_value("group_name");
        let node = args.get_value("node");

        match (group_arg, node) {
            (Arg::Simple(group_str), Arg::Simple(node)) => {
                match self.plugin_data.get_group(&group_str) {
                    Some(group) => {
                        let status = lang.permission_status(group.has_permission_set(&node));

                        sender.send_message(lang.message(
                            "group.permission.check",
                            &[("node", &node), ("group", &group_str), ("status", &status)],
                        ));
                    }
                    None => {
                        return Err(lang.error("error.invalid_group"));
                    }
                }
            }
            _ => {
                return Err(lang.error("error.invalid_arguments"));
            }
        }

        Ok(1)
    }
}
