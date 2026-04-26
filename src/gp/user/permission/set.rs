use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::Server,
    text::TextComponent,
};

use crate::data::PluginData;

// /gp user permission set
pub fn set_cmd(plugin_data: Arc<RwLock<PluginData>>) -> CommandNode {
    let set_cmd = CommandNode::literal("set");

    let arg1 = CommandNode::argument("node", &ArgumentType::String(StringType::Quotable));
    let arg2 = CommandNode::argument("value", &ArgumentType::Bool)
        .execute(SetPermissionCommandHandler { plugin_data });

    arg1.then(arg2);
    set_cmd.then(arg1);

    set_cmd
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
                let mut plugin_data = self.plugin_data.write().unwrap();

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
