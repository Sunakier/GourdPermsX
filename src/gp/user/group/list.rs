use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::command::CommandNode;

use crate::data::PluginData;

// /gp user group list
pub fn list_cmd(_plugin_data: Arc<RwLock<PluginData>>) -> CommandNode {
    let list_cmd = CommandNode::literal("list");

    list_cmd
}
