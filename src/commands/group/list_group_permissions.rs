use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};

use crate::data::PluginData;

pub fn list_group_permissions_command(plugin_data: Arc<RwLock<PluginData>>) -> Command {
    let aliases = [
        "list_group_permissions".to_string(),
        "list_group_perms".to_string(),
    ];
    let description = "Lists the permission nodes a group has set on it.";

    let command =
        Command::new(&aliases, description).execute(ListPermissionsCommandHandler { plugin_data });

    let arg1 = CommandNode::argument("group", &ArgumentType::String(StringType::SingleWord));

    command.then(arg1);

    command
}

pub struct ListPermissionsCommandHandler {
    plugin_data: Arc<RwLock<PluginData>>,
}

impl CommandHandler for ListPermissionsCommandHandler {
    fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let group_value = args.get_value("group");

        match group_value {
            Arg::Simple(group) => {
                let plugin_data = self.plugin_data.read().unwrap();

                if let Some(group_data) = plugin_data.groups.get(&group) {
                    let mut msgs: Vec<String> = Vec::new();

                    for (node, value) in group_data.permissions.iter() {
                        msgs.push(format!("{} - {}", node, value));
                    }

                    sender.send_message(TextComponent::text(&msgs.join("\n")));

                    return Ok(1);
                }

                Err(CommandError::CommandFailed(TextComponent::text(
                    "Invalid group.",
                )))
            }
            _ => Err(CommandError::CommandFailed(TextComponent::text(
                "Invalid arguments.",
            ))),
        }
    }
}
