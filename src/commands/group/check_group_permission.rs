use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};

use crate::data::PluginData;

pub fn check_group_permission_command(plugin_data: Arc<RwLock<PluginData>>) -> Command {
    let aliases = [
        "check_group_permission".to_string(),
        "check_group_perm".to_string(),
    ];
    let description = "Check the value of a group's permission node.";

    let command = Command::new(&aliases, description)
        .execute(CheckGroupPermissionCommandHandler { plugin_data });

    let arg1 = CommandNode::argument("group", &ArgumentType::String(StringType::SingleWord));
    let arg2 = CommandNode::argument("node", &ArgumentType::String(StringType::Quotable));

    arg1.then(arg2);
    command.then(arg1);

    command
}

pub struct CheckGroupPermissionCommandHandler {
    plugin_data: Arc<RwLock<PluginData>>,
}

impl CommandHandler for CheckGroupPermissionCommandHandler {
    fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let group_arg = args.get_value("group");
        let node = args.get_value("node");

        match (group_arg, node) {
            (Arg::Simple(group_str), Arg::Simple(node)) => {
                let plugin_data = self.plugin_data.read().unwrap();

                match plugin_data.groups.get(&group_str) {
                    Some(group) => {
                        let result = match group.has_permission_set(&node) {
                            Some(true) => "set to true",
                            Some(false) => "set to false",
                            None => "not set",
                        };

                        sender.send_message(TextComponent::text(&format!(
                            "Permission \"{}\" on group \"{}\" is {}.",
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
