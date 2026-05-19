use std::sync::{Arc, RwLock};

use pumpkin_plugin_api::{
    events::{EventData, EventHandler, PlayerJoinEvent},
    server::Server,
};

use crate::{
    data::{Group, PluginData},
    utils::puuid_to_string,
};

pub struct PlayerJoinHandler {
    pub plugin_data: Arc<RwLock<PluginData>>,
}

impl EventHandler<PlayerJoinEvent> for PlayerJoinHandler {
    fn handle(
        &self,
        _server: Server,
        event: EventData<PlayerJoinEvent>,
    ) -> EventData<PlayerJoinEvent> {
        let mut plugin_data = self.plugin_data.write().unwrap();

        if !plugin_data
            .players
            .contains_key(&puuid_to_string(event.player.get_id()))
        {
            plugin_data.add_player(puuid_to_string(event.player.get_id()));
        }

        if let Some(player_data) = plugin_data
            .players
            .get_mut(&puuid_to_string(event.player.get_id()))
        {
            // sort by group priority, ascending
            let mut player_groups = player_data
                .groups
                .clone()
                .into_iter()
                .collect::<Vec<(String, Group)>>();
            player_groups.sort_by_key(|a| a.1.weight);

            // give player all permissions from groups
            for (_name, group) in player_groups {
                for (permission, value) in group.permissions.iter() {
                    event.player.set_permission(permission, *value);
                }
            }

            // give player all player-specific permissions
            for (permission, value) in player_data.permissions.iter() {
                event.player.set_permission(permission, *value);
            }
        };

        event
    }
}
