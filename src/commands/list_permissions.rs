use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType},
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};

use crate::data::PluginData;

pub fn list_permissions_command(plugin_data: Arc<RwLock<PluginData>>) -> Command {
    let aliases = ["list_permissions".to_string(), "list_perms".to_string()];
    let description = "Lists the permission nodes a player has set on them.";

    let command = Command::new(&aliases, description);
    let arg1 = CommandNode::argument("player", &ArgumentType::Players)
        .execute(ListPermissionsCommandHandler { plugin_data });

    command.then(arg1);

    command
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
