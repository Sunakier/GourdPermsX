use std::fs::{self, OpenOptions};
use std::io::Write;
use tracing::error;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Group {
    pub name: String,
    // all rank-specific permission nodes
    pub permissions: Vec<(String, bool)>,
    // priority over other groups (higher weight is more priority)
    pub weight: u16,
    // whether the group was added to a player because it is default.
    //added_as_default: bool,
}

impl Group {
    pub fn has_permission_set(&self, node: &str) -> Option<bool> {
        for permission in self.permissions.iter() {
            if &permission.0 == node {
                return Some(permission.1);
            }
        }

        None
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Player {
    uuid: String,
    ranks: Vec<Group>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PluginData {
    players: Vec<Player>,
    groups: Vec<Group>,
    //default_groups: Vec<Group>,
}

impl PluginData {
    pub fn new() -> Self {
        Self {
            players: Vec::new(),
            groups: Vec::new(),
            //default_groups: Vec::new(),
        }
    }

    pub fn read(&self) -> Result<PluginData, String> {
        match fs::read_to_string("plugins/gourd_perms/data.json") {
            Ok(content) => {
                match serde_json::from_str::<PluginData>(&content) {
                    Ok(new_data) => return Ok(new_data),
                    Err(err) => return Err(err.to_string()),
                };
            }
            Err(err) => {
                return Err(err.to_string());
            }
        };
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

    pub fn get_group(&self, group_name: &str) -> Option<Group> {
        for group in self.groups.iter() {
            if group.name == group_name {
                return Some(group.clone());
            }
        }

        None
    }
}
