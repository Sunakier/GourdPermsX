// gp/mod.rs

pub mod group;
pub mod user;

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::command::Command;

use crate::{
    config::PluginConfig,
    data::PluginData,
    gp::{group::group_command, user::user_command},
};

// /gp
pub fn gp_cmd(plugin_data: Arc<PluginData>, plugin_config: Arc<RwLock<PluginConfig>>) -> Command {
    let aliases = ["gp".to_string(), "gourd_perms".to_string()];
    let description = "The main command of Gourd Perms.";

    let mut command = Command::new(&aliases, description);
    command = command.then(user_command(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    command = command.then(group_command(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));

    command
}
