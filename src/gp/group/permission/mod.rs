// gp/group/permission/mod.rs

pub mod check;
pub mod list;
pub mod set;
pub mod unset;

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::command::CommandNode;

use crate::{config::PluginConfig, data::PluginData};

// /gp group permission
pub fn permission_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut permission_cmd = CommandNode::literal("permission");
    permission_cmd = permission_cmd.then(check::check_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    permission_cmd = permission_cmd.then(set::set_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    permission_cmd = permission_cmd.then(set::set_temp_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    permission_cmd = permission_cmd.then(set::set_context_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    permission_cmd = permission_cmd.then(set::set_wildcard_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    permission_cmd = permission_cmd.then(set::set_raw_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    permission_cmd = permission_cmd.then(set::set_context_raw_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    permission_cmd = permission_cmd.then(unset::unset_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    permission_cmd = permission_cmd.then(list::list_cmd(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));

    permission_cmd
}
