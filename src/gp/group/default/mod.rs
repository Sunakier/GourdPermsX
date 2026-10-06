// gp/group/default/mod.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::command::CommandNode;

mod set;

use crate::{config::PluginConfig, data::PluginData};

// /gp group default
pub fn default_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut permission_cmd = CommandNode::literal("default");

    permission_cmd = permission_cmd.then(set::set_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));

    permission_cmd
}
