use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

use crate::data::wrapper::StoredName;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Group {
    pub name: String,
    pub permissions: HashMap<String, bool>,
    pub weight: u16,
    pub is_default: bool,
    pub meta: crate::data::Meta,
}

impl StoredName for Group {
    const NAME: &'static str = "bincode";
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct Player {
    pub groups: HashSet<String>,
    pub permissions: HashMap<String, bool>,
    pub meta: crate::data::Meta,
}

impl StoredName for Player {
    const NAME: &'static str = "bincode";
}
