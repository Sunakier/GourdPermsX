// gp/user/mod.rs

pub mod group;
pub mod offline;
pub mod permission;
pub mod prefix;
pub mod suffix;
pub mod track;

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{command::CommandNode, command_wit::ArgumentType};

use crate::{config::PluginConfig, data::PluginData};

// /gp user
pub fn user_command(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut user_node = CommandNode::literal("user");

    let mut players_arg = CommandNode::argument("players", &ArgumentType::Players);

    players_arg = players_arg.then(permission::permission_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    players_arg = players_arg.then(group::group_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    players_arg = players_arg.then(prefix::prefix_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    players_arg = players_arg.then(suffix::suffix_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    players_arg = players_arg.then(track::track_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));

    user_node = user_node.then(players_arg);
    user_node = user_node.then(offline::offline_command(plugin_data, plugin_config));

    user_node
}
