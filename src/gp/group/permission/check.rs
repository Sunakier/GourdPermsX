use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};
use pumpkin_text_parser::parse_message;

use crate::{config::PluginConfig, data::PluginData};

// /lp group permission check
pub fn check_cmd(
    plugin_data: Arc<RwLock<PluginData>>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let check_cmd = CommandNode::literal("check");

    let arg1 = CommandNode::argument("node", &ArgumentType::String(StringType::Quotable)).execute(
        CheckGroupPermissionCommandHandler {
            plugin_data,
            plugin_config,
        },
    );

    check_cmd.then(arg1);

    check_cmd
}

pub struct CheckGroupPermissionCommandHandler {
    plugin_data: Arc<RwLock<PluginData>>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for CheckGroupPermissionCommandHandler {
    fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let group_arg = args.get_value("group_name");
        let node = args.get_value("node");

        match (group_arg, node) {
            (Arg::Simple(group_str), Arg::Simple(node)) => {
                let plugin_data = self.plugin_data.read().unwrap();
                let plugin_config = self.plugin_config.read().unwrap();
                let brand = plugin_config.color.brand.clone();
                let primary = plugin_config.color.primary.clone();
                let secondary = plugin_config.color.secondary.clone();

                match plugin_data.groups.get(&group_str) {
                    Some(group) => {
                        let result = match group.has_permission_set(&node) {
                            Some(true) => "set to &atrue",
                            Some(false) => "set to &cfalse",
                            None => "&7not set",
                        };

                        sender.send_message(parse_message(&format!(
                            "&f[&{brand}GourdPerms&f]&{primary} Permission &{secondary}{}&{primary} on group &{secondary}{}&{primary} is {}&{primary}.",
                            node, group_str, result
                        )));
                    }
                    None => {
                        return Err(CommandError::CommandFailed(TextComponent::text(
                            "Invalid group.",
                        )));
                    }
                }
            }
            _ => {
                return Err(CommandError::CommandFailed(TextComponent::text(
                    "Invalid arguments.",
                )));
            }
        }

        Ok(1)
    }
}
