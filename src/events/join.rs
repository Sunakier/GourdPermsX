// events/join.rs

use std::sync::Arc;

use pumpkin_plugin_api::{
    events::{EventData, EventHandler, PlayerJoinEvent},
    server::Server,
};

use crate::{
    data::{Group, PluginData},
    utils::{puuid_to_string, update_player_permissions},
};

pub struct PlayerJoinHandler {
    pub plugin_data: Arc<PluginData>,
}

impl EventHandler<PlayerJoinEvent> for PlayerJoinHandler {
    fn handle(
        &self,
        _server: Server,
        event: EventData<PlayerJoinEvent>,
    ) -> EventData<PlayerJoinEvent> {
        update_player_permissions(Arc::clone(&self.plugin_data), vec![&event.player]);

        event
    }
}
