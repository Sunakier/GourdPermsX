// gp/user/group/mod.rs

pub mod add;
pub mod list;
pub mod remove;

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::command::CommandNode;

use crate::{config::PluginConfig, data::PluginData};

// /gp user group
pub fn group_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut group_cmd = CommandNode::literal("group");
    group_cmd = group_cmd.then(add::add_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    group_cmd = group_cmd.then(list::list_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    group_cmd = group_cmd.then(remove::remove_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));

    group_cmd
}
