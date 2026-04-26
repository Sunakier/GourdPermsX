use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::Arg,
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};
use pumpkin_text_parser::parse_message;

use crate::{config::PluginConfig, data::PluginData};

// /gp group permission list
pub fn list_cmd(
    plugin_data: Arc<RwLock<PluginData>>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let list_cmd = CommandNode::literal("list").execute(ListPermissionsCommandHandler {
        plugin_data,
        plugin_config,
    });

    list_cmd
}

pub struct ListPermissionsCommandHandler {
    plugin_data: Arc<RwLock<PluginData>>,
    plugin_config: Arc<RwLock<PluginConfig>>,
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
                let plugin_config = self.plugin_config.read().unwrap();
                let brand = plugin_config.color.brand.clone();
                let primary = plugin_config.color.primary.clone();
                let secondary = plugin_config.color.secondary.clone();

                if let Some(group_data) = plugin_data.groups.get(&group) {
                    let message = parse_message(&format!(
                        "&f[&{brand}GourdPerms&f] Group &{secondary}{}&{primary} Permissions:",
                        group
                    ));

                    for (node, value) in group_data.permissions.iter() {
                        let value_color = match value {
                            true => "a",
                            false => "c",
                        };

                        message.add_child(parse_message(&format!(
                            "\n&{secondary}{}&{primary}: &{value_color}{}",
                            node, value
                        )));
                    }

                    sender.send_message(message);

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
