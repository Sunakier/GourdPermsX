use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};
use pumpkin_text_parser::parse_message;

use crate::{
    config::PluginConfig,
    data::{Group, PluginData},
};

// /gp group list
pub fn list_cmd(
    plugin_data: Arc<RwLock<PluginData>>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    CommandNode::literal("list").execute(ListGroupsCommandHandler {
        plugin_data,
        plugin_config,
    })
}

pub struct ListGroupsCommandHandler {
    plugin_data: Arc<RwLock<PluginData>>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for ListGroupsCommandHandler {
    fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let plugin_data = self.plugin_data.write().unwrap();
        let plugin_config = self.plugin_config.read().unwrap();
        let brand = plugin_config.color.brand.clone();
        let primary = plugin_config.color.primary.clone();
        let secondary = plugin_config.color.secondary.clone();

        let mut groups = plugin_data
            .groups
            .clone()
            .into_iter()
            .collect::<Vec<(String, Group)>>();
        groups.sort_by_key(|a| a.1.weight);

        let message = parse_message(&format!("&f[&{brand}GourdPerms&f]&{primary} All groups:"));

        for (_, group) in groups {
            message.add_child(parse_message(&format!(
                "\n&{secondary}{}&{primary}: weight of &{secondary}{}",
                group.name, group.weight
            )));
        }

        sender.send_message(message);

        Ok(1)
    }
}
