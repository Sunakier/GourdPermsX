use std::fs::{self, OpenOptions};
use std::io::Write;
use tracing::error;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct PluginConfig {}

impl PluginConfig {
    pub fn new() -> Self {
        Self {}
    }

    pub fn read(&self) -> Result<PluginConfig, String> {
        match fs::read_to_string("plugins/gourd_perms/config.json") {
            Ok(content) => {
                match serde_json::from_str::<PluginConfig>(&content) {
                    Ok(new_config) => return Ok(new_config),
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
            Ok(new_config) => *self = new_config,
            Err(err) => error!("{}", err),
        }
    }

    pub fn save(&self) {
        match OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open("plugins/gourd_perms/config.json")
        {
            Ok(mut config_file) => match serde_json::to_string_pretty(self) {
                Ok(json_str) => {
                    if let Err(err) = config_file.write_all(json_str.as_bytes()) {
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
