// data/mod.rs

use pumpkin_plugin_api::Context;
use redb::{Database, ReadableDatabase, ReadableTable, TableDefinition};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::data::wrapper::Bincode;

mod legacy;
mod migrate;
mod wrapper;

const PLAYER_TABLE: TableDefinition<&str, Bincode<Player>> = TableDefinition::new("players");
const GROUPS_TABLE: TableDefinition<&str, Bincode<Group>> = TableDefinition::new("groups");

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct Meta {
    pub prefix: Option<String>,
    pub suffix: Option<String>,
    // any arbitrary key-value data like max-homes = 5
    pub values: HashMap<String, String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Group {
    pub name: String,
    // all rank-specific permission nodes
    pub permissions: HashMap<String, bool>,
    // priority over other groups (higher weight is more priority)
    pub weight: u16,
    // whether the group was added to a player because it was a default at the time.
    //pub added_as_default: bool,
    // whether the group is currently marked as a default group
    pub is_default: bool,
    pub meta: Meta,
}

impl Group {
    pub fn set_permission(&mut self, node: &str, value: bool) {
        self.permissions.insert(node.to_string(), value);
    }

    pub fn unset_permission(&mut self, node: &str) {
        self.permissions.remove(node);
    }

    pub fn has_permission_set(&self, node: &str) -> Option<bool> {
        self.permissions.get(node).copied()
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
    }

    pub fn unset_permission(&mut self, node: &str) {
        self.permissions.remove(node);
    }

    pub fn _has_permission_set(&self, node: &str) -> Option<bool> {
        self.permissions.get(node).copied()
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

#[derive(Debug, Clone)]
pub struct PluginData {
    db: Arc<Database>,
    //default_groups: Vec<Group>,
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

        Ok(Self {
            db: Arc::new(db),
            //default_groups: Vec::new(),
        })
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

    pub fn add_player(&self, uuid: &str) -> Result<Player, redb::Error> {
        self.save_player(uuid, &Player::default())?;
        Ok(Player::default())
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

    pub fn get_default_groups(&self) -> Vec<Group> {
        self.get_all_groups()
            .unwrap_or_default()
            .into_iter()
            .filter(|g| g.is_default)
            .collect()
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
}
