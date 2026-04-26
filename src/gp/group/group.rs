use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::CommandNode,
    command_wit::{ArgumentType, StringType},
};

use crate::{
    config::PluginConfig,
    data::PluginData,
    gp::group::{create, delete, list, permission::permission},
};

pub fn group_command(
    plugin_data: Arc<RwLock<PluginData>>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let group_node = CommandNode::literal("group");
    group_node.then(create::create_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    group_node.then(delete::delete_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    group_node.then(list::list_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));

    // if no literals matched
    let group_name_arg =
        CommandNode::argument("group_name", &ArgumentType::String(StringType::SingleWord));
    group_name_arg.then(permission::permission_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));

    group_node.then(group_name_arg);

    group_node
}
