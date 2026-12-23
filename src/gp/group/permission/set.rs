// gp/group/permission/set.rs

use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, Number, StringType},
    commands::CommandHandler,
    server::{Player, Server},
};

use crate::{
    config::PluginConfig,
    data::PluginData,
    language::Language,
    utils::{assignment, parse_contexts, update_player_permissions},
};

// /gp group permission set
pub fn set_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut set_cmd = CommandNode::literal("set");

    let mut arg1 = CommandNode::argument("node", &ArgumentType::String(StringType::SingleWord));
    let arg2 = CommandNode::argument("value", &ArgumentType::Bool).execute(
        SetGroupPermissionCommandHandler {
            plugin_data,
            plugin_config,
        },
    );

    arg1 = arg1.then(arg2);
    set_cmd = set_cmd.then(arg1);

    set_cmd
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
            SetGroupPermissionTemp {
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
            SetGroupPermissionContext {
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
        node.then(
            CommandNode::argument("value", &ArgumentType::Bool).execute(SetGroupWildcard {
                plugin_data,
                plugin_config,
            }),
        ),
    );
    command
}

pub fn set_raw_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    CommandNode::literal("set-raw").then(
        CommandNode::argument("assignment", &ArgumentType::String(StringType::Greedy)).execute(
            SetGroupRaw {
                plugin_data,
                plugin_config,
            },
        ),
    )
}

pub fn set_context_raw_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    CommandNode::literal("set-context-raw").then(
        CommandNode::argument("assignment", &ArgumentType::String(StringType::Greedy)).execute(
            SetGroupContextRaw {
                plugin_data,
                plugin_config,
            },
        ),
    )
}

pub struct SetGroupPermissionCommandHandler {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for SetGroupPermissionCommandHandler {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.group").await?;
        let group = args.get_value("group_name");
        let node = args.get_value("node");
        let value = args.get_value("value");

        match (group, node, value) {
            (Arg::Simple(group_str), Arg::Simple(node), Arg::Bool(value)) => {
                if let Some(mut group) = self.plugin_data.get_group(&group_str) {
                    group.set_permission(&node, value);

                    sender.send_message(lang.message(
                        "group.permission.set",
                        &[
                            ("node", &node),
                            ("group", &group_str),
                            ("value", &lang.permission_value(value)),
                        ],
                    ));

                    self.plugin_data
                        .save_group(&group_str, &group)
                        .expect("failed to save group");

                    // update permission for all online players in group
                    update_player_permissions(
                        Arc::clone(&self.plugin_data),
                        server.get_all_players().iter().collect::<Vec<&Player>>(),
                    )
                    .await;

                    return Ok(1);
                }

                Err(lang.error("error.invalid_group"))
            }
            _ => Err(lang.error("error.invalid_arguments")),
        }
    }
}

struct SetGroupPermissionTemp {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for SetGroupPermissionTemp {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.group").await?;
        let (group, node, value, seconds) = (
            args.get_value("group_name"),
            args.get_value("node"),
            args.get_value("value"),
            args.get_value("seconds"),
        );
        let (
            Arg::Simple(group),
            Arg::Simple(node),
            Arg::Bool(value),
            Arg::Num(Ok(Number::Int32(seconds))),
        ) = (group, node, value, seconds)
        else {
            return Err(lang.error("error.invalid_arguments"));
        };
        let Some(mut group_data) = self.plugin_data.get_group(&group) else {
            return Err(lang.error("error.invalid_group"));
        };
        group_data.set_node(
            &node,
            assignment(value, Some(i64::from(seconds)), Default::default()),
        );
        self.plugin_data
            .save_group(&group, &group_data)
            .map_err(|e| {
                CommandError::CommandFailed(pumpkin_plugin_api::TextComponent::text(&e.to_string()))
            })?;
        update_player_permissions(
            Arc::clone(&self.plugin_data),
            server.get_all_players().iter().collect(),
        )
        .await;
        sender.send_message(pumpkin_plugin_api::TextComponent::text(&format!(
            "Set temporary permission {node} on {group}."
        )));
        Ok(1)
    }
}

struct SetGroupPermissionContext {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

struct SetGroupWildcard {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

struct SetGroupRaw {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

struct SetGroupContextRaw {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for SetGroupContextRaw {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        let (Arg::Simple(group), Arg::Simple(raw)) =
            (args.get_value("group_name"), args.get_value("assignment"))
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
        let Some(mut group_data) = self.plugin_data.get_group(&group) else {
            return Err(lang.error("error.invalid_group"));
        };
        group_data.set_node(node, assignment(value, None, parse_contexts(&context)));
        self.plugin_data
            .save_group(&group, &group_data)
            .map_err(|e| {
                CommandError::CommandFailed(pumpkin_plugin_api::TextComponent::text(&e.to_string()))
            })?;
        update_player_permissions(
            Arc::clone(&self.plugin_data),
            server.get_all_players().iter().collect(),
        )
        .await;
        sender.send_message(pumpkin_plugin_api::TextComponent::text(&format!(
            "Set contextual permission {node} on {group}."
        )));
        Ok(1)
    }
}

impl CommandHandler for SetGroupRaw {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        let (Arg::Simple(group), Arg::Simple(raw)) =
            (args.get_value("group_name"), args.get_value("assignment"))
        else {
            return Err(lang.error("error.invalid_arguments"));
        };
        let Some((node, value)) = raw.rsplit_once(' ') else {
            return Err(lang.error("error.invalid_arguments"));
        };
        let Ok(value) = value.parse::<bool>() else {
            return Err(lang.error("error.invalid_arguments"));
        };
        let Some(mut group_data) = self.plugin_data.get_group(&group) else {
            return Err(lang.error("error.invalid_group"));
        };
        group_data.set_permission(node, value);
        self.plugin_data
            .save_group(&group, &group_data)
            .map_err(|e| {
                CommandError::CommandFailed(pumpkin_plugin_api::TextComponent::text(&e.to_string()))
            })?;
        update_player_permissions(
            Arc::clone(&self.plugin_data),
            server.get_all_players().iter().collect(),
        )
        .await;
        sender.send_message(pumpkin_plugin_api::TextComponent::text(&format!(
            "Set raw permission {node} on {group} to {value}."
        )));
        Ok(1)
    }
}

impl CommandHandler for SetGroupWildcard {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.group").await?;
        let (Arg::Simple(group), Arg::Simple(prefix), Arg::Bool(value)) = (
            args.get_value("group_name"),
            args.get_value("node"),
            args.get_value("value"),
        ) else {
            return Err(lang.error("error.invalid_arguments"));
        };
        let Some(mut group_data) = self.plugin_data.get_group(&group) else {
            return Err(lang.error("error.invalid_group"));
        };
        let node = format!("{}.*", prefix.trim_end_matches(".*"));
        group_data.set_permission(&node, value);
        self.plugin_data
            .save_group(&group, &group_data)
            .map_err(|e| {
                CommandError::CommandFailed(pumpkin_plugin_api::TextComponent::text(&e.to_string()))
            })?;
        update_player_permissions(
            Arc::clone(&self.plugin_data),
            server.get_all_players().iter().collect(),
        )
        .await;
        sender.send_message(pumpkin_plugin_api::TextComponent::text(&format!(
            "Set wildcard permission {node} on {group}."
        )));
        Ok(1)
    }
}

impl CommandHandler for SetGroupPermissionContext {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.group").await?;
        let (group, node, value, context) = (
            args.get_value("group_name"),
            args.get_value("node"),
            args.get_value("value"),
            args.get_value("context"),
        );
        let (Arg::Simple(group), Arg::Simple(node), Arg::Bool(value), Arg::Simple(context)) =
            (group, node, value, context)
        else {
            return Err(lang.error("error.invalid_arguments"));
        };
        let Some(mut group_data) = self.plugin_data.get_group(&group) else {
            return Err(lang.error("error.invalid_group"));
        };
        group_data.set_node(&node, assignment(value, None, parse_contexts(&context)));
        self.plugin_data
            .save_group(&group, &group_data)
            .map_err(|e| {
                CommandError::CommandFailed(pumpkin_plugin_api::TextComponent::text(&e.to_string()))
            })?;
        update_player_permissions(
            Arc::clone(&self.plugin_data),
            server.get_all_players().iter().collect(),
        )
        .await;
        sender.send_message(pumpkin_plugin_api::TextComponent::text(&format!(
            "Set contextual permission {node} on {group}."
        )));
        Ok(1)
    }
}
