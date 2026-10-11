// gp/group/prefix/mod.rs

pub mod get;
pub mod set;
pub mod unset;

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::command::CommandNode;

use crate::{config::PluginConfig, data::PluginData};

// /gp group prefix
pub fn prefix_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut prefix_cmd = CommandNode::literal("prefix");
    prefix_cmd = prefix_cmd.then(set::set_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    prefix_cmd = prefix_cmd.then(unset::unset_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    prefix_cmd = prefix_cmd.then(get::get_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));

    prefix_cmd
}
