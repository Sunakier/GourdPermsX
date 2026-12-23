// data/migrate.rs

use redb::{
    Database, ReadableDatabase, ReadableTable, TableDefinition, TableHandle, WriteTransaction,
};
use tracing::warn;

use crate::data::{Group, Meta, Player, wrapper::LegacyBincode};

pub const CURRENT_VERSION: u32 = 3;

const META: TableDefinition<&str, u32> = TableDefinition::new("meta");
const VERSION_KEY: &str = "schema_version";

// None means it is a brand new database
pub fn stored_version(db: &Database) -> Result<Option<u32>, redb::Error> {
    let txn = db.begin_read()?;
    let names: Vec<String> = txn.list_tables()?.map(|t| t.name().to_string()).collect();

    if names.iter().any(|n| n == "meta") {
        let t = txn.open_table(META)?;
        Ok(Some(t.get(VERSION_KEY)?.map(|v| v.value()).unwrap_or(1)))
    } else if names.iter().any(|n| n == "players" || n == "groups") {
        Ok(Some(1)) // legacy, pre-versioning
    } else {
        Ok(None)
    }
}

fn set_version(txn: &WriteTransaction, v: u32) -> Result<(), redb::Error> {
    txn.open_table(META)?.insert(VERSION_KEY, v)?;
    Ok(())
}

pub fn run(db: &Database) -> Result<(), Box<dyn std::error::Error>> {
    match stored_version(db)? {
        None => {
            let txn = db.begin_write()?;
            set_version(&txn, CURRENT_VERSION)?;
            txn.commit()?;
        }
        Some(v) if v == CURRENT_VERSION => {}
        Some(v) if v > CURRENT_VERSION => {
            // data written by a newer plugin: refuse rather than misread it
            return Err(format!(
                "database is v{v}, this plugin only supports up to v{CURRENT_VERSION}"
            )
            .into());
        }
        Some(v) => {
            let txn = db.begin_write()?;
            for step in v..CURRENT_VERSION {
                match step {
                    1 => v1_to_v2(&txn)?,
                    2 => v2_to_v3(&txn)?,
                    _ => unreachable!("missing migration from v{step}"),
                }
            }
            set_version(&txn, CURRENT_VERSION)?;
            txn.commit()?; // all steps apply together or not at all
        }
    }
    Ok(())
}

fn v1_to_v2(txn: &WriteTransaction) -> Result<(), redb::Error> {
    use super::legacy::v1;
    type OldPlayers = TableDefinition<'static, &'static str, LegacyBincode<v1::Player>>;
    type OldGroups = TableDefinition<'static, &'static str, LegacyBincode<v1::Group>>;
    const OLD_PLAYERS: OldPlayers = TableDefinition::new("players");
    const OLD_GROUPS: OldGroups = TableDefinition::new("groups");

    // 1. read everything (scoped so the table handle drops)
    let players: Vec<(String, v1::Player)> = {
        let t = txn.open_table(OLD_PLAYERS)?;
        t.iter()?
            .map(|r| r.map(|(k, v)| (k.value().to_string(), v.value())))
            .collect::<Result<_, _>>()?
    };
    let groups: Vec<(String, v1::Group)> = {
        let g = txn.open_table(OLD_GROUPS)?;
        g.iter()?
            .map(|r| r.map(|(k, v)| (k.value().to_string(), v.value())))
            .collect::<Result<_, _>>()?
    };

    // 2. drop the old tables (delete only needs the name, so the type mismatch doesn't matter)
    txn.delete_table(OLD_PLAYERS)?;
    txn.delete_table(OLD_GROUPS)?;

    // 3. recreate with the new types and converted values
    let mut pt = txn.open_table(super::PLAYER_TABLE)?;
    for (k, p) in players {
        pt.insert(
            k.as_str(),
            Player {
                groups: p.groups,
                permissions: p.permissions,
                nodes: Default::default(),
                primary_group: None,
                last_name: None,
                applied_nodes: Default::default(),
                meta: Meta::default(),
            },
        )?;
    }
    let mut gt = txn.open_table(super::GROUPS_TABLE)?;
    for (k, g) in groups {
        gt.insert(
            k.as_str(),
            Group {
                name: g.name,
                permissions: g.permissions,
                nodes: Default::default(),
                weight: g.weight,
                is_default: g.is_default,
                parents: Vec::new(),
                meta: Meta::default(),
            },
        )?;
    }

    warn!(
        "The database was migrated from v1 to v2. If something has broken, report it in the GourdPermsX project and don't remove your backup."
    );

    Ok(())
}

fn v2_to_v3(txn: &WriteTransaction) -> Result<(), redb::Error> {
    use super::legacy::v2;
    type OldPlayers = TableDefinition<'static, &'static str, LegacyBincode<v2::Player>>;
    type OldGroups = TableDefinition<'static, &'static str, LegacyBincode<v2::Group>>;
    const OLD_PLAYERS: OldPlayers = TableDefinition::new("players");
    const OLD_GROUPS: OldGroups = TableDefinition::new("groups");

    let players: Vec<(String, v2::Player)> = {
        let table = txn.open_table(OLD_PLAYERS)?;
        table
            .iter()?
            .map(|row| row.map(|(key, value)| (key.value().to_string(), value.value())))
            .collect::<Result<_, _>>()?
    };
    let groups: Vec<(String, v2::Group)> = {
        let table = txn.open_table(OLD_GROUPS)?;
        table
            .iter()?
            .map(|row| row.map(|(key, value)| (key.value().to_string(), value.value())))
            .collect::<Result<_, _>>()?
    };

    txn.delete_table(OLD_PLAYERS)?;
    txn.delete_table(OLD_GROUPS)?;

    let mut player_table = txn.open_table(super::PLAYER_TABLE)?;
    for (key, player) in players {
        player_table.insert(
            key.as_str(),
            &Player {
                groups: player.groups,
                permissions: player.permissions,
                nodes: Default::default(),
                primary_group: None,
                last_name: None,
                applied_nodes: Default::default(),
                meta: player.meta,
            },
        )?;
    }
    let mut group_table = txn.open_table(super::GROUPS_TABLE)?;
    for (key, group) in groups {
        group_table.insert(
            key.as_str(),
            &Group {
                name: group.name,
                permissions: group.permissions,
                nodes: Default::default(),
                weight: group.weight,
                is_default: group.is_default,
                parents: Vec::new(),
                meta: group.meta,
            },
        )?;
    }

    warn!("The database was migrated from v2 to v3.");
    Ok(())
}
