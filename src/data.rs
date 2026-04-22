use std::fs::{self, OpenOptions};
use std::io::Write;
use tracing::error;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct Group {
    name: String,
    // all rank-specific permission nodes
    permissions: Vec<String>,
    // priority over other groups (higher weight is more priority)
    weight: u16,
    // whether the group was added to a player because it is default.
    //added_as_default: bool,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Player {
    uuid: String,
    ranks: Vec<Group>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct PluginData {
    players: Vec<Player>,
    //default_groups: Vec<Group>,
}

impl PluginData {
    pub fn new() -> Self {
        Self {
            players: Vec::new(),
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
}
