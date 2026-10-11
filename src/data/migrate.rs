// data/migrate.rs

use redb::{
    Database, ReadableDatabase, ReadableTable, TableDefinition, TableHandle, WriteTransaction,
};
use serde::{Serialize, de::DeserializeOwned};
use std::fmt::Debug;
use tracing::warn;

use crate::data::{
    Group, Meta, Player,
    wrapper::{Bincode, LegacyBincode},
};

pub const CURRENT_VERSION: u32 = 2;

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
                    // others will likely just use rewrite()
                    _ => unreachable!("missing migration from v{step}"),
                }
            }
            set_version(&txn, CURRENT_VERSION)?;
            txn.commit()?; // all steps apply together or not at all
        }
    }
    Ok(())
}

fn rewrite<Old, New>(
    txn: &WriteTransaction,
    name: &'static str,
    conv: impl Fn(Old) -> New,
) -> Result<(), redb::Error>
where
    Old: Debug + Serialize + DeserializeOwned + 'static,
    New: Debug + Serialize + DeserializeOwned + 'static,
{
    let old: TableDefinition<&str, Bincode<Old>> = TableDefinition::new(name);
    let rows: Vec<(String, Old)> = {
        let t = txn.open_table(old)?;
        t.iter()?
            .map(|r| r.map(|(k, v)| (k.value().to_string(), v.value())))
            .collect::<Result<_, _>>()?
    };
    let new: TableDefinition<&str, Bincode<New>> = TableDefinition::new(name);
    let mut t = txn.open_table(new)?;
    for (k, v) in rows {
        t.insert(k.as_str(), conv(v))?;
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
                weight: g.weight,
                is_default: g.is_default,
                meta: Meta::default(),
            },
        )?;
    }

    warn!(
        "The database was migrated from v1 to v2. If something has broken, report it to stormyyy and don't remove your backup."
    );

    Ok(())
}
