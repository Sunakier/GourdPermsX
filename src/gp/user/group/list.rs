use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::command::CommandNode;

use crate::{config::PluginConfig, data::PluginData};

// /gp user group list
pub fn list_cmd(
    _plugin_data: Arc<RwLock<PluginData>>,
    _plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let list_cmd = CommandNode::literal("list");

    list_cmd
}
