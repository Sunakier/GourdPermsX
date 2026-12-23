// Adapted from PVault's file-driven language loader (GPL-3.0-or-later).

mod files;

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::Path;
use std::sync::{Mutex, RwLock};

use pumpkin_plugin_api::{
    TextComponent,
    command::{CommandError, CommandSender},
    common::Locale,
    i18n,
};
use serde::de::{self, Deserializer, MapAccess, Visitor};
use tracing::warn;

use crate::{
    config::{ColorConfig, PluginConfig},
    text::parse_message,
};
use files::{DEFAULT, normalize};

include!(concat!(env!("OUT_DIR"), "/languages.rs"));

type Messages = BTreeMap<String, String>;
type Tables = BTreeMap<String, Messages>;
type Index = BTreeMap<String, BTreeMap<String, usize>>;

const MAX_FILE_BYTES: u64 = 256 * 1024;
const MAX_TOTAL_BYTES: usize = 8 * 1024 * 1024;
static ACTIVE: Mutex<Index> = Mutex::new(Index::new());

pub struct Language {
    locale: String,
    colors: ColorConfig,
}

fn bundled() -> Result<Tables, String> {
    BUNDLED
        .iter()
        .map(|&(locale, json)| {
            let messages = parse(json.as_bytes()).map_err(|e| format!("{locale}.json: {e}"))?;
            Ok((locale.to_owned(), messages))
        })
        .collect()
}

pub fn install(dir: &Path) -> Result<(), String> {
    let tables = read(dir, true).or_else(|error| {
        warn!("cannot load language directory, using bundled translations: {error}");
        bundled()
    })?;
    publish(tables)?;
    Ok(())
}

pub fn reload(dir: &Path) -> Result<usize, String> {
    publish(read(dir, false)?)
}

fn read(dir: &Path, startup: bool) -> Result<Tables, String> {
    if startup {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let files = files::discover(dir)?;
    let mut tables = bundled()?;
    if !startup {
        tables.retain(|locale, _| locale == DEFAULT);
    }

    let mut remaining = MAX_TOTAL_BYTES;
    for (locale, path) in &files {
        let mut messages = match read_messages(path, &mut remaining) {
            Ok(messages) => messages,
            Err(error) if startup => {
                warn!(
                    "cannot read {}, using fallback translations: {error}",
                    path.display()
                );
                continue;
            }
            Err(error) => return Err(format!("{}: {error}", path.display())),
        };
        // Only publish keys understood by this version of GourdPermsX.
        messages.retain(|key, _| tables[DEFAULT].contains_key(key));
        if locale == DEFAULT {
            tables.entry(locale.clone()).or_default().extend(messages);
        } else {
            tables.insert(locale.clone(), messages);
        }
    }
    if startup {
        let mut count = files.len();
        for &(locale, json) in BUNDLED {
            if files.contains_key(locale) {
                continue;
            }
            let path = dir.join(format!("{locale}.json"));
            if count >= files::MAX_PACKS || json.len() > remaining {
                warn!("no room for {}, using bundled translations", path.display());
                continue;
            }
            if let Err(error) =
                File::create_new(&path).and_then(|mut f| f.write_all(json.as_bytes()))
            {
                warn!("cannot write {}: {error}", path.display());
            }
            count += 1;
            remaining -= json.len();
        }
    }
    Ok(tables)
}

// Pumpkin merges translations without removing old keys. Reuse numbered entries in one
// namespace and expose only those referenced by the latest successful scan.
// The host locale enum is fixed. Index the raw client locale here so custom
// language packs can share the same host table without extending the enum.
fn prepare(tables: Tables) -> Result<(Index, String), String> {
    let mut index = Index::new();
    let mut translations = BTreeMap::new();
    for (locale, messages) in tables {
        let mut keys = BTreeMap::new();
        for (key, value) in messages {
            let slot = translations.len();
            keys.insert(key, slot);
            translations.insert(slot, value);
        }
        index.insert(locale, keys);
    }
    let json = serde_json::to_string(&translations).map_err(|e| e.to_string())?;
    Ok((index, json))
}

fn publish(tables: Tables) -> Result<usize, String> {
    let (index, json) = prepare(tables)?;
    let mut active = ACTIVE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    i18n::load_translations("gourdpermsx", &json, Locale::EnUs);
    *active = index;
    Ok(active.len())
}

fn resolve(index: &Index, locale: &str, key: &str) -> Option<usize> {
    let family = locale.split_once('_').map(|(language, _)| language);
    [Some(locale), family, Some(DEFAULT)]
        .into_iter()
        .flatten()
        .find_map(|name| index.get(name)?.get(key).copied())
}

fn translate(locale: &str, key: &str) -> String {
    let active = ACTIVE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    match resolve(&active, locale, key) {
        Some(slot) => i18n::translate(&format!("gourdpermsx:{slot}"), Locale::EnUs),
        None => key.to_owned(),
    }
}

pub fn english(key: &str) -> String {
    translate(DEFAULT, key)
}

impl Language {
    pub fn for_sender(sender: &CommandSender, config: &RwLock<PluginConfig>) -> Self {
        let locale = sender.as_player().map_or_else(
            || DEFAULT.to_owned(),
            |player| normalize(&player.get_locale()),
        );
        let colors = config
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .color
            .clone();
        Self { locale, colors }
    }

    fn text(&self, key: &str) -> String {
        translate(&self.locale, key)
    }

    fn format(&self, key: &str, args: &[(&str, &str)]) -> String {
        interpolate(&self.text(key), &self.colors, args)
    }

    pub fn message(&self, key: &str, args: &[(&str, &str)]) -> TextComponent {
        parse_message(&self.format(key, args))
    }

    pub fn error(&self, key: &str) -> CommandError {
        self.error_with(key, &[])
    }

    pub fn error_with(&self, key: &str, args: &[(&str, &str)]) -> CommandError {
        CommandError::CommandFailed(self.message(key, args))
    }

    pub fn permission_value(&self, value: bool) -> String {
        self.text(if value { "value.true" } else { "value.false" })
    }

    pub fn permission_status(&self, value: Option<bool>) -> String {
        match value {
            Some(value) => self.format(
                "permission.set",
                &[("value", &self.permission_value(value))],
            ),
            None => self.text("permission.not_set"),
        }
    }
}

fn read_messages(path: &Path, remaining: &mut usize) -> io::Result<Messages> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "language file exceeds 256 KiB",
        ));
    }
    *remaining = remaining
        .checked_sub(bytes.len())
        .ok_or_else(|| io::Error::other("language files exceed 8 MiB in total"))?;
    parse(&bytes).map_err(io::Error::other)
}

// Inspect entries before serde_json can silently replace a duplicate key.
fn parse(bytes: &[u8]) -> serde_json::Result<Messages> {
    struct TranslationMap;

    impl<'de> Visitor<'de> for TranslationMap {
        type Value = Messages;

        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("an object containing string translations")
        }

        fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Messages, M::Error> {
            let mut messages = Messages::new();
            while let Some((key, value)) = map.next_entry::<String, String>()? {
                if messages.insert(key.to_lowercase(), value).is_some() {
                    return Err(de::Error::custom(format!(
                        "duplicate translation key {key}"
                    )));
                }
            }
            Ok(messages)
        }
    }

    let mut decoder = serde_json::Deserializer::from_slice(bytes);
    let messages = decoder.deserialize_map(TranslationMap)?;
    decoder.end()?;
    Ok(messages)
}

// Substitute only the original template, never braces inside names or prefixes.
fn interpolate(template: &str, colors: &ColorConfig, args: &[(&str, &str)]) -> String {
    let mut result = String::with_capacity(template.len());
    let mut rest = template;
    while let Some((part, tail)) = rest.split_once('}') {
        if let Some((prefix, name)) = part.rsplit_once('{') {
            let value = match name {
                "brand" => Some(colors.brand.as_str()),
                "primary" => Some(colors.primary.as_str()),
                "secondary" => Some(colors.secondary.as_str()),
                _ => args
                    .iter()
                    .find(|(key, _)| *key == name)
                    .map(|(_, value)| *value),
            };
            if let Some(value) = value {
                result.push_str(prefix);
                result.push_str(value);
                rest = tail;
                continue;
            }
        }
        result.push_str(part);
        result.push('}');
        rest = tail;
    }
    result.push_str(rest);
    result
}

#[cfg(all(test, not(target_family = "wasm")))]
mod tests;
