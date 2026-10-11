// gp/user/prefix/set.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};
use pumpkin_text_parser::parse_message;

use crate::{config::PluginConfig, data::PluginData};

// /gp user prefix set
pub fn set_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut set_cmd = CommandNode::literal("set");

    let arg1 = CommandNode::argument("prefix", &ArgumentType::String(StringType::Quotable))
        .execute(SetPrefixCommandHandler {
            plugin_data,
            plugin_config,
        });

    set_cmd = set_cmd.then(arg1);

    set_cmd
}

pub struct SetPrefixCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for SetPrefixCommandHandler {
    fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let players = args.get_value("players");
        let prefix = args.get_value("prefix");

        match (players, prefix) {
            (Arg::Players(players), Arg::Simple(prefix)) => {
                let plugin_config = self.plugin_config.read().unwrap();
                let brand = plugin_config.color.brand.clone();
                let primary = plugin_config.color.primary.clone();
                let secondary = plugin_config.color.secondary.clone();

                for player in players {
                    let uid = player.get_id().to_string();
                    if let Some(mut player_data) = self.plugin_data.get_player(&uid) {
                        player_data.set_prefix(&prefix);

                        sender.send_message(parse_message(&format!(
                            "&f[&{brand}GourdPerms&f]&{primary} Set prefix on player &{secondary}{}&{primary} to {}&{primary}.",
                            player.get_name(), prefix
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
