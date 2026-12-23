// gp/mod.rs

pub mod group;
pub mod track;
pub mod user;

use std::{
    path::PathBuf,
    sync::{Arc, RwLock},
};

use pumpkin_plugin_api::{
    Server,
    command::{Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    commands::CommandHandler,
};

use crate::{
    config::PluginConfig,
    data::PluginData,
    gp::{group::group_command, user::user_command},
    language::{self, Language},
};

// /gp
pub fn gp_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
    lang_dir: PathBuf,
) -> Command {
    Command::new(
        &["GourdPermsX".to_string(), "gp".to_string()],
        &language::english("command.description"),
    )
    .then(user_command(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ))
    .then(group_command(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ))
    .then(track::track_command(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ))
    .then(CommandNode::literal("reload").execute(Reload {
        lang_dir,
        plugin_config,
    }))
}

struct Reload {
    lang_dir: PathBuf,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for Reload {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.reload").await?;
        let count = language::reload(&self.lang_dir).map_err(|error| {
            tracing::warn!("Could not reload GourdPermsX languages: {error}");
            lang.error("reload.failed")
        })?;
        sender.send_message(lang.message("reload.success", &[("count", &count.to_string())]));
        Ok(1)
    }
}
