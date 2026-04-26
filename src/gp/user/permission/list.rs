use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::Arg,
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};

use crate::data::PluginData;

// /gp user permission list
pub fn list_cmd(plugin_data: Arc<RwLock<PluginData>>) -> CommandNode {
    let list_cmd =
        CommandNode::literal("list").execute(ListPermissionsCommandHandler { plugin_data });

    list_cmd
}

pub struct ListPermissionsCommandHandler {
    plugin_data: Arc<RwLock<PluginData>>,
}

impl CommandHandler for ListPermissionsCommandHandler {
    fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let players_value = args.get_value("player");

        match players_value {
            Arg::Players(players) => {
                if players.len() > 1 {
                    return Err(CommandError::CommandFailed(TextComponent::text(
                        "You can only list permissions for one player.",
                    )));
                }

                let plugin_data = self.plugin_data.read().unwrap();

                if let Some(player_data) = plugin_data.players.get(&players[0].get_id()) {
                    let mut msgs: Vec<String> = Vec::new();

                    for (node, value) in player_data.permissions.iter() {
                        msgs.push(format!("{} - {}", node, value));
                    }

                    sender.send_message(TextComponent::text(&msgs.join("\n")));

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
