use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::Arg,
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};
use pumpkin_text_parser::parse_message;

use crate::{config::PluginConfig, data::PluginData, utils::puuid_to_string};

// /gp user group list
pub fn list_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let list_cmd = CommandNode::literal("list").execute(PlayerGroupListCommandHandler {
        plugin_data,
        plugin_config,
    });

    list_cmd
}

pub struct PlayerGroupListCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for PlayerGroupListCommandHandler {
    fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let players_value = args.get_value("players");

        match players_value {
            Arg::Players(players) => {
                if players.len() > 1 {
                    return Err(CommandError::CommandFailed(TextComponent::text(
                        "You can only list permissions for one player.",
                    )));
                }

                let plugin_config = self.plugin_config.read().unwrap();
                let brand = plugin_config.color.brand.clone();
                let primary = plugin_config.color.primary.clone();
                let secondary = plugin_config.color.secondary.clone();

                if let Some(player_data) = self
                    .plugin_data
                    .get_player(&puuid_to_string(players[0].get_id()))
                {
                    let message = parse_message(&format!(
                        "&f[&{brand}GourdPerms&f] &{secondary}{}'s&{primary} Groups:",
                        players[0].get_name()
                    ));

                    for group in player_data.groups.iter().map(|v| {
                        self.plugin_data
                            .get_group(v)
                            .expect(&format!("could not find group with name {v}"))
                    }) {
                        message.add_child(parse_message(&format!(
                            "\n&{primary} • &{secondary}{}",
                            group.name
                        )));
                    }

                    sender.send_message(message);

                    return Ok(1);
                }

                Err(CommandError::CommandFailed(TextComponent::text(
                    "Failed to get player data.",
                )))
            }
            _ => Err(CommandError::CommandFailed(TextComponent::text(
                "Invalid arguments.",
            ))),
        }
    }
}
