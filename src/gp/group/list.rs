use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};

use crate::data::{Group, PluginData};

// /gp group list
pub fn list_cmd(plugin_data: Arc<RwLock<PluginData>>) -> CommandNode {
    CommandNode::literal("list").execute(ListGroupsCommandHandler { plugin_data })
}

pub struct ListGroupsCommandHandler {
    plugin_data: Arc<RwLock<PluginData>>,
}

impl CommandHandler for ListGroupsCommandHandler {
    fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let plugin_data = self.plugin_data.write().unwrap();

        let mut msgs: Vec<String> = Vec::new();

        let mut groups = plugin_data
            .groups
            .clone()
            .into_iter()
            .collect::<Vec<(String, Group)>>();
        groups.sort_by_key(|a| a.1.weight);

        for (_, group) in groups {
            msgs.push(format!("{}: {}", group.name, group.weight));
        }

        sender.send_message(TextComponent::text(&msgs.join("\n")));

        Ok(1)
    }
}
