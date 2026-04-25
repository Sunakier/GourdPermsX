use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use tracing::error;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Group {
    pub name: String,
    // all rank-specific permission nodes
    pub permissions: HashMap<String, bool>,
    // priority over other groups (higher weight is more priority)
    pub weight: u16,
    // whether the group was added to a player because it is default.
    //added_as_default: bool,
}

impl Group {
    pub fn set_permission(&mut self, node: &str, value: bool) {
        self.permissions.insert(node.to_string(), value);
    }

    pub fn unset_permission(&mut self, node: &str) {
        self.permissions.remove(node);
    }

    pub fn has_permission_set(&self, node: &str) -> Option<bool> {
        self.permissions.get(node).copied()
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct Player {
    pub groups: HashMap<String, Group>,
    pub permissions: HashMap<String, bool>,
}

impl Player {
    pub fn add_to_group(&mut self, group: Group) {
        self.groups.insert(group.name.clone(), group);
    }

    pub fn remove_from_group(&mut self, group: Group) {
        self.groups.remove(&group.name);
    }

    pub fn set_permission(&mut self, node: &str, value: bool) {
        self.permissions.insert(node.to_string(), value);
    }

    pub fn unset_permission(&mut self, node: &str) {
        self.permissions.remove(node);
    }

    pub fn has_permission_set(&self, node: &str) -> Option<bool> {
        self.permissions.get(node).copied()
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PluginData {
    players: HashMap<String, Player>,
    groups: HashMap<String, Group>,
    //default_groups: Vec<Group>,
}

impl PluginData {
    pub fn new() -> Self {
        Self {
            players: HashMap::new(),
            groups: HashMap::new(),
            //default_groups: Vec::new(),
        }
    }

    pub fn read(&self) -> Result<PluginData, String> {
        match fs::read_to_string("plugins/gourd_perms/data.json") {
            Ok(content) => match serde_json::from_str::<PluginData>(&content) {
                Ok(new_data) => Ok(new_data),
                Err(err) => Err(err.to_string()),
            },
            Err(err) => Err(err.to_string()),
        }
    }

    pub fn read_and_update(&mut self) {
        match self.read() {
            Ok(new_data) => *self = new_data,
            Err(err) => error!("{}", err),
        }
    }

    pub fn save(&self) {
        match OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open("plugins/gourd_perms/data.json")
        {
            Ok(mut data_file) => match serde_json::to_string_pretty(self) {
                Ok(json_str) => {
                    if let Err(err) = data_file.write_all(json_str.as_bytes()) {
                        error!("{}", err.to_string());
                    }
                }
                Err(err) => {
                    error!("{}", err.to_string());
                }
            },
            Err(err) => {
                error!("{}", err.to_string());
            }
        }
    }

    pub fn add_player(&mut self, player_uuid: String) {
        self.players.insert(player_uuid, Player::default());
        self.save();
    }

    pub fn get_player(&self, player_uuid: &str) -> Option<Player> {
        self.players.get(player_uuid).cloned()
    }

    pub fn get_group(&self, group_name: &str) -> Option<Group> {
        self.groups.get(group_name).cloned()
    }
}
