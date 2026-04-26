use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{command::CommandNode, command_wit::ArgumentType};

use crate::{
    config::PluginConfig,
    data::PluginData,
    gp::user::{group::group, permission::permission},
};

// /gp user
pub fn user_command(
    plugin_data: Arc<RwLock<PluginData>>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let user_node = CommandNode::literal("user");

    let players_arg = CommandNode::argument("players", &ArgumentType::Players);

    players_arg.then(permission::permission_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    players_arg.then(group::group_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));

    user_node.then(players_arg);

    user_node
}
