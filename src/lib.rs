#![allow(non_snake_case)]
use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata,
    events::EventPriority,
    permission::{Permission, PermissionDefault, PermissionLevel},
};
use tracing::info;

use crate::{config::PluginConfig, data::PluginData, events::join::PlayerJoinHandler};

mod config;
mod data;
mod events;
mod gp;
mod utils;

struct PermsPlugin {
    config: Arc<RwLock<PluginConfig>>,
    data: Arc<RwLock<PluginData>>,
}

impl Plugin for PermsPlugin {
    fn new() -> Self {
        let plugin_config = PluginConfig::new();
        let plugin_data = PluginData::new();

        PermsPlugin {
            config: Arc::new(RwLock::new(plugin_config)),
            data: Arc::new(RwLock::new(plugin_data)),
        }
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "gourd_perms".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: vec!["stormyyy".into()],
            description: "A permissions & ranks plugin for PumpkinMC.".into(),
            dependencies: vec![],
            permissions: vec!["fs.read.data".to_string(), "fs.write.data".to_string()],
        }
    }

    fn on_load(&mut self, context: Context) -> pumpkin_plugin_api::Result<()> {
        info!("Gourd Perms for PumpkinMC loaded.");

        {
            let mut config = self.config.write().unwrap();
            config.read_and_update();
            config.save();

            let mut data = self.data.write().unwrap();
            data.read_and_update();
            data.save();
        }

        context.register_event_handler(
            PlayerJoinHandler {
                plugin_data: Arc::clone(&self.data),
            },
            EventPriority::Normal,
            true,
        )?;

        context.register_permission(&Permission {
            node: "gourd_perms:admin".into(),
            description: "Access to /gp command.".into(),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: Vec::new(),
        })?;

        context.register_command(
            gp::gp::gp_cmd(Arc::clone(&self.data), Arc::clone(&self.config)),
            "gourd_perms:admin",
        );

        Ok(())
    }

    fn on_unload(&mut self, _context: Context) -> pumpkin_plugin_api::Result<()> {
        info!("Gourd Perms for PumpkinMC unloaded. Goodbye!");
        Ok(())
    }
}

pumpkin_plugin_api::register_plugin!(PermsPlugin);
