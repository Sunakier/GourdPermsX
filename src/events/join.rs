use pumpkin_plugin_api::{
    events::{EventData, EventHandler, PlayerJoinEvent},
    server::Server,
};

use crate::data::{Group, PluginData};

pub struct PlayerJoinHandler;

impl EventHandler<PlayerJoinEvent> for PlayerJoinHandler {
    fn handle<'a>(
        &'a self,
        _server: Server,
        event: EventData<PlayerJoinEvent>,
    ) -> EventData<PlayerJoinEvent> {
        let mut plugin_data = PluginData::new();
        plugin_data.read_and_update();

        if let None = plugin_data.players.get(&event.player.get_id()) {
            plugin_data.add_player(event.player.get_id());
        }

        if let Some(player_data) = plugin_data.players.get_mut(&event.player.get_id()) {
            for (permission, value) in player_data.permissions.iter() {
                event.player.set_permission(permission, *value);
            }

            // sort by group priority, ascending
            let mut player_groups = player_data
                .groups
                .clone()
                .into_iter()
                .collect::<Vec<(String, Group)>>();
            player_groups.sort_by(|a, b| a.1.weight.cmp(&b.1.weight));

            for (_name, group) in player_groups {
                for (permission, value) in group.permissions.iter() {
                    event.player.set_permission(permission, *value);
                }
            }
        };

        event
    }
}
