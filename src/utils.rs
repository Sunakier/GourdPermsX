use std::sync::Arc;

use pumpkin_plugin_api::{
    player::Uuid as PlayerUuid,
    server::{Player, Server},
};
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

        // sort by group priority, ascending
        let mut player_groups = player_data
            .groups
            .clone()
            .into_iter()
            .map(|v| plugin_data.get_group(&v).expect("could not find group"))
            .collect::<Vec<Group>>();
        player_groups.sort_by_key(|a| a.weight);

        info!(
            "player_groups order: {:?}",
            player_groups
                .iter()
                .map(|g| (g.name.clone(), g.weight))
                .collect::<Vec<_>>()
        );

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
