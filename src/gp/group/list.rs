// gp/group/list.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    server::Server,
};
use pumpkin_text_parser::parse_message;

use crate::{config::PluginConfig, data::PluginData};

// /gp group list
pub fn list_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    CommandNode::literal("list").execute(ListGroupsCommandHandler {
        plugin_data,
        plugin_config,
    })
}

pub struct ListGroupsCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for ListGroupsCommandHandler {
    fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let plugin_config = self.plugin_config.read().unwrap();
        let brand = plugin_config.color.brand.clone();
        let primary = plugin_config.color.primary.clone();
        let secondary = plugin_config.color.secondary.clone();

        let mut groups = self.plugin_data.get_all_groups().unwrap_or_default();
        groups.sort_by_key(|a| a.weight);

        let mut message = parse_message(&format!("&f[&{brand}GourdPerms&f]&{primary} All groups:"));

        for group in groups {
            message = message.add_child(parse_message(&format!(
                "\n&{secondary}{}&{primary}: weight of &{secondary}{}",
                group.name, group.weight
            )));
        }

        sender.send_message(message);

        Ok(1)
    }
}
