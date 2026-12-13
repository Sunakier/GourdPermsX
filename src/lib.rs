// lib.rs

#![allow(non_snake_case)]
use std::{
    path::Path,
    sync::{Arc, RwLock},
};

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata,
    events::EventPriority,
    permission::{Permission, PermissionDefault, PermissionLevel},
};
use tracing::info;

use crate::{
    config::PluginConfig,
    data::PluginData,
    events::{join::PlayerJoinHandler, player_chat::PlayerChatHandler},
};

mod config;
mod data;
mod events;
mod gp;
mod language;
mod text;
mod utils;

struct PermsPlugin;

impl Plugin for PermsPlugin {
    fn new() -> Self {
        PermsPlugin
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "GourdPerms".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: vec!["stormyyy".into()],
            description: "A permissions & ranks plugin for PumpkinMC.".into(),
            dependencies: vec![],
            permissions: vec!["fs.read.data".to_string(), "fs.write.data".to_string()],
        }
    }

    async fn on_load(&self, context: Context) -> pumpkin_plugin_api::Result<()> {
        info!("GourdPerms for PumpkinMC loaded.");

        let folder = context.get_data_folder();
        let lang_dir = Path::new(&folder).join("lang");
        language::install(&lang_dir)?;
        let mut config = PluginConfig::new(format!("{folder}/config.toml"));
        if Path::new(&config.config_path).exists() {
            config.read_and_update();
        }
        config.write();
        let config_arc = Arc::new(RwLock::new(config));

        let data = Arc::new(PluginData::new(&context).expect("Failed to load plugin data."));

        context.register_event_handler(
            PlayerJoinHandler {
                plugin_data: Arc::clone(&data),
            },
            EventPriority::Normal,
            true,
        );

        context.register_event_handler(
            PlayerChatHandler {
                plugin_data: Arc::clone(&data),
                plugin_config: Arc::clone(&config_arc),
            },
            EventPriority::Normal,
            true,
        );

        context.register_permission(&Permission {
            node: "GourdPerms:admin".into(),
            description: language::english("permission.description"),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: Vec::new(),
        })?;

        context
            .register_command(
                gp::gp_cmd(data, config_arc, lang_dir),
                "GourdPerms:admin".into(),
            )
            .await;

        Ok(())
    }

    async fn on_unload(&self, _context: Context) -> pumpkin_plugin_api::Result<()> {
        info!("GourdPerms for PumpkinMC unloaded. Goodbye!");
        Ok(())
    }
}

pumpkin_plugin_api::register_plugin!(PermsPlugin);
