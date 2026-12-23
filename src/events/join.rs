// events/join.rs

use std::sync::Arc;

use pumpkin_plugin_api::{
    events::{EventHandler, EventRef, PlayerJoinEvent},
    server::Server,
};

use crate::{data::PluginData, utils::update_player_permissions};

pub struct PlayerJoinHandler {
    pub plugin_data: Arc<PluginData>,
}

impl EventHandler<PlayerJoinEvent> for PlayerJoinHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerJoinEvent>) {
        let Ok(event) = event.get() else {
            tracing::error!("Could not read the player join event");
            return;
        };
        update_player_permissions(Arc::clone(&self.plugin_data), vec![&event.player]).await;
    }
}
