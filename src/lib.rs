// lib.rs

#![allow(non_snake_case)]
use std::sync::{Arc, RwLock};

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

    fn on_load(&self, context: Context) -> pumpkin_plugin_api::Result<()> {
        info!("GourdPerms for PumpkinMC loaded.");
        info!("{:?}", std::any::type_name::<data::Player>());
        info!("{:?}", std::any::type_name::<data::Group>());

        let config_arc = Arc::new(RwLock::new(PluginConfig::new(
            "plugins/data/GourdPerms/config.toml".to_string(),
        )));

        {
            let mut config = config_arc.write().unwrap();
            config.config_path = format!("{}/config.toml", context.get_data_folder());
            info!("Config Path: {}", config.config_path);
            config.read_and_update();
            config.write();
        }

        let data = Arc::new(PluginData::new(&context).expect("Failed to load plugin data."));

        context.register_event_handler(
            PlayerJoinHandler {
                plugin_data: Arc::clone(&data),
            },
            EventPriority::Normal,
            true,
        )?;

        context.register_event_handler(
            PlayerChatHandler {
                plugin_data: Arc::clone(&data),
                plugin_config: Arc::clone(&config_arc),
            },
            EventPriority::Normal,
            true,
        )?;

        context.register_permission(&Permission {
            node: "GourdPerms:admin".into(),
            description: "Access to /gp command.".into(),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: Vec::new(),
        })?;

        context.register_command(
            gp::gp_cmd(Arc::clone(&data), Arc::clone(&config_arc)),
            "GourdPerms:admin",
        );

        Ok(())
    }

    fn on_unload(&self, _context: Context) -> pumpkin_plugin_api::Result<()> {
        info!("GourdPerms for PumpkinMC unloaded. Goodbye!");
        Ok(())
    }
}

pumpkin_plugin_api::register_plugin!(PermsPlugin);
