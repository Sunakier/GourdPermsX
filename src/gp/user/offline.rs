use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    TextComponent,
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, Number, StringType},
    commands::CommandHandler,
    player::Player,
    server::Server,
};

use crate::{
    config::PluginConfig,
    data::PluginData,
    language::Language,
    utils::{
        PermissionContext, assignment, offline_player_id, parse_contexts, resolve_permission,
        update_player_permissions,
    },
};

pub fn offline_command(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let root = CommandNode::literal("offline");
    let mut target = CommandNode::argument(
        "offline_target",
        &ArgumentType::String(StringType::SingleWord),
    );
    target = target.then(offline_group(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    target = target.then(offline_permission(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    target = target.then(offline_track(
        Arc::clone(&plugin_data),
        Arc::clone(&plugin_config),
    ));
    root.then(target)
}

fn offline_track(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut root = CommandNode::literal("track");
    root = root.then(CommandNode::literal("promote").then(
        CommandNode::argument("track", &ArgumentType::String(StringType::SingleWord)).execute(
            OfflineTrackMove {
                direction: 1,
                plugin_data: Arc::clone(&plugin_data),
                plugin_config: Arc::clone(&plugin_config),
            },
        ),
    ));
    root.then(CommandNode::literal("demote").then(
        CommandNode::argument("track", &ArgumentType::String(StringType::SingleWord)).execute(
            OfflineTrackMove {
                direction: -1,
                plugin_data,
                plugin_config,
            },
        ),
    ))
}

struct OfflineTrackMove {
    direction: i32,
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}
impl CommandHandler for OfflineTrackMove {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.user.permission")
            .await?;
        let (Arg::Simple(target), Arg::Simple(track_name)) =
            (args.get_value("offline_target"), args.get_value("track"))
        else {
            return Err(lang.error("error.invalid_arguments"));
        };
        let (id, name, online) = resolve_target(&server, &self.plugin_data, &target);
        let Some(track) = self.plugin_data.get_track(&track_name) else {
            sender.send_message(TextComponent::text("Track does not exist."));
            return Ok(0);
        };
        if track.groups.is_empty() {
            sender.send_message(TextComponent::text("Track has no groups."));
            return Ok(0);
        }
        let mut player = load_target(&self.plugin_data, &id, &name)
            .map_err(|e| CommandError::CommandFailed(TextComponent::text(&e.to_string())))?;
        let current = track
            .groups
            .iter()
            .rposition(|group| player.groups.contains(group));
        let index = match (current, self.direction) {
            (None, 1) => 0,
            (None, -1) => track.groups.len().saturating_sub(1),
            (Some(index), 1) => (index + 1).min(track.groups.len().saturating_sub(1)),
            (Some(index), -1) => index.saturating_sub(1),
            _ => 0,
        };
        for group in &track.groups {
            player.groups.remove(group);
        }
        let selected = track.groups[index].clone();
        player.groups.insert(selected.clone());
        player.primary_group = Some(selected.clone());
        self.plugin_data
            .save_player(&id, &player)
            .map_err(|e| CommandError::CommandFailed(TextComponent::text(&e.to_string())))?;
        if online.is_some() {
            update_player_permissions(
                Arc::clone(&self.plugin_data),
                server.get_all_players().iter().collect(),
            )
            .await;
        }
        sender.send_message(TextComponent::text(&format!(
            "Moved {name} to {selected} on {track_name}."
        )));
        Ok(1)
    }
}

fn offline_group(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut root = CommandNode::literal("group");
    root = root.then(CommandNode::literal("add").then(
        CommandNode::argument("group", &ArgumentType::String(StringType::SingleWord)).execute(
            OfflineGroupAdd {
                plugin_data: Arc::clone(&plugin_data),
                plugin_config: Arc::clone(&plugin_config),
            },
        ),
    ));
    root = root.then(CommandNode::literal("remove").then(
        CommandNode::argument("group", &ArgumentType::String(StringType::SingleWord)).execute(
            OfflineGroupRemove {
                plugin_data: Arc::clone(&plugin_data),
                plugin_config: Arc::clone(&plugin_config),
            },
        ),
    ));
    root = root.then(CommandNode::literal("primary").then(
        CommandNode::argument("group", &ArgumentType::String(StringType::SingleWord)).execute(
            OfflinePrimaryGroup {
                plugin_data: Arc::clone(&plugin_data),
                plugin_config: Arc::clone(&plugin_config),
            },
        ),
    ));
    root.then(CommandNode::literal("list").execute(OfflineGroupList {
        plugin_data,
        plugin_config,
    }))
}

fn offline_permission(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut root = CommandNode::literal("permission");
    root = root.then(CommandNode::literal("set").then(
        CommandNode::argument("node", &ArgumentType::String(StringType::SingleWord)).then(
            CommandNode::argument("value", &ArgumentType::Bool).execute(OfflinePermissionSet {
                plugin_data: Arc::clone(&plugin_data),
                plugin_config: Arc::clone(&plugin_config),
            }),
        ),
    ));
    root = root.then(CommandNode::literal("set-temp").then(
        CommandNode::argument("node", &ArgumentType::String(StringType::SingleWord)).then(
            CommandNode::argument("value", &ArgumentType::Bool).then(
                CommandNode::argument("seconds", &ArgumentType::Integer((Some(1), None))).execute(
                    OfflinePermissionTemp {
                        plugin_data: Arc::clone(&plugin_data),
                        plugin_config: Arc::clone(&plugin_config),
                    },
                ),
            ),
        ),
    ));
    root = root.then(
        CommandNode::literal("set-context").then(
            CommandNode::argument("node", &ArgumentType::String(StringType::SingleWord)).then(
                CommandNode::argument("value", &ArgumentType::Bool).then(
                    CommandNode::argument("context", &ArgumentType::String(StringType::SingleWord))
                        .execute(OfflinePermissionContext {
                            plugin_data: Arc::clone(&plugin_data),
                            plugin_config: Arc::clone(&plugin_config),
                        }),
                ),
            ),
        ),
    );
    root = root.then(CommandNode::literal("set-wildcard").then(
        CommandNode::argument("node", &ArgumentType::String(StringType::SingleWord)).then(
            CommandNode::argument("value", &ArgumentType::Bool).execute(
                OfflinePermissionWildcard {
                    plugin_data: Arc::clone(&plugin_data),
                    plugin_config: Arc::clone(&plugin_config),
                },
            ),
        ),
    ));
    root = root.then(CommandNode::literal("set-context-raw").then(
        CommandNode::argument("assignment", &ArgumentType::String(StringType::Greedy)).execute(
            OfflinePermissionContextRaw {
                plugin_data: Arc::clone(&plugin_data),
                plugin_config: Arc::clone(&plugin_config),
            },
        ),
    ));
    root = root.then(CommandNode::literal("unset").then(
        CommandNode::argument("node", &ArgumentType::String(StringType::SingleWord)).execute(
            OfflinePermissionUnset {
                plugin_data: Arc::clone(&plugin_data),
                plugin_config: Arc::clone(&plugin_config),
            },
        ),
    ));
    root = root.then(CommandNode::literal("check").then(
        CommandNode::argument("node", &ArgumentType::String(StringType::SingleWord)).execute(
            OfflinePermissionCheck {
                plugin_data: Arc::clone(&plugin_data),
                plugin_config: Arc::clone(&plugin_config),
            },
        ),
    ));
    root.then(CommandNode::literal("list").execute(OfflinePermissionList {
        plugin_data,
        plugin_config,
    }))
}

fn resolve_target(
    server: &Server,
    data: &PluginData,
    target: &str,
) -> (String, String, Option<Player>) {
    if let Some(player) = server.get_player_by_name(target) {
        return (player.get_id().to_string(), player.get_name(), Some(player));
    }
    if let Some((id, player)) = data.find_player_by_name(target) {
        return (
            id,
            player.last_name.unwrap_or_else(|| target.to_string()),
            None,
        );
    }
    (offline_player_id(target), target.to_string(), None)
}

fn load_target(
    data: &PluginData,
    id: &str,
    name: &str,
) -> Result<crate::data::Player, redb::Error> {
    let mut player = data.get_or_create_player(id)?;
    player.last_name = Some(name.to_string());
    data.save_player(id, &player)?;
    Ok(player)
}

struct OfflineGroupAdd {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}
impl CommandHandler for OfflineGroupAdd {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.user.permission")
            .await?;
        let (Arg::Simple(target), Arg::Simple(group)) =
            (args.get_value("offline_target"), args.get_value("group"))
        else {
            return Err(lang.error("error.invalid_arguments"));
        };
        if self.plugin_data.get_group(&group).is_none() {
            return Err(lang.error("error.invalid_group"));
        }
        let (id, name, online) = resolve_target(&server, &self.plugin_data, &target);
        let mut player = load_target(&self.plugin_data, &id, &name)
            .map_err(|e| CommandError::CommandFailed(TextComponent::text(&e.to_string())))?;
        player.groups.insert(group.clone());
        self.plugin_data
            .save_player(&id, &player)
            .map_err(|e| CommandError::CommandFailed(TextComponent::text(&e.to_string())))?;
        if online.is_some() {
            update_player_permissions(
                Arc::clone(&self.plugin_data),
                server.get_all_players().iter().collect(),
            )
            .await;
        }
        sender.send_message(TextComponent::text(&format!("Added {name} to {group}.")));
        Ok(1)
    }
}

struct OfflineGroupRemove {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}
impl CommandHandler for OfflineGroupRemove {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.user.permission")
            .await?;
        let (Arg::Simple(target), Arg::Simple(group)) =
            (args.get_value("offline_target"), args.get_value("group"))
        else {
            return Err(lang.error("error.invalid_arguments"));
        };
        let (id, name, online) = resolve_target(&server, &self.plugin_data, &target);
        let mut player = load_target(&self.plugin_data, &id, &name)
            .map_err(|e| CommandError::CommandFailed(TextComponent::text(&e.to_string())))?;
        player.groups.remove(&group);
        if player.primary_group.as_deref() == Some(&group) {
            player.primary_group = Some("default".to_string());
        }
        self.plugin_data
            .save_player(&id, &player)
            .map_err(|e| CommandError::CommandFailed(TextComponent::text(&e.to_string())))?;
        if online.is_some() {
            update_player_permissions(
                Arc::clone(&self.plugin_data),
                server.get_all_players().iter().collect(),
            )
            .await;
        }
        sender.send_message(TextComponent::text(&format!(
            "Removed {name} from {group}."
        )));
        Ok(1)
    }
}

struct OfflinePrimaryGroup {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}
impl CommandHandler for OfflinePrimaryGroup {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.user.permission")
            .await?;
        let (Arg::Simple(target), Arg::Simple(group)) =
            (args.get_value("offline_target"), args.get_value("group"))
        else {
            return Err(lang.error("error.invalid_arguments"));
        };
        if self.plugin_data.get_group(&group).is_none() {
            return Err(lang.error("error.invalid_group"));
        }
        let (id, name, online) = resolve_target(&server, &self.plugin_data, &target);
        let mut player = load_target(&self.plugin_data, &id, &name)
            .map_err(|e| CommandError::CommandFailed(TextComponent::text(&e.to_string())))?;
        player.groups.insert(group.clone());
        player.primary_group = Some(group.clone());
        self.plugin_data
            .save_player(&id, &player)
            .map_err(|e| CommandError::CommandFailed(TextComponent::text(&e.to_string())))?;
        if online.is_some() {
            update_player_permissions(
                Arc::clone(&self.plugin_data),
                server.get_all_players().iter().collect(),
            )
            .await;
        }
        sender.send_message(TextComponent::text(&format!(
            "Set {name}'s primary group to {group}."
        )));
        Ok(1)
    }
}

struct OfflineGroupList {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}
impl CommandHandler for OfflineGroupList {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.user.permission")
            .await?;
        let Arg::Simple(target) = args.get_value("offline_target") else {
            return Err(lang.error("error.invalid_arguments"));
        };
        let Some((_, player)) = self.plugin_data.find_player_by_name(&target) else {
            sender.send_message(TextComponent::text("Groups: default"));
            return Ok(1);
        };
        sender.send_message(TextComponent::text(&format!(
            "Groups for {target}: {}",
            player.groups.iter().cloned().collect::<Vec<_>>().join(", ")
        )));
        Ok(1)
    }
}

struct OfflinePermissionSet {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}
impl CommandHandler for OfflinePermissionSet {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        set_offline_permission(
            &self.plugin_data,
            &self.plugin_config,
            sender,
            server,
            args,
            None,
        )
        .await
    }
}

struct OfflinePermissionTemp {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}
impl CommandHandler for OfflinePermissionTemp {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let duration = match args.get_value("seconds") {
            Arg::Num(Ok(Number::Int32(value))) => Some(i64::from(value)),
            _ => None,
        };
        set_offline_permission(
            &self.plugin_data,
            &self.plugin_config,
            sender,
            server,
            args,
            duration,
        )
        .await
    }
}

struct OfflinePermissionContext {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}
impl CommandHandler for OfflinePermissionContext {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.user.permission")
            .await?;
        let (Arg::Simple(target), Arg::Simple(node), Arg::Bool(value), Arg::Simple(context)) = (
            args.get_value("offline_target"),
            args.get_value("node"),
            args.get_value("value"),
            args.get_value("context"),
        ) else {
            return Err(lang.error("error.invalid_arguments"));
        };
        let (id, name, online) = resolve_target(&server, &self.plugin_data, &target);
        let mut player = load_target(&self.plugin_data, &id, &name)
            .map_err(|e| CommandError::CommandFailed(TextComponent::text(&e.to_string())))?;
        player.set_node(&node, assignment(value, None, parse_contexts(&context)));
        self.plugin_data
            .save_player(&id, &player)
            .map_err(|e| CommandError::CommandFailed(TextComponent::text(&e.to_string())))?;
        if online.is_some() {
            update_player_permissions(
                Arc::clone(&self.plugin_data),
                server.get_all_players().iter().collect(),
            )
            .await;
        }
        sender.send_message(TextComponent::text(&format!(
            "Set {node} for {name} with context {context}."
        )));
        Ok(1)
    }
}

struct OfflinePermissionWildcard {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}
impl CommandHandler for OfflinePermissionWildcard {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.user.permission")
            .await?;
        let (Arg::Simple(target), Arg::Simple(prefix), Arg::Bool(value)) = (
            args.get_value("offline_target"),
            args.get_value("node"),
            args.get_value("value"),
        ) else {
            return Err(lang.error("error.invalid_arguments"));
        };
        let (id, name, online) = resolve_target(&server, &self.plugin_data, &target);
        let mut player = load_target(&self.plugin_data, &id, &name)
            .map_err(|e| CommandError::CommandFailed(TextComponent::text(&e.to_string())))?;
        let node = format!("{}.*", prefix.trim_end_matches(".*"));
        player.set_permission(&node, value);
        self.plugin_data
            .save_player(&id, &player)
            .map_err(|e| CommandError::CommandFailed(TextComponent::text(&e.to_string())))?;
        if online.is_some() {
            update_player_permissions(
                Arc::clone(&self.plugin_data),
                server.get_all_players().iter().collect(),
            )
            .await;
        }
        sender.send_message(TextComponent::text(&format!(
            "Set wildcard permission {node} for {name}."
        )));
        Ok(1)
    }
}

struct OfflinePermissionContextRaw {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for OfflinePermissionContextRaw {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        let (Arg::Simple(target), Arg::Simple(raw)) = (
            args.get_value("offline_target"),
            args.get_value("assignment"),
        ) else {
            return Err(lang.error("error.invalid_arguments"));
        };
        let mut parts = raw.split_whitespace();
        let Some(node) = parts.next() else {
            return Err(lang.error("error.invalid_arguments"));
        };
        let Some(value) = parts.next().and_then(|value| value.parse::<bool>().ok()) else {
            return Err(lang.error("error.invalid_arguments"));
        };
        let context = parts.collect::<Vec<_>>().join(" ");
        if context.is_empty() {
            return Err(lang.error("error.invalid_arguments"));
        }
        let (id, name, online) = resolve_target(&server, &self.plugin_data, &target);
        let mut player = load_target(&self.plugin_data, &id, &name)
            .map_err(|e| CommandError::CommandFailed(TextComponent::text(&e.to_string())))?;
        player.set_node(node, assignment(value, None, parse_contexts(&context)));
        self.plugin_data
            .save_player(&id, &player)
            .map_err(|e| CommandError::CommandFailed(TextComponent::text(&e.to_string())))?;
        if online.is_some() {
            update_player_permissions(
                Arc::clone(&self.plugin_data),
                server.get_all_players().iter().collect(),
            )
            .await;
        }
        sender.send_message(TextComponent::text(&format!(
            "Set contextual permission {node} for {name}."
        )));
        Ok(1)
    }
}

async fn set_offline_permission(
    data: &PluginData,
    config: &RwLock<PluginConfig>,
    sender: CommandSender,
    server: Server,
    args: ConsumedArgs,
    duration: Option<i64>,
) -> pumpkin_plugin_api::Result<i32, CommandError> {
    let lang = Language::for_sender(&sender, config);
    let (Arg::Simple(target), Arg::Simple(node), Arg::Bool(value)) = (
        args.get_value("offline_target"),
        args.get_value("node"),
        args.get_value("value"),
    ) else {
        return Err(lang.error("error.invalid_arguments"));
    };
    let (id, name, online) = resolve_target(&server, data, &target);
    let mut player = load_target(data, &id, &name)
        .map_err(|e| CommandError::CommandFailed(TextComponent::text(&e.to_string())))?;
    if let Some(seconds) = duration {
        player.set_node(&node, assignment(value, Some(seconds), Default::default()));
    } else {
        player.set_permission(&node, value);
    }
    data.save_player(&id, &player)
        .map_err(|e| CommandError::CommandFailed(TextComponent::text(&e.to_string())))?;
    if online.is_some() {
        update_player_permissions(
            Arc::new(data.clone()),
            server.get_all_players().iter().collect(),
        )
        .await;
    }
    sender.send_message(TextComponent::text(&format!(
        "Set {node} for {name} to {value}."
    )));
    Ok(1)
}

struct OfflinePermissionUnset {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}
impl CommandHandler for OfflinePermissionUnset {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.user.permission")
            .await?;
        let (Arg::Simple(target), Arg::Simple(node)) =
            (args.get_value("offline_target"), args.get_value("node"))
        else {
            return Err(lang.error("error.invalid_arguments"));
        };
        let (id, name, online) = resolve_target(&server, &self.plugin_data, &target);
        let mut player = load_target(&self.plugin_data, &id, &name)
            .map_err(|e| CommandError::CommandFailed(TextComponent::text(&e.to_string())))?;
        player.unset_permission(&node);
        self.plugin_data
            .save_player(&id, &player)
            .map_err(|e| CommandError::CommandFailed(TextComponent::text(&e.to_string())))?;
        if online.is_some() {
            update_player_permissions(
                Arc::clone(&self.plugin_data),
                server.get_all_players().iter().collect(),
            )
            .await;
        }
        sender.send_message(TextComponent::text(&format!("Unset {node} for {name}.")));
        Ok(1)
    }
}

struct OfflinePermissionCheck {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}
impl CommandHandler for OfflinePermissionCheck {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.user.permission")
            .await?;
        let (Arg::Simple(target), Arg::Simple(node)) =
            (args.get_value("offline_target"), args.get_value("node"))
        else {
            return Err(lang.error("error.invalid_arguments"));
        };
        let (id, name, _) = resolve_target(&server, &self.plugin_data, &target);
        let player = load_target(&self.plugin_data, &id, &name)
            .map_err(|e| CommandError::CommandFailed(TextComponent::text(&e.to_string())))?;
        let result = resolve_permission(
            &self.plugin_data,
            &player,
            &node,
            &PermissionContext::default(),
        );
        sender.send_message(TextComponent::text(&format!(
            "{name} {node} = {}",
            result.map_or_else(|| "unset".to_string(), |value| value.to_string())
        )));
        Ok(1)
    }
}

struct OfflinePermissionList {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}
impl CommandHandler for OfflinePermissionList {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.user.permission")
            .await?;
        let Arg::Simple(target) = args.get_value("offline_target") else {
            return Err(lang.error("error.invalid_arguments"));
        };
        let Some((_, player)) = self.plugin_data.find_player_by_name(&target) else {
            sender.send_message(TextComponent::text("Permissions: (none)"));
            return Ok(1);
        };
        let mut entries = player
            .permissions
            .into_iter()
            .map(|(node, value)| format!("{node}={value}"))
            .collect::<Vec<_>>();
        entries.extend(
            player
                .nodes
                .into_iter()
                .map(|(node, value)| format!("{node}={}", value.value)),
        );
        sender.send_message(TextComponent::text(&format!(
            "Permissions for {target}: {}",
            entries.join(", ")
        )));
        Ok(1)
    }
}
