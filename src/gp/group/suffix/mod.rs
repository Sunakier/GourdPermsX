// gp/group/suffix/mod.rs

pub mod get;
pub mod set;
pub mod unset;

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::command::CommandNode;

use crate::{config::PluginConfig, data::PluginData};

// /gp group suffix
pub fn suffix_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut suffix_cmd = CommandNode::literal("suffix");
    suffix_cmd = suffix_cmd.then(set::set_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    suffix_cmd = suffix_cmd.then(unset::unset_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    suffix_cmd = suffix_cmd.then(get::get_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));

    suffix_cmd
}
