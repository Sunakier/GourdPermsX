// gp/user/permission/unset.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};
use pumpkin_text_parser::parse_message;

use crate::{config::PluginConfig, data::PluginData, utils::puuid_to_string};

// /gp user permission unset
pub fn unset_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut unset_cmd = CommandNode::literal("unset");
    let arg1 = CommandNode::argument("node", &ArgumentType::String(StringType::Quotable)).execute(
        UnsetPermissionCommandHandler {
            plugin_data,
            plugin_config,
        },
    );

    unset_cmd = unset_cmd.then(arg1);

    unset_cmd
}

pub struct UnsetPermissionCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for UnsetPermissionCommandHandler {
    fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let players = args.get_value("players");
        let node = args.get_value("node");

        match (players, node) {
            (Arg::Players(players), Arg::Simple(node)) => {
                let plugin_config = self.plugin_config.read().unwrap();
                let brand = plugin_config.color.brand.clone();
                let primary = plugin_config.color.primary.clone();
                let secondary = plugin_config.color.secondary.clone();

                for player in players {
                    let uid = puuid_to_string(player.get_id());
                    if let Some(mut player_data) = self.plugin_data.get_player(&uid) {
                        player.unset_permission(&node);
                        player_data.unset_permission(&node);
                        sender.send_message(parse_message(&format!(
                            "&f[&{brand}GourdPerms&f]&{primary} Unset permission &{secondary}{}&{primary} on player &{secondary}{}&{primary}.",
                            node,
                            player.get_name(),
                        )));

                        self.plugin_data
                            .save_player(&uid, &player_data)
                            .expect("failed to save player data");
                    } else {
                        return Err(CommandError::CommandFailed(TextComponent::text(
                            "Failed to unset permission.",
                        )));
                    }
                }

                Ok(1)
            }
            _ => Err(CommandError::CommandFailed(TextComponent::text(
                "Invalid arguments.",
            ))),
        }
    }
}
