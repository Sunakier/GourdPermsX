// gp/user/prefix/ununset.rs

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

// /gp user prefix unset
pub fn unset_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let unset_cmd = CommandNode::literal("unset").execute(UnsetPrefixCommandHandler {
        plugin_data,
        plugin_config,
    });

    unset_cmd
}

pub struct UnsetPrefixCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for UnsetPrefixCommandHandler {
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
                    if let Some(mut player_data) = self.plugin_data.get_player(&uid) {
                        player_data.unset_prefix();

                        sender.send_message(parse_message(&format!(
                            "&f[&{brand}GourdPerms&f]&{primary} Unset prefix on player &{secondary}{}&{primary}.",
                            player.get_name(),
                        )));

                        self.plugin_data
                            .save_player(&uid, &player_data)
                            .expect("Failed to save player.");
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
