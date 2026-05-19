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

// /gp user group remove
pub fn remove_cmd(
    plugin_data: Arc<RwLock<PluginData>>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let remove_cmd = CommandNode::literal("remove");
    let arg1 = CommandNode::argument("group", &ArgumentType::String(StringType::SingleWord))
        .execute(RemoveFromGroupCommandHandler {
            plugin_data,
            plugin_config,
        });

    remove_cmd.then(arg1);

    remove_cmd
}

pub struct RemoveFromGroupCommandHandler {
    plugin_data: Arc<RwLock<PluginData>>,
    plugin_config: Arc<RwLock<PluginConfig>>,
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
                let plugin_config = self.plugin_config.read().unwrap();
                let brand = plugin_config.color.brand.clone();
                let primary = plugin_config.color.primary.clone();
                let secondary = plugin_config.color.secondary.clone();

                if let Some(group) = plugin_data.groups.get(&group_str).cloned() {
                    for player in players {
                        if let Some(player_data) = plugin_data
                            .players
                            .get_mut(&puuid_to_string(player.get_id()))
                        {
                            player_data.remove_from_group(&group);
                            sender.send_message(parse_message(&format!(
                                "&f[&{brand}GourdPerms&f]&{primary} Successfully removed &{secondary}{}&{primary} from group &{secondary}{}&{primary}.",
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
