use std::{
    collections::{BTreeMap, HashMap, HashSet},
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use crate::data::{Group, PermissionNode, Player as PlayerData, PluginData};
use pumpkin_plugin_api::{
    Player,
    command::{CommandError, CommandSender},
};

pub fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs() as i64)
}

pub fn offline_player_id(name: &str) -> String {
    format!("offline:{}", name.to_lowercase())
}

pub fn parse_contexts(raw: &str) -> BTreeMap<String, String> {
    raw.split(',')
        .filter_map(|entry| {
            let (key, value) = entry.trim().split_once('=')?;
            let key = key.trim().to_lowercase();
            let value = value.trim().to_lowercase();
            (!key.is_empty() && !value.is_empty()).then_some((key, value))
        })
        .collect()
}

pub async fn require_command_permission(
    sender: &CommandSender,
    node: &str,
) -> Result<(), CommandError> {
    if sender.has_permission(node.to_string()).await || legacy_permission(sender, node).await {
        Ok(())
    } else {
        Err(CommandError::PermissionDenied)
    }
}

async fn legacy_permission(sender: &CommandSender, node: &str) -> bool {
    let Some(suffix) = node.strip_prefix(&format!("{}:", crate::PLUGIN_NAME)) else {
        return false;
    };
    sender
        .has_permission(format!("{}:{suffix}", crate::LEGACY_PLUGIN_NAME))
        .await
}

pub fn assignment(
    value: bool,
    duration_seconds: Option<i64>,
    contexts: BTreeMap<String, String>,
) -> PermissionNode {
    PermissionNode {
        value,
        expires_at: duration_seconds.map(|seconds| now_unix() + seconds.max(0)),
        contexts,
    }
}

#[derive(Clone, Debug, Default)]
pub struct PermissionContext {
    pub values: BTreeMap<String, String>,
}

impl PermissionContext {
    pub fn for_player(player: &Player) -> Self {
        let world = player.get_world();
        let mut values = BTreeMap::new();
        values.insert("world".to_string(), world.get_name().to_lowercase());
        values.insert(
            "dimension".to_string(),
            world.get_dimension().to_lowercase(),
        );
        values.insert(
            "gamemode".to_string(),
            format!("{:?}", player.get_gamemode()).to_lowercase(),
        );
        values.insert("locale".to_string(), player.get_locale().to_lowercase());
        Self { values }
    }
}

#[derive(Clone, Debug)]
struct Candidate {
    node: String,
    value: bool,
    assignment: PermissionNode,
    priority: i64,
}

fn collect_group(
    name: &str,
    groups: &HashMap<String, Group>,
    visiting: &mut HashSet<String>,
    seen: &mut HashSet<String>,
    output: &mut Vec<Group>,
) {
    if seen.contains(name) || !visiting.insert(name.to_string()) {
        return;
    }
    let Some(group) = groups.get(name) else {
        visiting.remove(name);
        return;
    };
    for parent in &group.parents {
        collect_group(parent, groups, visiting, seen, output);
    }
    visiting.remove(name);
    seen.insert(name.to_string());
    output.push(group.clone());
}

/// Returns default and explicitly assigned groups, including all inherited parents.
pub fn effective_groups(plugin_data: &PluginData, player_data: &PlayerData) -> Vec<Group> {
    let groups = plugin_data
        .get_all_groups()
        .unwrap_or_default()
        .into_iter()
        .map(|group| (group.name.clone(), group))
        .collect::<HashMap<_, _>>();
    let mut output = Vec::new();
    let mut visiting = HashSet::new();
    let mut seen = HashSet::new();

    for group in groups.values().filter(|group| group.is_default) {
        collect_group(&group.name, &groups, &mut visiting, &mut seen, &mut output);
    }
    for name in &player_data.groups {
        collect_group(name, &groups, &mut visiting, &mut seen, &mut output);
    }

    output.sort_by(|left, right| {
        left.weight
            .cmp(&right.weight)
            .then_with(|| left.name.cmp(&right.name))
    });
    output
}

fn candidates(plugin_data: &PluginData, player_data: &PlayerData) -> Vec<Candidate> {
    let mut output = Vec::new();
    for group in effective_groups(plugin_data, player_data) {
        let priority = i64::from(group.weight);
        for (node, value) in &group.permissions {
            output.push(Candidate {
                node: node.clone(),
                value: *value,
                assignment: PermissionNode::permanent(*value),
                priority,
            });
        }
        for (node, assignment) in &group.nodes {
            output.push(Candidate {
                node: node.clone(),
                value: assignment.value,
                assignment: assignment.clone(),
                priority: priority + 1,
            });
        }
    }
    for (node, value) in &player_data.permissions {
        output.push(Candidate {
            node: node.clone(),
            value: *value,
            assignment: PermissionNode::permanent(*value),
            priority: 1_000_000,
        });
    }
    for (node, assignment) in &player_data.nodes {
        output.push(Candidate {
            node: node.clone(),
            value: assignment.value,
            assignment: assignment.clone(),
            priority: 1_000_001,
        });
    }
    output
}

fn normalized_parts(node: &str) -> Vec<&str> {
    node.split([':', '.'])
        .filter(|part| !part.is_empty())
        .collect()
}

fn matches_node(pattern: &str, target: &str) -> bool {
    if pattern == target || pattern == "*" {
        return true;
    }
    let pattern_parts = normalized_parts(pattern);
    let target_parts = normalized_parts(target);
    pattern_parts.last() == Some(&"*")
        && target_parts.len() > pattern_parts.len() - 1
        && pattern_parts[..pattern_parts.len() - 1]
            .iter()
            .zip(target_parts.iter())
            .all(|(left, right)| left == right)
}

fn specificity(pattern: &str, target: &str) -> i64 {
    if pattern == target {
        1_000_000
    } else {
        (normalized_parts(pattern).len() as i64) * 1_000 + pattern.len() as i64
    }
}

fn active(candidate: &Candidate, context: &PermissionContext, now: i64) -> bool {
    candidate.assignment.active(&context.values, now)
}

/// Returns `None` when GourdPermsX has no matching node, allowing Pumpkin's own result to stand.
pub fn resolve_permission(
    plugin_data: &PluginData,
    player_data: &PlayerData,
    node: &str,
    context: &PermissionContext,
) -> Option<bool> {
    let now = now_unix();
    candidates(plugin_data, player_data)
        .into_iter()
        .filter(|candidate| active(candidate, context, now) && matches_node(&candidate.node, node))
        .max_by_key(|candidate| (specificity(&candidate.node, node), candidate.priority))
        .map(|candidate| candidate.value)
}

/// Produces the context-specific assignment set that is mirrored into Pumpkin.
pub fn resolved_attachment(
    plugin_data: &PluginData,
    player_data: &PlayerData,
    context: &PermissionContext,
) -> HashMap<String, bool> {
    let now = now_unix();
    let mut selected: HashMap<String, (bool, i64)> = HashMap::new();
    for candidate in candidates(plugin_data, player_data) {
        if !active(&candidate, context, now) {
            continue;
        }
        let entry = selected
            .entry(candidate.node)
            .or_insert((candidate.value, -1));
        if candidate.priority >= entry.1 {
            *entry = (candidate.value, candidate.priority);
        }
    }
    selected
        .into_iter()
        .map(|(node, (value, _))| (node, value))
        .collect()
}

/// Replaces every node previously owned by GourdPermsX and refreshes client command trees.
pub async fn update_player_permissions(plugin_data: Arc<PluginData>, players: Vec<&Player>) {
    for player in players {
        let id = player.get_id().to_string();
        let mut player_data = if let Some(player_data) = plugin_data.get_player(&id) {
            player_data
        } else if let Some((old_id, old_data)) = plugin_data.find_player_by_name(&player.get_name())
        {
            if old_id != id {
                let _ = plugin_data.remove_player(&old_id);
                let _ = plugin_data.save_player(&id, &old_data);
            }
            old_data
        } else {
            plugin_data.get_or_create_player(&id).unwrap_or_default()
        };
        player_data.last_name = Some(player.get_name());
        if player_data.primary_group.is_none() && plugin_data.get_group("default").is_some() {
            player_data.primary_group = Some("default".to_string());
        }

        for node in player_data.applied_nodes.clone() {
            player.unset_permission(&node);
        }

        let resolved = resolved_attachment(
            &plugin_data,
            &player_data,
            &PermissionContext::for_player(player),
        );
        for (node, value) in &resolved {
            player.set_permission(node, *value);
        }
        player_data.applied_nodes = resolved.keys().cloned().collect();
        if let Err(error) = plugin_data.save_player(&id, &player_data) {
            tracing::error!("failed to persist mirrored permissions for {id}: {error}");
        }

        // Pumpkin currently refreshes command trees as a side effect of setting the same
        // permission level. This preserves the level while making grants and revocations visible
        // to the connected client immediately.
        let level = player.get_permission_level();
        player.set_permission_level(level).await;
    }
}

pub fn clear_mirrored_permissions(plugin_data: &PluginData, players: Vec<Player>) {
    for player in players {
        let id = player.get_id().to_string();
        let Some(mut player_data) = plugin_data.get_player(&id) else {
            continue;
        };
        for node in player_data.applied_nodes.drain() {
            player.unset_permission(&node);
        }
        let _ = plugin_data.save_player(&id, &player_data);
    }
}

#[derive(Default, Debug)]
pub struct ResolvedMeta {
    pub prefix: Option<String>,
    pub suffix: Option<String>,
    pub values: HashMap<String, String>,
}

pub fn resolve_meta(plugin_data: &PluginData, player_data: &PlayerData) -> ResolvedMeta {
    let mut out = ResolvedMeta::default();

    for group in effective_groups(plugin_data, player_data) {
        if let Some(prefix) = &group.meta.prefix {
            out.prefix = Some(prefix.clone());
        }
        if let Some(suffix) = &group.meta.suffix {
            out.suffix = Some(suffix.clone());
        }
        out.values.extend(group.meta.values.clone());
    }

    if let Some(primary) = &player_data.primary_group
        && let Some(group) = plugin_data.get_group(primary)
    {
        if let Some(prefix) = &group.meta.prefix {
            out.prefix = Some(prefix.clone());
        }
        if let Some(suffix) = &group.meta.suffix {
            out.suffix = Some(suffix.clone());
        }
        out.values.extend(group.meta.values.clone());
    }

    if let Some(prefix) = &player_data.meta.prefix {
        out.prefix = Some(prefix.clone());
    }
    if let Some(suffix) = &player_data.meta.suffix {
        out.suffix = Some(suffix.clone());
    }
    out.values.extend(player_data.meta.values.clone());
    out
}

#[cfg(test)]
mod tests {
    use super::{matches_node, parse_contexts};

    #[test]
    fn wildcard_nodes_match_descendants_only() {
        assert!(matches_node("myplugins.admin.*", "myplugins.admin.reload"));
        assert!(matches_node("myplugins:*", "myplugins.admin.reload"));
        assert!(matches_node("*", "anything"));
        assert!(!matches_node("myplugins.admin.*", "myplugins.user.reload"));
        assert!(!matches_node("myplugins.admin.*", "myplugins.admin"));
    }

    #[test]
    fn contexts_parse_as_normalized_key_values() {
        let contexts = parse_contexts(" WORLD = World, gamemode=Creative ");
        assert_eq!(contexts.get("world"), Some(&"world".to_string()));
        assert_eq!(contexts.get("gamemode"), Some(&"creative".to_string()));
    }
}
