use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::Arg,
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};

use crate::data::PluginData;

// /gp group permission list
pub fn list_cmd(plugin_data: Arc<RwLock<PluginData>>) -> CommandNode {
    let list_cmd =
        CommandNode::literal("list").execute(ListPermissionsCommandHandler { plugin_data });

    list_cmd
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
        let group_value = args.get_value("group_name");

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
