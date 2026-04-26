use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};
use tracing::info;

use crate::data::PluginData;

pub fn set_permission_command(plugin_data: Arc<RwLock<PluginData>>) -> Command {
    let aliases = ["set_permission".to_string(), "set_perm".to_string()];
    let description = "Sets a permission node's value on a player.";

    let command = Command::new(&aliases, description);

    let arg1 = CommandNode::argument("players", &ArgumentType::Players);
    let arg2 = CommandNode::argument("node", &ArgumentType::String(StringType::Quotable));
    let arg3 = CommandNode::argument("value", &ArgumentType::Bool)
        .execute(SetPermissionCommandHandler { plugin_data });

    arg2.then(arg3);
    arg1.then(arg2);
    command.then(arg1);

    command
}

pub struct SetPermissionCommandHandler {
    plugin_data: Arc<RwLock<PluginData>>,
}

impl CommandHandler for SetPermissionCommandHandler {
    fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let players = args.get_value("players");
        let node = args.get_value("node");
        let value = args.get_value("value");

        match (players, node, value) {
            (Arg::Players(players), Arg::Simple(node), Arg::Bool(value)) => {
                //let mut plugin_data = self.plugin_data.write().unwrap();
                let mut plugin_data = PluginData::new();
                plugin_data.read_and_update();

                //info!("{:?}", self.plugin_data.write());

                for player in players {
                    if let Some(player_data) = plugin_data.players.get_mut(&player.get_id()) {
                        player.set_permission(&node, value);
                        player_data.set_permission(&node, value);
                        sender.send_message(TextComponent::text(&format!(
                            "Set permission \"{}\" on player \"{}\" to {}.",
                            node,
                            player.get_name(),
                            value
                        )));

                        plugin_data.save();
                    } else {
                        return Err(CommandError::CommandFailed(TextComponent::text(&format!(
                            "Failed to set permission for: {}",
                            player.get_name()
                        ))));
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
