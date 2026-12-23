// lib.rs

#![allow(non_snake_case)]
use std::{
    path::Path,
    sync::{Arc, OnceLock, RwLock},
};

use pumpkin_plugin_api::{
    Context, IpcMessage, Plugin, PluginId, PluginMetadata, Server,
    events::EventPriority,
    permission::{Permission, PermissionDefault, PermissionLevel},
};
use tracing::info;

use crate::{
    config::PluginConfig,
    data::PluginData,
    events::{
        join::PlayerJoinHandler, permission::PermissionCheckHandler, player_chat::PlayerChatHandler,
    },
    utils::{
        PermissionContext, clear_mirrored_permissions, parse_contexts, resolve_permission,
        resolved_attachment, update_player_permissions,
    },
};

mod config;
mod data;
mod events;
mod gp;
mod language;
mod text;
mod utils;

pub(crate) const PLUGIN_NAME: &str = "GourdPermsX";
pub(crate) const LEGACY_PLUGIN_NAME: &str = "GourdPerms";

struct PermsPlugin {
    data: OnceLock<Arc<PluginData>>,
    server: OnceLock<Server>,
}

impl Plugin for PermsPlugin {
    fn new() -> Self {
        PermsPlugin {
            data: OnceLock::new(),
            server: OnceLock::new(),
        }
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: PLUGIN_NAME.into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: vec!["Sunakier".into()],
            description: "A lightweight permissions and ranks plugin for PumpkinMC with groups, inheritance, wildcards, contexts, temporary nodes, offline users, promotion tracks, and IPC.".into(),
            dependencies: vec![],
            permissions: vec!["fs.read.data".to_string(), "fs.write.data".to_string()],
        }
    }

    async fn on_load(&self, context: Context) -> pumpkin_plugin_api::Result<()> {
        info!("{PLUGIN_NAME} for PumpkinMC loaded.");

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
        data.ensure_default_group()
            .expect("failed to create the default group");
        self.data
            .set(Arc::clone(&data))
            .map_err(|_| "GourdPermsX data was already initialized".to_string())?;
        self.server
            .set(context.get_server())
            .map_err(|_| "GourdPermsX server was already initialized".to_string())?;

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

        // This handler resolves GourdPermsX nodes directly. It must never call
        // player.has_permission() from inside the permission-check event.
        context.register_event_handler(
            PermissionCheckHandler {
                plugin_data: Arc::clone(&data),
            },
            EventPriority::Highest,
            true,
        );

        context.register_permission(&Permission {
            node: "GourdPermsX:admin".into(),
            description: language::english("permission.description"),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;
        for node in [
            "GourdPermsX:command.group",
            "GourdPermsX:command.user.group",
            "GourdPermsX:command.user.permission",
            "GourdPermsX:command.user.meta",
            "GourdPermsX:command.track",
            "GourdPermsX:command.reload",
        ] {
            context.register_permission(&Permission {
                node: node.into(),
                description: format!("Permission to use {node}"),
                default: PermissionDefault::Op(PermissionLevel::Four),
                children: Vec::new(),
            })?;
        }

        context
            .register_command(
                gp::gp_cmd(data, config_arc, lang_dir),
                "GourdPermsX:admin".into(),
            )
            .await;

        Ok(())
    }

    async fn on_unload(&self, context: Context) -> pumpkin_plugin_api::Result<()> {
        // Remove only nodes previously mirrored by GourdPermsX, leaving other plugins' nodes
        // untouched during a reload.
        if let Some(data) = self.data.get() {
            clear_mirrored_permissions(data, context.get_server().get_all_players());
        }
        info!("GourdPermsX for PumpkinMC unloaded. Goodbye!");
        Ok(())
    }

    async fn handle_ipc_message(
        &self,
        _sender: PluginId,
        message: IpcMessage,
    ) -> pumpkin_plugin_api::Result<IpcMessage, String> {
        let request: serde_json::Value = serde_json::from_slice(&message)
            .map_err(|error| format!("invalid GourdPermsX IPC JSON: {error}"))?;
        let data = self
            .data
            .get()
            .ok_or_else(|| "GourdPermsX is not loaded".to_string())?;
        let op = request
            .get("op")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("");
        let response = match op {
            "check" => {
                let uuid = request
                    .get("uuid")
                    .and_then(serde_json::Value::as_str)
                    .ok_or_else(|| "uuid is required".to_string())?;
                let node = request
                    .get("node")
                    .and_then(serde_json::Value::as_str)
                    .ok_or_else(|| "node is required".to_string())?;
                let player = data.get_player(uuid).unwrap_or_default();
                let mut context = PermissionContext::default();
                if let Some(values) = request
                    .get("context")
                    .and_then(serde_json::Value::as_object)
                {
                    for (key, value) in values {
                        if let Some(value) = value.as_str() {
                            context
                                .values
                                .insert(key.to_lowercase(), value.to_lowercase());
                        }
                    }
                }
                serde_json::json!({"api_version": 1, "ok": true, "value": resolve_permission(data, &player, node, &context)})
            }
            "get-user" => {
                let uuid = request
                    .get("uuid")
                    .and_then(serde_json::Value::as_str)
                    .ok_or_else(|| "uuid is required".to_string())?;
                let player = data.get_player(uuid).unwrap_or_default();
                serde_json::json!({"api_version": 1, "ok": true, "uuid": uuid, "groups": player.groups, "primary_group": player.primary_group, "permissions": player.permissions, "nodes": player.nodes})
            }
            "list-effective-permissions" => {
                let uuid = request
                    .get("uuid")
                    .and_then(serde_json::Value::as_str)
                    .ok_or_else(|| "uuid is required".to_string())?;
                let player = data.get_player(uuid).unwrap_or_default();
                let values = resolved_attachment(data, &player, &PermissionContext::default());
                serde_json::json!({"api_version": 1, "ok": true, "permissions": values})
            }
            "set-user-permission" => {
                let uuid = request
                    .get("uuid")
                    .and_then(serde_json::Value::as_str)
                    .ok_or_else(|| "uuid is required".to_string())?;
                let node = request
                    .get("node")
                    .and_then(serde_json::Value::as_str)
                    .ok_or_else(|| "node is required".to_string())?;
                let value = request
                    .get("value")
                    .and_then(serde_json::Value::as_bool)
                    .ok_or_else(|| "value is required".to_string())?;
                let mut player = data
                    .get_or_create_player(uuid)
                    .map_err(|error| error.to_string())?;
                if let Some(seconds) = request
                    .get("duration_seconds")
                    .and_then(serde_json::Value::as_i64)
                {
                    player.set_node(
                        node,
                        crate::utils::assignment(value, Some(seconds), Default::default()),
                    );
                } else if let Some(context) = request
                    .get("context")
                    .and_then(serde_json::Value::as_object)
                {
                    let raw = context
                        .iter()
                        .filter_map(|(key, value)| Some(format!("{key}={}", value.as_str()?)))
                        .collect::<Vec<_>>()
                        .join(",");
                    player.set_node(
                        node,
                        crate::utils::assignment(value, None, parse_contexts(&raw)),
                    );
                } else {
                    player.set_permission(node, value);
                }
                data.save_player(uuid, &player)
                    .map_err(|error| error.to_string())?;
                if let Some(server) = self.server.get() {
                    update_player_permissions(
                        Arc::clone(data),
                        server.get_all_players().iter().collect(),
                    )
                    .await;
                }
                serde_json::json!({"api_version": 1, "ok": true})
            }
            "set-group-permission" => {
                let group = request
                    .get("group")
                    .and_then(serde_json::Value::as_str)
                    .ok_or_else(|| "group is required".to_string())?;
                let node = request
                    .get("node")
                    .and_then(serde_json::Value::as_str)
                    .ok_or_else(|| "node is required".to_string())?;
                let value = request
                    .get("value")
                    .and_then(serde_json::Value::as_bool)
                    .ok_or_else(|| "value is required".to_string())?;
                let mut group_data = data
                    .get_group(group)
                    .ok_or_else(|| "group does not exist".to_string())?;
                group_data.set_permission(node, value);
                data.save_group(group, &group_data)
                    .map_err(|error| error.to_string())?;
                if let Some(server) = self.server.get() {
                    update_player_permissions(
                        Arc::clone(data),
                        server.get_all_players().iter().collect(),
                    )
                    .await;
                }
                serde_json::json!({"api_version": 1, "ok": true})
            }
            _ => return Err(format!("unknown GourdPermsX IPC operation: {op}")),
        };
        serde_json::to_vec(&response).map_err(|error| error.to_string())
    }
}

pumpkin_plugin_api::register_plugin!(PermsPlugin);
