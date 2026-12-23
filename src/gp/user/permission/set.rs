// gp/user/permission/set.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, Number, StringType},
    commands::CommandHandler,
    server::Server,
};

use crate::{
    config::PluginConfig,
    data::PluginData,
    language::Language,
    utils::{assignment, parse_contexts, update_player_permissions},
};

// /gp user permission set
pub fn set_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut set_cmd = CommandNode::literal("set");

    let mut arg1 = CommandNode::argument("node", &ArgumentType::String(StringType::SingleWord));
    let arg2 =
        CommandNode::argument("value", &ArgumentType::Bool).execute(SetPermissionCommandHandler {
            plugin_data,
            plugin_config,
        });

    arg1 = arg1.then(arg2);
    set_cmd = set_cmd.then(arg1);

    set_cmd
}

pub struct SetPermissionCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for SetPermissionCommandHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.user.permission")
            .await?;
        let players = args.get_value("players");
        let node = args.get_value("node");
        let value = args.get_value("value");

        match (players, node, value) {
            (Arg::Players(players), Arg::Simple(node), Arg::Bool(value)) => {
                for player in players {
                    let uid = player.get_id().to_string();
                    if let Some(mut player_data) = self.plugin_data.get_player(&uid) {
                        player.set_permission(&node, value);
                        player_data.set_permission(&node, value);

                        sender.send_message(lang.message(
                            "user.permission.set",
                            &[
                                ("node", &node),
                                ("player", &player.get_name()),
                                ("value", &lang.permission_value(value)),
                            ],
                        ));

                        self.plugin_data
                            .save_player(&uid, &player_data)
                            .expect("failed to save player data");

                        crate::utils::update_player_permissions(
                            Arc::clone(&self.plugin_data),
                            server.get_all_players().iter().collect(),
                        )
                        .await;
                    } else {
                        return Err(lang.error_with(
                            "user.permission.set_failed",
                            &[("player", &player.get_name())],
                        ));
                    }
                }

                Ok(1)
            }
            _ => Err(lang.error("error.invalid_arguments")),
        }
    }
}

pub fn set_temp_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut command = CommandNode::literal("set-temp");
    let node = CommandNode::argument("node", &ArgumentType::String(StringType::SingleWord));
    let value = CommandNode::argument("value", &ArgumentType::Bool);
    command = command.then(node.then(value.then(
        CommandNode::argument("seconds", &ArgumentType::Integer((Some(1), None))).execute(
            SetPermissionTemp {
                plugin_data,
                plugin_config,
            },
        ),
    )));
    command
}

pub fn set_context_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut command = CommandNode::literal("set-context");
    let node = CommandNode::argument("node", &ArgumentType::String(StringType::SingleWord));
    let value = CommandNode::argument("value", &ArgumentType::Bool);
    command = command.then(node.then(value.then(
        CommandNode::argument("context", &ArgumentType::String(StringType::SingleWord)).execute(
            SetPermissionContext {
                plugin_data,
                plugin_config,
            },
        ),
    )));
    command
}

pub fn set_wildcard_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut command = CommandNode::literal("set-wildcard");
    let node = CommandNode::argument("node", &ArgumentType::String(StringType::SingleWord));
    command = command.then(
        node.then(CommandNode::argument("value", &ArgumentType::Bool).execute(
            SetPermissionWildcard {
                plugin_data,
                plugin_config,
            },
        )),
    );
    command
}

pub fn set_context_raw_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    CommandNode::literal("set-context-raw").then(
        CommandNode::argument("assignment", &ArgumentType::String(StringType::Greedy)).execute(
            SetPermissionContextRaw {
                plugin_data,
                plugin_config,
            },
        ),
    )
}

struct SetPermissionTemp {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}
impl CommandHandler for SetPermissionTemp {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.user.permission")
            .await?;
        let (players, node, value, seconds) = (
            args.get_value("players"),
            args.get_value("node"),
            args.get_value("value"),
            args.get_value("seconds"),
        );
        let (
            Arg::Players(players),
            Arg::Simple(node),
            Arg::Bool(value),
            Arg::Num(Ok(Number::Int32(seconds))),
        ) = (players, node, value, seconds)
        else {
            return Err(lang.error("error.invalid_arguments"));
        };
        for player in players {
            let id = player.get_id().to_string();
            let mut data = self.plugin_data.get_or_create_player(&id).map_err(|e| {
                CommandError::CommandFailed(pumpkin_plugin_api::TextComponent::text(&e.to_string()))
            })?;
            data.set_node(
                &node,
                assignment(value, Some(i64::from(seconds)), Default::default()),
            );
            self.plugin_data.save_player(&id, &data).map_err(|e| {
                CommandError::CommandFailed(pumpkin_plugin_api::TextComponent::text(&e.to_string()))
            })?;
        }
        update_player_permissions(
            Arc::clone(&self.plugin_data),
            server.get_all_players().iter().collect(),
        )
        .await;
        sender.send_message(pumpkin_plugin_api::TextComponent::text(&format!(
            "Set temporary permission {node}."
        )));
        Ok(1)
    }
}

struct SetPermissionContext {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}
impl CommandHandler for SetPermissionContext {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.user.permission")
            .await?;
        let (players, node, value, context) = (
            args.get_value("players"),
            args.get_value("node"),
            args.get_value("value"),
            args.get_value("context"),
        );
        let (Arg::Players(players), Arg::Simple(node), Arg::Bool(value), Arg::Simple(context)) =
            (players, node, value, context)
        else {
            return Err(lang.error("error.invalid_arguments"));
        };
        for player in players {
            let id = player.get_id().to_string();
            let mut data = self.plugin_data.get_or_create_player(&id).map_err(|e| {
                CommandError::CommandFailed(pumpkin_plugin_api::TextComponent::text(&e.to_string()))
            })?;
            data.set_node(&node, assignment(value, None, parse_contexts(&context)));
            self.plugin_data.save_player(&id, &data).map_err(|e| {
                CommandError::CommandFailed(pumpkin_plugin_api::TextComponent::text(&e.to_string()))
            })?;
        }
        update_player_permissions(
            Arc::clone(&self.plugin_data),
            server.get_all_players().iter().collect(),
        )
        .await;
        sender.send_message(pumpkin_plugin_api::TextComponent::text(&format!(
            "Set contextual permission {node}."
        )));
        Ok(1)
    }
}

struct SetPermissionWildcard {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

struct SetPermissionContextRaw {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}
impl CommandHandler for SetPermissionContextRaw {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        let (Arg::Players(players), Arg::Simple(raw)) =
            (args.get_value("players"), args.get_value("assignment"))
        else {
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
        for player in players {
            let id = player.get_id().to_string();
            let mut data = self.plugin_data.get_or_create_player(&id).map_err(|e| {
                CommandError::CommandFailed(pumpkin_plugin_api::TextComponent::text(&e.to_string()))
            })?;
            data.set_node(node, assignment(value, None, parse_contexts(&context)));
            self.plugin_data.save_player(&id, &data).map_err(|e| {
                CommandError::CommandFailed(pumpkin_plugin_api::TextComponent::text(&e.to_string()))
            })?;
        }
        update_player_permissions(
            Arc::clone(&self.plugin_data),
            server.get_all_players().iter().collect(),
        )
        .await;
        sender.send_message(pumpkin_plugin_api::TextComponent::text(&format!(
            "Set contextual permission {node}."
        )));
        Ok(1)
    }
}
impl CommandHandler for SetPermissionWildcard {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.user.permission")
            .await?;
        let (Arg::Players(players), Arg::Simple(prefix), Arg::Bool(value)) = (
            args.get_value("players"),
            args.get_value("node"),
            args.get_value("value"),
        ) else {
            return Err(lang.error("error.invalid_arguments"));
        };
        let node = format!("{}.*", prefix.trim_end_matches(".*"));
        for player in players {
            let id = player.get_id().to_string();
            let mut data = self.plugin_data.get_or_create_player(&id).map_err(|e| {
                CommandError::CommandFailed(pumpkin_plugin_api::TextComponent::text(&e.to_string()))
            })?;
            data.set_permission(&node, value);
            self.plugin_data.save_player(&id, &data).map_err(|e| {
                CommandError::CommandFailed(pumpkin_plugin_api::TextComponent::text(&e.to_string()))
            })?;
        }
        update_player_permissions(
            Arc::clone(&self.plugin_data),
            server.get_all_players().iter().collect(),
        )
        .await;
        sender.send_message(pumpkin_plugin_api::TextComponent::text(&format!(
            "Set wildcard permission {node}."
        )));
        Ok(1)
    }
}
