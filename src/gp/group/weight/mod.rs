// gp/group/weight/mod.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::command::CommandNode;

mod set;

use crate::{config::PluginConfig, data::PluginData};

// /gp group weight
pub fn weight_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut permission_cmd = CommandNode::literal("weight");

    permission_cmd = permission_cmd.then(set::set_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));

    permission_cmd
}
