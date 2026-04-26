use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata,
    events::EventPriority,
    permission::{Permission, PermissionDefault, PermissionLevel},
};
use tracing::info;

use crate::{
    commands::{
        check_permission::check_permission_command,
        group::{
            add_to_group::add_to_group_command,
            check_group_permission::check_group_permission_command,
            create_group::create_group_command, delete_group::delete_group_command,
            list_group_permissions::list_group_permissions_command,
            list_groups::list_groups_command, remove_from_group::remove_from_group_command,
            set_group_permission::set_group_permission_command,
            unset_group_permission::unset_group_permission_command,
        },
        list_permissions::list_permissions_command,
        set_permission::set_permission_command,
        unset_permission::unset_permission_command,
    },
    config::PluginConfig,
    data::PluginData,
    events::join::PlayerJoinHandler,
};

mod commands;
mod config;
mod data;
mod events;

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
            dependencies: Vec::new(),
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
            node: "gourd_perms:set_permission".into(),
            description: "Sets a permission node's value on a player.".into(),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: Vec::new(),
        })?;

        context.register_permission(&Permission {
            node: "gourd_perms:unset_permission".into(),
            description: "Removes a set permission node from a player.".into(),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: Vec::new(),
        })?;

        context.register_permission(&Permission {
            node: "gourd_perms:check_permission".into(),
            description: "Checks the value of a player's permission node.".into(),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: Vec::new(),
        })?;

        context.register_permission(&Permission {
            node: "gourd_perms:set_group_permission".into(),
            description: "Sets a permission node's value on a group.".into(),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: Vec::new(),
        })?;

        context.register_permission(&Permission {
            node: "gourd_perms:unset_group_permission".into(),
            description: "Removes a set permission node from a group.".into(),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: Vec::new(),
        })?;

        context.register_permission(&Permission {
            node: "gourd_perms:check_group_permission".into(),
            description: "Checks the value of a group's permission node.".into(),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: Vec::new(),
        })?;

        context.register_permission(&Permission {
            node: "gourd_perms:add_to_group".into(),
            description: "Adds a player to a group.".into(),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: Vec::new(),
        })?;

        context.register_permission(&Permission {
            node: "gourd_perms:remove_from_group".into(),
            description: "Removes a player from a group.".into(),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: Vec::new(),
        })?;

        context.register_permission(&Permission {
            node: "gourd_perms:create_group".into(),
            description: "Creates a group with a specified name and weight.".into(),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: Vec::new(),
        })?;

        context.register_permission(&Permission {
            node: "gourd_perms:delete_group".into(),
            description: "Deletes an existing group.".into(),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: Vec::new(),
        })?;

        context.register_permission(&Permission {
            node: "gourd_perms:list_permissions".into(),
            description: "Lists a player's permissions.".into(),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: Vec::new(),
        })?;

        context.register_permission(&Permission {
            node: "gourd_perms:list_group_permissions".into(),
            description: "Lists a group's permissions.".into(),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: Vec::new(),
        })?;

        context.register_permission(&Permission {
            node: "gourd_perms:list_groups".into(),
            description: "Lists all groups and their weights.".into(),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: Vec::new(),
        })?;

        context.register_permission(&Permission {
            node: "gourd_perms:list_player_groups".into(),
            description: "Lists all groups added to a player.".into(),
            default: PermissionDefault::Op(PermissionLevel::Four),
            children: Vec::new(),
        })?;

        context.register_command(
            set_permission_command(Arc::clone(&self.data)),
            "gourd_perms:set_permission",
        );
        context.register_command(
            unset_permission_command(Arc::clone(&self.data)),
            "gourd_perms:unset_permission",
        );
        context.register_command(check_permission_command(), "gourd_perms:check_permission");
        context.register_command(
            check_group_permission_command(Arc::clone(&self.data)),
            "gourd_perms:check_group",
        );
        context.register_command(
            set_group_permission_command(Arc::clone(&self.data)),
            "gourd_perms:set_group",
        );
        context.register_command(
            unset_group_permission_command(Arc::clone(&self.data)),
            "gourd_perms:unset_group",
        );
        context.register_command(
            add_to_group_command(Arc::clone(&self.data)),
            "gourd_perms:add_to_group",
        );
        context.register_command(
            remove_from_group_command(Arc::clone(&self.data)),
            "gourd_perms:remove_from_group",
        );
        context.register_command(
            create_group_command(Arc::clone(&self.data)),
            "gourd_perms:create_group",
        );
        context.register_command(
            delete_group_command(Arc::clone(&self.data)),
            "gourd_perms:delete_group",
        );
        context.register_command(
            list_permissions_command(Arc::clone(&self.data)),
            "gourd_perms:list_permissions",
        );
        context.register_command(
            list_group_permissions_command(Arc::clone(&self.data)),
            "gourd_perms:list_group_permissions",
        );
        context.register_command(
            list_groups_command(Arc::clone(&self.data)),
            "gourd_perms:list_groups",
        );
        //context.register_command(list_player_groups(), "gourd_perms:list_player_groups");

        Ok(())
    }

    fn on_unload(&mut self, _context: Context) -> pumpkin_plugin_api::Result<()> {
        info!("Gourd Perms for PumpkinMC unloaded. Goodbye!");
        Ok(())
    }
}

pumpkin_plugin_api::register_plugin!(PermsPlugin);
