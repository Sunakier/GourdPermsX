use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};

use crate::data::PluginData;

// /gp user group remove
pub fn remove_cmd(plugin_data: Arc<RwLock<PluginData>>) -> CommandNode {
    let remove_cmd = CommandNode::literal("remove");
    let arg1 = CommandNode::argument("group", &ArgumentType::String(StringType::SingleWord))
        .execute(RemoveFromGroupCommandHandler { plugin_data });

    remove_cmd.then(arg1);

    remove_cmd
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
