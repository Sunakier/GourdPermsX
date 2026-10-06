// gp/group/permission/unset.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::{Player, Server},
    text::TextComponent,
};
use pumpkin_text_parser::parse_message;

use crate::{config::PluginConfig, data::PluginData, utils::update_player_permissions};

// /gp group permission unset
pub fn unset_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut unset_cmd = CommandNode::literal("unset");

    let arg1 = CommandNode::argument("node", &ArgumentType::String(StringType::Quotable)).execute(
        UnsetGroupPermissionCommandHandler {
            plugin_data,
            plugin_config,
        },
    );

    unset_cmd = unset_cmd.then(arg1);

    unset_cmd
}

pub struct UnsetGroupPermissionCommandHandler {
    plugin_data: Arc<PluginData>,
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
                let plugin_config = self.plugin_config.read().unwrap();
                let brand = plugin_config.color.brand.clone();
                let primary = plugin_config.color.primary.clone();
                let secondary = plugin_config.color.secondary.clone();

                if let Some(mut group) = self.plugin_data.get_group(&group_str) {
                    group.unset_permission(&node);
                    sender.send_message(parse_message(&format!(
                        "&f[&{brand}GourdPerms&f]&{primary} Unset permission &{secondary}{}&{primary} on group &{secondary}{}&{primary}.",
                        node, group_str
                    )));

                    self.plugin_data
                        .save_group(&group_str, &group)
                        .expect("failed to save group");

                    // update permission for all online players in group
                    update_player_permissions(
                        Arc::clone(&self.plugin_data),
                        server.get_all_players().iter().collect::<Vec<&Player>>(),
                    );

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
