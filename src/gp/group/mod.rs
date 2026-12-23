// gp/group/mod.rs

pub mod create;
pub mod default;
pub mod delete;
pub mod list;
pub mod parent;
pub mod permission;
pub mod prefix;
pub mod suffix;
pub mod weight;

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::CommandNode,
    command_wit::{ArgumentType, StringType},
};

use crate::{config::PluginConfig, data::PluginData};

pub fn group_command(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut group_node = CommandNode::literal("group");

    group_node = group_node.then(create::create_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    group_node = group_node.then(delete::delete_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    group_node = group_node.then(list::list_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));

    // if no literals matched
    let mut group_name_arg =
        CommandNode::argument("group_name", &ArgumentType::String(StringType::SingleWord));
    group_name_arg = group_name_arg.then(default::default_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    group_name_arg = group_name_arg.then(permission::permission_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    group_name_arg = group_name_arg.then(parent::parent_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    group_name_arg = group_name_arg.then(weight::weight_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    group_name_arg = group_name_arg.then(prefix::prefix_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    group_name_arg = group_name_arg.then(suffix::suffix_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));

    group_node = group_node.then(group_name_arg);

    group_node
}
