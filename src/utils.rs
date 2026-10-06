// utils.rs

use std::{collections::HashMap, sync::Arc};

use pumpkin_plugin_api::{player::Uuid as PlayerUuid, server::Player};
use tracing::info;
use uuid::Uuid;

use crate::data::{Group, PluginData};

pub fn puuid_to_string(player_uuid: PlayerUuid) -> String {
    Uuid::from_u64_pair(player_uuid.high, player_uuid.low).to_string()
}

pub fn update_player_permissions(plugin_data: Arc<PluginData>, players: Vec<&Player>) {
    for player in players {
        let player_data = plugin_data
            .get_player(&puuid_to_string(player.get_id()))
            .unwrap_or_else(|| {
                plugin_data
                    .add_player(&puuid_to_string(player.get_id()))
                    .expect("failed to add player")
            });

        let mut groups: HashMap<String, Group> = HashMap::new();

        // add implicit default groups
        for g in plugin_data.get_default_groups() {
            groups.insert(g.name.clone(), g);
        }

        // add explicit groups
        for name in &player_data.groups {
            if let Some(g) = plugin_data.get_group(name) {
                groups.insert(g.name.clone(), g);
            }
        }

        let mut player_groups: Vec<Group> = groups.into_values().collect();
        // sort groups by their weight, ascending, with name as a tiebreaker
        player_groups.sort_by(|a, b| a.weight.cmp(&b.weight).then_with(|| a.name.cmp(&b.name)));

        // TODO: uncomment when player.clear_permissions() pull request is accepted
        //player.clear_permissions();

        for group in player_groups {
            for (permission, value) in group.permissions.iter() {
                info!(
                    "Applying {:?} = {} (group weight {})",
                    permission, value, group.weight
                );
                player.set_permission(permission, *value);
            }
        }

        for (permission, value) in player_data.permissions.iter() {
            player.set_permission(permission, *value);
        }
    }
}
