// utils.rs

use std::{collections::HashMap, sync::Arc};

use crate::data::{Group, Player as PlayerData, PluginData};
use pumpkin_plugin_api::Player;
use tracing::info;

// a player's groups sorted by their weight, ascending, with name as a tiebreaker
pub fn effective_groups(plugin_data: &PluginData, player_data: &PlayerData) -> Vec<Group> {
    let mut groups: HashMap<String, Group> = HashMap::new();

    // implicit default groups
    for g in plugin_data.get_default_groups() {
        groups.insert(g.name.clone(), g);
    }

    // explicit groups
    for name in &player_data.groups {
        if let Some(g) = plugin_data.get_group(name) {
            groups.insert(g.name.clone(), g);
        }
    }

    let mut sorted: Vec<Group> = groups.into_values().collect();
    sorted.sort_by(|a, b| a.weight.cmp(&b.weight).then_with(|| a.name.cmp(&b.name)));
    sorted
}

pub fn update_player_permissions(plugin_data: Arc<PluginData>, players: Vec<&Player>) {
    for player in players {
        let player_data = plugin_data
            .get_player(&player.get_id().to_string())
            .unwrap_or_else(|| {
                plugin_data
                    .add_player(&player.get_id().to_string())
                    .expect("failed to add player")
            });

        // TODO: uncomment when player.clear_permissions() pull request is accepted
        //player.clear_permissions();

        for group in effective_groups(&plugin_data, &player_data) {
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

#[derive(Default, Debug)]
pub struct ResolvedMeta {
    pub prefix: Option<String>,
    pub suffix: Option<String>,
    pub values: HashMap<String, String>,
}

// first group meta is applied, then player-specific ones to overwrite
pub fn resolve_meta(plugin_data: &PluginData, player_data: &PlayerData) -> ResolvedMeta {
    let mut out = ResolvedMeta::default();

    for group in effective_groups(plugin_data, player_data) {
        if let Some(p) = &group.meta.prefix {
            out.prefix = Some(p.clone());
        }
        if let Some(s) = &group.meta.suffix {
            out.suffix = Some(s.clone());
        }
        out.values.extend(group.meta.values.clone());
    }

    if let Some(p) = &player_data.meta.prefix {
        out.prefix = Some(p.clone());
    }
    if let Some(s) = &player_data.meta.suffix {
        out.suffix = Some(s.clone());
    }
    out.values.extend(player_data.meta.values.clone());

    out
}
