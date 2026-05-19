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

// /gp group permission unset
pub fn unset_cmd(
    plugin_data: Arc<RwLock<PluginData>>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let unset_cmd = CommandNode::literal("unset");

    let arg1 = CommandNode::argument("node", &ArgumentType::String(StringType::Quotable)).execute(
        UnsetGroupPermissionCommandHandler {
            plugin_data,
            plugin_config,
        },
    );

    unset_cmd.then(arg1);

    unset_cmd
}

pub struct UnsetGroupPermissionCommandHandler {
    plugin_data: Arc<RwLock<PluginData>>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for UnsetGroupPermissionCommandHandler {
    fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let group = args.get_value("group_name");
        let node = args.get_value("node");

        match (group, node) {
            (Arg::Simple(group_str), Arg::Simple(node)) => {
                let mut plugin_data = self.plugin_data.write().unwrap();
                let plugin_config = self.plugin_config.read().unwrap();
                let brand = plugin_config.color.brand.clone();
                let primary = plugin_config.color.primary.clone();
                let secondary = plugin_config.color.secondary.clone();

                if let Some(mut group) = plugin_data.groups.get_mut(&group_str).cloned() {
                    group.unset_permission(&node);
                    sender.send_message(parse_message(&format!(
                        "&f[&{brand}GourdPerms&f]&{primary} Unset permission &{secondary}{}&{primary} on group &{secondary}{}&{primary}.",
                        node, group_str
                    )));

                    // update permission for all online players in group
                    for player in server.get_all_players() {
                        if let Some(player_data) =
                            plugin_data.players.get(&puuid_to_string(player.get_id()))
                            && player_data.groups.contains_key(&group.name)
                        {
                            player.unset_permission(&node);
                        }
                    }

                    plugin_data.save();

                    return Ok(1);
                }

                Err(CommandError::CommandFailed(TextComponent::text(
                    "Invalid group.",
                )))
            }
            _ => Err(CommandError::CommandFailed(TextComponent::text(
                "Invalid arguments.",
            ))),
        }
    }
}
