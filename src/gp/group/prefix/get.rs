// gp/group/prefix/get.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::Arg,
    commands::CommandHandler,
    server::Server,
};

use crate::{config::PluginConfig, data::PluginData, language::Language, text::parse_message};

// /gp group prefix get
pub fn get_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    CommandNode::literal("get").execute(GetPrefixCommandHandler {
        plugin_data,
        plugin_config,
    })
}

pub struct GetPrefixCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for GetPrefixCommandHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.group").await?;
        let group_value = args.get_value("group_name");

        match group_value {
            Arg::Simple(group) => {
                if let Some(group_data) = self.plugin_data.get_group(&group) {
                    let message = lang.message("group.prefix.get", &[("group", &group)]);
                    let prefix = group_data
                        .meta
                        .prefix
                        .as_deref()
                        .map_or_else(|| lang.message("prefix.not_set", &[]), parse_message);
                    sender.send_message(message.add_child(prefix));

                    return Ok(1);
                }

                Err(lang.error("error.invalid_group"))
            }
            _ => Err(lang.error("error.invalid_arguments")),
        }
    }
}
