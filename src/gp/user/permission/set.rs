// gp/user/permission/set.rs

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

// /gp user permission set
pub fn set_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut set_cmd = CommandNode::literal("set");

    let mut arg1 = CommandNode::argument("node", &ArgumentType::String(StringType::Quotable));
    let arg2 =
        CommandNode::argument("value", &ArgumentType::Bool).execute(SetPermissionCommandHandler {
            plugin_data,
            plugin_config,
        });

    arg1 = arg1.then(arg2);
    set_cmd = set_cmd.then(arg1);

    set_cmd
}

pub struct SetPermissionCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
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
                let plugin_config = self.plugin_config.read().unwrap();
                let brand = plugin_config.color.brand.clone();
                let primary = plugin_config.color.primary.clone();
                let secondary = plugin_config.color.secondary.clone();

                for player in players {
                    let uid = puuid_to_string(player.get_id());
                    if let Some(mut player_data) = self.plugin_data.get_player(&uid) {
                        player.set_permission(&node, value);
                        player_data.set_permission(&node, value);

                        let value_color = match value {
                            true => "a",
                            false => "c",
                        };

                        sender.send_message(parse_message(&format!(
                            "&f[&{brand}GourdPerms&f]&{primary} Set permission &{secondary}{}&{primary} on player &{secondary}{}&{primary} to &{value_color}{}&{primary}.",
                            node,
                            player.get_name(),
                            value
                        )));

                        self.plugin_data
                            .save_player(&uid, &player_data)
                            .expect("failed to save player data");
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
