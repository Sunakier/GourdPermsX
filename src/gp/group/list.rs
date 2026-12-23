// gp/group/list.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    server::Server,
};

use crate::{config::PluginConfig, data::PluginData, language::Language};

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
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.group").await?;
        let mut groups = self.plugin_data.get_all_groups().unwrap_or_default();
        groups.sort_by_key(|a| a.weight);

        let mut message = lang.message("group.list", &[]);

        for group in groups {
            message = message.add_child(lang.message(
                "group.list.entry",
                &[
                    ("group", &group.name),
                    ("weight", &group.weight.to_string()),
                ],
            ));
        }

        sender.send_message(message);

        Ok(1)
    }
}
