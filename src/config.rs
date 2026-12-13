// config.rs

use std::fs::{self, OpenOptions};
use std::io::Write;
use tracing::error;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct PluginConfig {
    #[serde(skip)]
    pub config_path: String,
    pub color: ColorConfig,
    pub chat: ChatConfig,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ColorConfig {
    pub brand: String,
    pub primary: String,
    pub secondary: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ChatConfig {
    pub handle_chat_formatting: bool,
    pub message_template: String,
}

impl PluginConfig {
    pub fn new(config_path: String) -> Self {
        Self {
            config_path,
            color: ColorConfig {
                brand: "#fc0a6f".to_string(),
                primary: "#fcbde3".to_string(),
                secondary: "#aa37fc".to_string(),
            },
            chat: ChatConfig {
                handle_chat_formatting: false,
                message_template: "%PREFIX%%USER%%SUFFIX%&r: %MSG%".to_string(),
            },
        }
    }

    pub fn read(&self) -> Result<PluginConfig, String> {
        match fs::read_to_string(&self.config_path) {
            Ok(content) => match toml::from_str::<PluginConfig>(&content) {
                Ok(mut new_config) => {
                    new_config.config_path = self.config_path.clone();
                    Ok(new_config)
                }
                Err(err) => Err(err.to_string()),
            },
            Err(err) => Err(err.to_string()),
        }
    }

    pub fn read_and_update(&mut self) {
        match self.read() {
            Ok(new_config) => *self = new_config,
            Err(err) => error!("{}", err),
        }
    }

    pub fn write(&self) {
        match OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&self.config_path)
        {
            Ok(mut config_file) => match toml::to_string_pretty(self) {
                Ok(toml_str) => {
                    if let Err(err) = config_file.write_all(toml_str.as_bytes()) {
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
