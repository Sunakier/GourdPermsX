// gp/group/suffix/get.rs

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

// /gp group suffix get
pub fn get_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    CommandNode::literal("get").execute(GetSuffixCommandHandler {
        plugin_data,
        plugin_config,
    })
}

pub struct GetSuffixCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for GetSuffixCommandHandler {
    fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let group_value = args.get_value("group_name");

        match group_value {
            Arg::Simple(group) => {
                let plugin_config = self.plugin_config.read().unwrap();
                let brand = plugin_config.color.brand.clone();
                let primary = plugin_config.color.primary.clone();
                let secondary = plugin_config.color.secondary.clone();

                if let Some(group_data) = self.plugin_data.get_group(&group) {
                    let mut message = parse_message(&format!(
                        "&f[&{brand}GourdPerms&f] Group &{secondary}{}&{primary} Suffix: ",
                        group
                    ));

                    let suffix = match group_data.meta.suffix {
                        Some(suffix) => suffix,
                        None => "&cSuffix not set.".to_string(),
                    };

                    message = message.add_child(parse_message(&suffix));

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
