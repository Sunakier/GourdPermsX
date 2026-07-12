use std::sync::Arc;

use pumpkin_plugin_api::{
    events::{EventData, EventHandler, PlayerJoinEvent},
    server::Server,
};

use crate::{
    data::{Group, PluginData},
    utils::puuid_to_string,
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
        let uid = puuid_to_string(event.player.get_id());
        let player_data = self.plugin_data.get_player(&uid).unwrap_or_else(|| {
            self.plugin_data
                .add_player(&uid)
                .expect("failed to add player")
        });

        // sort by group priority, ascending
        let mut player_groups = player_data
            .groups
            .clone()
            .into_iter()
            .map(|v| {
                self.plugin_data
                    .get_group(&v)
                    .expect(&format!("could not find group with name {v}"))
            })
            .collect::<Vec<Group>>();
        player_groups.sort_by_key(|a| a.weight);

        // give player all permissions from groups
        for group in player_groups {
            for (permission, value) in group.permissions.iter() {
                event.player.set_permission(permission, *value);
            }
        }

        // give player all player-specific permissions
        for (permission, value) in player_data.permissions.iter() {
            event.player.set_permission(permission, *value);
        }

        event
    }
}
