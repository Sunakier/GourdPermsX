use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::command::CommandNode;

use crate::{
    config::PluginConfig,
    data::PluginData,
    gp::user::group::{add, list, remove},
};

// /gp user group
pub fn group_cmd(
    plugin_data: Arc<RwLock<PluginData>>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let group_cmd = CommandNode::literal("group");
    group_cmd.then(add::add_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    group_cmd.then(list::list_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    group_cmd.then(remove::remove_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));

    group_cmd
}
