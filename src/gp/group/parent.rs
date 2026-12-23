use std::{
    collections::HashSet,
    sync::{Arc, RwLock},
};

use pumpkin_plugin_api::{
    TextComponent,
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::Server,
};

use crate::{
    config::PluginConfig, data::PluginData, language::Language, utils::update_player_permissions,
};

pub fn parent_cmd(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut parent = CommandNode::literal("parent");
    parent = parent.then(CommandNode::literal("add").then(
        CommandNode::argument("parent", &ArgumentType::String(StringType::SingleWord)).execute(
            AddParent {
                plugin_data: Arc::clone(&plugin_data),
                plugin_config: Arc::clone(&plugin_config),
            },
        ),
    ));
    parent = parent.then(CommandNode::literal("remove").then(
        CommandNode::argument("parent", &ArgumentType::String(StringType::SingleWord)).execute(
            RemoveParent {
                plugin_data: Arc::clone(&plugin_data),
                plugin_config: Arc::clone(&plugin_config),
            },
        ),
    ));
    parent.then(CommandNode::literal("list").execute(ListParents {
        plugin_data,
        plugin_config,
    }))
}

fn reaches(data: &PluginData, current: &str, target: &str, seen: &mut HashSet<String>) -> bool {
    if current == target {
        return true;
    }
    if !seen.insert(current.to_string()) {
        return false;
    }
    data.get_group(current).is_some_and(|group| {
        group
            .parents
            .iter()
            .any(|parent| reaches(data, parent, target, seen))
    })
}

struct AddParent {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for AddParent {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.group").await?;
        let group = args.get_value("group_name");
        let parent = args.get_value("parent");
        let (Arg::Simple(group), Arg::Simple(parent)) = (group, parent) else {
            return Err(lang.error("error.invalid_arguments"));
        };
        let Some(mut child) = self.plugin_data.get_group(&group) else {
            return Err(lang.error("error.invalid_group"));
        };
        if self.plugin_data.get_group(&parent).is_none() || group == parent {
            sender.send_message(TextComponent::text("Invalid parent group."));
            return Ok(0);
        }
        if reaches(&self.plugin_data, &parent, &group, &mut HashSet::new()) {
            sender.send_message(TextComponent::text(
                "Parent would create an inheritance cycle.",
            ));
            return Ok(0);
        }
        if !child.parents.contains(&parent) {
            child.parents.push(parent.clone());
            self.plugin_data
                .save_group(&group, &child)
                .map_err(|e| CommandError::CommandFailed(TextComponent::text(&e.to_string())))?;
        }
        update_player_permissions(
            Arc::clone(&self.plugin_data),
            server.get_all_players().iter().collect(),
        )
        .await;
        sender.send_message(TextComponent::text(&format!(
            "Group {group} now inherits {parent}."
        )));
        Ok(1)
    }
}

struct RemoveParent {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for RemoveParent {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.group").await?;
        let group = args.get_value("group_name");
        let parent = args.get_value("parent");
        let (Arg::Simple(group), Arg::Simple(parent)) = (group, parent) else {
            return Err(lang.error("error.invalid_arguments"));
        };
        let Some(mut child) = self.plugin_data.get_group(&group) else {
            return Err(lang.error("error.invalid_group"));
        };
        child.parents.retain(|entry| entry != &parent);
        self.plugin_data
            .save_group(&group, &child)
            .map_err(|e| CommandError::CommandFailed(TextComponent::text(&e.to_string())))?;
        update_player_permissions(
            Arc::clone(&self.plugin_data),
            server.get_all_players().iter().collect(),
        )
        .await;
        sender.send_message(TextComponent::text(&format!(
            "Group {group} no longer inherits {parent}."
        )));
        Ok(1)
    }
}

struct ListParents {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}

impl CommandHandler for ListParents {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.group").await?;
        let Arg::Simple(group) = args.get_value("group_name") else {
            return Err(lang.error("error.invalid_arguments"));
        };
        let Some(group_data) = self.plugin_data.get_group(&group) else {
            return Err(lang.error("error.invalid_group"));
        };
        let parents = if group_data.parents.is_empty() {
            "(none)".to_string()
        } else {
            group_data.parents.join(", ")
        };
        sender.send_message(TextComponent::text(&format!(
            "Group {group} parents: {parents}"
        )));
        Ok(1)
    }
}
