use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};

use crate::data::PluginData;

pub fn remove_from_group_command(plugin_data: Arc<RwLock<PluginData>>) -> Command {
    let aliases = ["remove_from_group".to_string()];
    let description = "Removes a group from a player.";

    let command =
        Command::new(&aliases, description).execute(RemoveFromGroupCommandHandler { plugin_data });

    let arg1 = CommandNode::argument("players", &ArgumentType::Players);
    let arg2 = CommandNode::argument("group", &ArgumentType::String(StringType::SingleWord));

    arg1.then(arg2);
    command.then(arg1);

    command
}

pub struct RemoveFromGroupCommandHandler {
    plugin_data: Arc<RwLock<PluginData>>,
}

impl CommandHandler for RemoveFromGroupCommandHandler {
    fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let players_value = args.get_value("players");
        let group_value = args.get_value("group");

        match (players_value, group_value) {
            (Arg::Players(players), Arg::Simple(group_str)) => {
                let mut plugin_data = self.plugin_data.write().unwrap();

                if let Some(group) = plugin_data.groups.get(&group_str).cloned() {
                    for player in players {
                        if let Some(player_data) = plugin_data.players.get_mut(&player.get_id()) {
                            player_data.remove_from_group(&group);
                            sender.send_message(TextComponent::text(&format!(
                                "Successfully removed {} from group \"{}\".",
                                player.get_name(),
                                group_str
                            )));
                            plugin_data.save();
                        }
                    }

                    return Ok(1);
                }

                Err(CommandError::CommandFailed(TextComponent::text(
                    "Command failed. (Invalid group?)",
                )))
            }
            _ => Err(CommandError::CommandFailed(TextComponent::text(
                "Invalid arguments.",
            ))),
        }
    }
}
