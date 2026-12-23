// data/mod.rs

use pumpkin_plugin_api::Context;
use redb::{Database, ReadableDatabase, ReadableTable, TableDefinition};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::data::wrapper::Bincode;

mod legacy;
mod migrate;
mod wrapper;

const PLAYER_TABLE: TableDefinition<&str, Bincode<Player>> = TableDefinition::new("players");
const GROUPS_TABLE: TableDefinition<&str, Bincode<Group>> = TableDefinition::new("groups");
const TRACKS_TABLE: TableDefinition<&str, Bincode<Track>> = TableDefinition::new("tracks");

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct Meta {
    pub prefix: Option<String>,
    pub suffix: Option<String>,
    // any arbitrary key-value data like max-homes = 5
    pub values: HashMap<String, String>,
}

/// A permission assignment with optional expiry and context constraints.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
pub struct PermissionNode {
    pub value: bool,
    pub expires_at: Option<i64>,
    #[serde(default)]
    pub contexts: BTreeMap<String, String>,
}

impl PermissionNode {
    pub fn permanent(value: bool) -> Self {
        Self {
            value,
            expires_at: None,
            contexts: BTreeMap::new(),
        }
    }

    pub fn active(&self, context: &BTreeMap<String, String>, now: i64) -> bool {
        if self.expires_at.is_some_and(|expires| expires <= now) {
            return false;
        }
        self.contexts
            .iter()
            .all(|(key, value)| context.get(key) == Some(value))
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Group {
    pub name: String,
    // all rank-specific permission nodes
    pub permissions: HashMap<String, bool>,
    /// Advanced assignments. The old `permissions` field remains for database compatibility.
    #[serde(default)]
    pub nodes: HashMap<String, PermissionNode>,
    // priority over other groups (higher weight is more priority)
    pub weight: u16,
    // whether the group was added to a player because it was a default at the time.
    //pub added_as_default: bool,
    // whether the group is currently marked as a default group
    pub is_default: bool,
    #[serde(default)]
    pub parents: Vec<String>,
    pub meta: Meta,
}

impl Group {
    pub fn set_permission(&mut self, node: &str, value: bool) {
        self.permissions.insert(node.to_string(), value);
        self.nodes.remove(node);
    }

    pub fn unset_permission(&mut self, node: &str) {
        self.permissions.remove(node);
        self.nodes.remove(node);
    }

    pub fn has_permission_set(&self, node: &str) -> Option<bool> {
        self.nodes
            .get(node)
            .map(|assignment| assignment.value)
            .or_else(|| self.permissions.get(node).copied())
    }

    pub fn set_node(&mut self, node: &str, assignment: PermissionNode) {
        self.permissions.remove(node);
        self.nodes.insert(node.to_string(), assignment);
    }

    pub fn set_weight(&mut self, weight: u16) {
        self.weight = weight;
    }

    pub fn set_default(&mut self, default: bool) {
        self.is_default = default;
    }

    pub fn set_prefix(&mut self, prefix: &str) {
        self.meta.prefix = Some(prefix.to_string());
    }

    pub fn unset_prefix(&mut self) {
        self.meta.prefix = None;
    }

    pub fn set_suffix(&mut self, suffix: &str) {
        self.meta.suffix = Some(suffix.to_string());
    }

    pub fn unset_suffix(&mut self) {
        self.meta.suffix = None;
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct Player {
    pub groups: HashSet<String>,
    pub permissions: HashMap<String, bool>,
    #[serde(default)]
    pub nodes: HashMap<String, PermissionNode>,
    #[serde(default)]
    pub primary_group: Option<String>,
    #[serde(default)]
    pub last_name: Option<String>,
    /// Nodes most recently mirrored into Pumpkin's attachment for this player.
    #[serde(default)]
    pub applied_nodes: HashSet<String>,
    pub meta: Meta,
}

impl Player {
    pub fn add_to_group(&mut self, group: Group) {
        self.groups.insert(group.name);
    }

    pub fn remove_from_group(&mut self, group: &Group) {
        self.groups.remove(&group.name);
    }

    pub fn set_permission(&mut self, node: &str, value: bool) {
        self.permissions.insert(node.to_string(), value);
        self.nodes.remove(node);
    }

    pub fn unset_permission(&mut self, node: &str) {
        self.permissions.remove(node);
        self.nodes.remove(node);
    }

    pub fn _has_permission_set(&self, node: &str) -> Option<bool> {
        self.nodes
            .get(node)
            .map(|assignment| assignment.value)
            .or_else(|| self.permissions.get(node).copied())
    }

    pub fn set_node(&mut self, node: &str, assignment: PermissionNode) {
        self.permissions.remove(node);
        self.nodes.insert(node.to_string(), assignment);
    }

    pub fn set_prefix(&mut self, prefix: &str) {
        self.meta.prefix = Some(prefix.to_string());
    }

    pub fn unset_prefix(&mut self) {
        self.meta.prefix = None;
    }

    pub fn set_suffix(&mut self, suffix: &str) {
        self.meta.suffix = Some(suffix.to_string());
    }

    pub fn unset_suffix(&mut self) {
        self.meta.suffix = None;
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct Track {
    pub name: String,
    pub groups: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct PluginData {
    db: Arc<Database>,
}

impl PluginData {
    pub fn new(context: &Context) -> Result<PluginData, Box<dyn std::error::Error>> {
        let mut path = PathBuf::from(context.get_data_folder());
        path.push("db.bin");
        let mut db = Database::create(&path).expect("failed to create db");

        // create a backup if a migration will occur
        if matches!(migrate::stored_version(&db)?, Some(v) if v < migrate::CURRENT_VERSION) {
            let v = migrate::stored_version(&db)?.unwrap();
            drop(db);
            std::fs::copy(&path, path.with_file_name(format!("db.bin.bak-v{v}")))?;
            db = Database::create(&path)?;
        }

        migrate::run(&db)?;

        Ok(Self { db: Arc::new(db) })
    }

    pub fn get_player(&self, uuid: &str) -> Option<Player> {
        let txn = self.db.begin_read().ok()?;
        let table = txn.open_table(PLAYER_TABLE).ok()?;
        table.get(uuid).ok().flatten().map(|v| v.value())
    }

    pub fn get_all_players(&self) -> Option<HashMap<String, Player>> {
        let txn = self.db.begin_read().ok()?;
        let table = txn.open_table(PLAYER_TABLE).ok()?;
        Some(
            table
                .iter()
                .ok()?
                .flatten()
                .map(|(k, v)| (k.value().to_string(), v.value()))
                .collect(),
        )
    }

    pub fn save_player(&self, uuid: &str, player: &Player) -> Result<(), redb::Error> {
        let txn = self.db.begin_write()?;
        {
            let mut table = txn.open_table(PLAYER_TABLE)?;
            table.insert(uuid, player.clone())?;
        }
        txn.commit()?;
        Ok(())
    }

    pub fn remove_player(&self, uuid: &str) -> Result<bool, redb::Error> {
        let txn = self.db.begin_write()?;
        let removed = {
            let mut table = txn.open_table(PLAYER_TABLE)?;
            table.remove(uuid)?.is_some()
        };
        txn.commit()?;
        Ok(removed)
    }

    pub fn find_player_by_name(&self, name: &str) -> Option<(String, Player)> {
        let wanted = name.to_lowercase();
        self.get_all_players()?.into_iter().find(|(_, player)| {
            player
                .last_name
                .as_deref()
                .is_some_and(|value| value.eq_ignore_ascii_case(&wanted))
        })
    }

    pub fn add_player(&self, uuid: &str) -> Result<Player, redb::Error> {
        self.save_player(uuid, &Player::default())?;
        Ok(Player::default())
    }

    pub fn get_or_create_player(&self, uuid: &str) -> Result<Player, redb::Error> {
        if let Some(player) = self.get_player(uuid) {
            Ok(player)
        } else {
            self.add_player(uuid)
        }
    }

    pub fn get_group(&self, name: &str) -> Option<Group> {
        let txn = self.db.begin_read().ok()?;
        let table = txn.open_table(GROUPS_TABLE).ok()?;
        table.get(name).ok().flatten().map(|v| v.value())
    }

    pub fn get_all_groups(&self) -> Option<Vec<Group>> {
        let txn = self.db.begin_read().ok()?;
        let table = txn.open_table(GROUPS_TABLE).ok()?;
        Some(
            table
                .iter()
                .ok()?
                .flatten()
                .map(|(_, v)| v.value())
                .collect(),
        )
    }

    pub fn save_group(&self, name: &str, group: &Group) -> Result<(), redb::Error> {
        let txn = self.db.begin_write()?;
        {
            let mut table = txn.open_table(GROUPS_TABLE)?;
            table.insert(name, group)?;
        };
        txn.commit()?;
        Ok(())
    }

    pub fn remove_group(&self, name: &str) -> Result<bool, redb::Error> {
        let txn = self.db.begin_write()?;
        let res = {
            let mut table = txn.open_table(GROUPS_TABLE)?;
            table.remove(name)?.is_some()
        };
        txn.commit()?;
        Ok(res)
    }

    pub fn get_track(&self, name: &str) -> Option<Track> {
        let txn = self.db.begin_read().ok()?;
        let table = txn.open_table(TRACKS_TABLE).ok()?;
        table.get(name).ok().flatten().map(|v| v.value())
    }

    pub fn get_all_tracks(&self) -> Option<Vec<Track>> {
        let txn = self.db.begin_read().ok()?;
        let table = txn.open_table(TRACKS_TABLE).ok()?;
        Some(
            table
                .iter()
                .ok()?
                .flatten()
                .map(|(_, v)| v.value())
                .collect(),
        )
    }

    pub fn save_track(&self, track: &Track) -> Result<(), redb::Error> {
        let txn = self.db.begin_write()?;
        {
            let mut table = txn.open_table(TRACKS_TABLE)?;
            table.insert(track.name.as_str(), track)?;
        }
        txn.commit()?;
        Ok(())
    }

    pub fn ensure_default_group(&self) -> Result<(), redb::Error> {
        if self.get_group("default").is_none() {
            self.save_group(
                "default",
                &Group {
                    name: "default".to_string(),
                    permissions: HashMap::new(),
                    nodes: HashMap::new(),
                    weight: 0,
                    is_default: true,
                    parents: Vec::new(),
                    meta: Meta::default(),
                },
            )?;
        }
        Ok(())
    }
}
