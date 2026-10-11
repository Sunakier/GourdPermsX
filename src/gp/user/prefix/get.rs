// gp/user/prefix/get.rs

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

// /gp user prefix get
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
    fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let players = args.get_value("players");

        match players {
            Arg::Players(players) => {
                let plugin_config = self.plugin_config.read().unwrap();
                let brand = plugin_config.color.brand.clone();
                let primary = plugin_config.color.primary.clone();
                let secondary = plugin_config.color.secondary.clone();

                for player in players {
                    let uid = player.get_id().to_string();
                    if let Some(player_data) = self.plugin_data.get_player(&uid) {
                        let mut message = parse_message(&format!(
                            "&f[&{brand}GourdPerms&f] Group &{secondary}{}&{primary} Prefix: ",
                            player.get_name()
                        ));

                        let prefix = match player_data.meta.prefix {
                            Some(prefix) => prefix,
                            None => "&cPrefix not set.".to_string(),
                        };

                        message = message.add_child(parse_message(&prefix));

                        sender.send_message(message);
                    }
                }

                return Ok(1);
            }
            _ => Err(CommandError::CommandFailed(TextComponent::text(
                "Invalid arguments.",
            ))),
        }
    }
}
