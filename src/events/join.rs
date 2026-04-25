use pumpkin_plugin_api::{
    events::{EventData, EventHandler, PlayerJoinEvent},
    server::Server,
};

use crate::data::PluginData;

pub struct PlayerJoinHandler;

impl EventHandler<PlayerJoinEvent> for PlayerJoinHandler {
    fn handle<'a>(
        &'a self,
        server: Server,
        mut event: EventData<PlayerJoinEvent>,
    ) -> EventData<PlayerJoinEvent> {
        let mut plugin_data = PluginData::new();
        plugin_data.read_and_update();

        if let Some(player_data) = plugin_data.get_player(&event.player.get_id()) {
            for (permission, value) in player_data.permissions.iter() {
                event.player.set_permission(permission, *value);
            }
        };

        event
    }
}
