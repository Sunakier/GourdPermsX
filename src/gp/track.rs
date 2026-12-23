use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    TextComponent,
    command::{CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::{Arg, ArgumentType, StringType},
    commands::CommandHandler,
    server::Server,
};

use crate::{
    config::PluginConfig,
    data::{PluginData, Track},
    language::Language,
};

pub fn track_command(
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
) -> CommandNode {
    let mut root = CommandNode::literal("track");
    root = root.then(CommandNode::literal("create").then(
        CommandNode::argument("track", &ArgumentType::String(StringType::SingleWord)).execute(
            CreateTrack {
                plugin_data: Arc::clone(&plugin_data),
                plugin_config: Arc::clone(&plugin_config),
            },
        ),
    ));
    let mut append = CommandNode::literal("append");
    let track = CommandNode::argument("track", &ArgumentType::String(StringType::SingleWord));
    append = append.then(track.then(
        CommandNode::argument("group", &ArgumentType::String(StringType::SingleWord)).execute(
            AppendTrack {
                plugin_data: Arc::clone(&plugin_data),
                plugin_config: Arc::clone(&plugin_config),
            },
        ),
    ));
    root = root.then(append);
    let mut remove = CommandNode::literal("remove");
    let track = CommandNode::argument("track", &ArgumentType::String(StringType::SingleWord));
    remove = remove.then(track.then(
        CommandNode::argument("group", &ArgumentType::String(StringType::SingleWord)).execute(
            RemoveTrack {
                plugin_data: Arc::clone(&plugin_data),
                plugin_config: Arc::clone(&plugin_config),
            },
        ),
    ));
    root = root.then(remove);
    root.then(CommandNode::literal("list").execute(ListTracks { plugin_data }))
}

struct CreateTrack {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}
impl CommandHandler for CreateTrack {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        let Arg::Simple(name) = args.get_value("track") else {
            return Err(lang.error("error.invalid_arguments"));
        };
        if self.plugin_data.get_track(&name).is_some() {
            sender.send_message(TextComponent::text("Track already exists."));
            return Ok(0);
        }
        self.plugin_data
            .save_track(&Track {
                name: name.clone(),
                groups: Vec::new(),
            })
            .map_err(|e| CommandError::CommandFailed(TextComponent::text(&e.to_string())))?;
        sender.send_message(TextComponent::text(&format!("Created track {name}.")));
        Ok(1)
    }
}

struct AppendTrack {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}
impl CommandHandler for AppendTrack {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        let (Arg::Simple(track), Arg::Simple(group)) =
            (args.get_value("track"), args.get_value("group"))
        else {
            return Err(lang.error("error.invalid_arguments"));
        };
        if self.plugin_data.get_group(&group).is_none() {
            return Err(lang.error("error.invalid_group"));
        }
        let Some(mut data) = self.plugin_data.get_track(&track) else {
            sender.send_message(TextComponent::text("Track does not exist."));
            return Ok(0);
        };
        if !data.groups.contains(&group) {
            data.groups.push(group.clone());
        }
        self.plugin_data
            .save_track(&data)
            .map_err(|e| CommandError::CommandFailed(TextComponent::text(&e.to_string())))?;
        sender.send_message(TextComponent::text(&format!(
            "Appended {group} to track {track}."
        )));
        Ok(1)
    }
}

struct RemoveTrack {
    plugin_data: Arc<PluginData>,
    plugin_config: Arc<RwLock<PluginConfig>>,
}
impl CommandHandler for RemoveTrack {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        let lang = Language::for_sender(&sender, &self.plugin_config);
        let (Arg::Simple(track), Arg::Simple(group)) =
            (args.get_value("track"), args.get_value("group"))
        else {
            return Err(lang.error("error.invalid_arguments"));
        };
        let Some(mut data) = self.plugin_data.get_track(&track) else {
            sender.send_message(TextComponent::text("Track does not exist."));
            return Ok(0);
        };
        data.groups.retain(|entry| entry != &group);
        self.plugin_data
            .save_track(&data)
            .map_err(|e| CommandError::CommandFailed(TextComponent::text(&e.to_string())))?;
        sender.send_message(TextComponent::text(&format!(
            "Removed {group} from track {track}."
        )));
        Ok(1)
    }
}

struct ListTracks {
    plugin_data: Arc<PluginData>,
}
impl CommandHandler for ListTracks {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        crate::utils::require_command_permission(&sender, "GourdPermsX:command.track").await?;
        let tracks = self.plugin_data.get_all_tracks().unwrap_or_default();
        let text = if tracks.is_empty() {
            "Tracks: (none)".to_string()
        } else {
            tracks
                .into_iter()
                .map(|track| format!("{}=[{}]", track.name, track.groups.join(",")))
                .collect::<Vec<_>>()
                .join("; ")
        };
        sender.send_message(TextComponent::text(&text));
        Ok(1)
    }
}
