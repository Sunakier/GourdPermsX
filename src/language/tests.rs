use super::*;
use std::collections::BTreeSet;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn startup_preserves_edits_and_recovers_from_a_broken_file() -> TestResult {
    let folder = tempfile::tempdir()?;
    let dir = folder.path().join("lang");
    read(&dir, true)?;
    let en = dir.join("en_us.json");
    let zh = dir.join("zh_cn.json");
    assert!(en.is_file() && zh.is_file());
    fs::write(&en, r#"{"group.list":"custom"}"#)?;
    fs::write(&zh, "{")?;
    let tables = read(&dir, true)?;
    assert_eq!(tables[DEFAULT]["group.list"], "custom");
    assert!(tables[DEFAULT].contains_key("group.create"));
    assert_eq!(
        tables["zh_cn"]["group.list"],
        bundled()?["zh_cn"]["group.list"]
    );
    assert_eq!(fs::read_to_string(&zh)?, "{");
    assert!(read(&dir, false).is_err());
    Ok(())
}

#[test]
fn rescans_added_and_removed_translations_per_key() -> TestResult {
    let folder = tempfile::tempdir()?;
    let dir = folder.path();
    let regional = dir.join("FR-ca.json");
    let family = dir.join("fr.json");
    let en = dir.join("EN-us.json");
    fs::write(&en, r#"{"group.list":"default"}"#)?;
    read(dir, true)?;
    assert!(!dir.join("en_us.json").exists());

    let lookup = || -> Result<String, Box<dyn std::error::Error>> {
        let (index, json) = prepare(read(dir, false)?)?;
        let values: Messages = serde_json::from_str(&json)?;
        let slot = resolve(&index, &normalize("fr_CA"), "group.list").ok_or("missing title")?;
        Ok(values[&slot.to_string()].clone())
    };
    fs::write(&family, r#"{"group.list":"general"}"#)?;
    fs::write(&regional, r#"{"Group.List":"regional"}"#)?;
    assert_eq!(lookup()?, "regional");
    fs::write(&regional, "{}")?;
    assert_eq!(lookup()?, "general");
    fs::remove_file(family)?;
    assert_eq!(lookup()?, "default");
    fs::remove_file(en)?;
    assert_eq!(lookup()?, bundled()?[DEFAULT]["group.list"]);
    Ok(())
}

#[test]
fn reload_rejects_duplicate_locales_and_invalid_entries() -> TestResult {
    let folder = tempfile::tempdir()?;
    let file = folder.path().join("es-MX.json");
    for contents in [
        "[]",
        r#"{"group.list":42}"#,
        r#"{"a":"one","A":"two"}"#,
        r#"{"a":"one","a":"two"}"#,
        r#"{"a":"ok"} garbage"#,
    ] {
        fs::write(&file, contents)?;
        let err = read(folder.path(), false).expect_err("bad pack was accepted");
        assert!(err.contains("es-MX.json"));
        assert_eq!(fs::read_to_string(&file)?, contents);
    }
    fs::write(&file, "{}")?;
    fs::write(folder.path().join("es_mx.json"), "{}")?;
    let err = read(folder.path(), false).expect_err("duplicate locale was accepted");
    assert!(err.contains("es-MX.json") && err.contains("es_mx.json"));
    Ok(())
}

#[test]
fn rejects_oversized_packs_and_limits_total_input() -> TestResult {
    let folder = tempfile::tempdir()?;
    let file = folder.path().join("test.json");
    fs::write(
        &file,
        format!("{{}}{}", " ".repeat(MAX_FILE_BYTES as usize)),
    )?;
    assert!(
        read(folder.path(), false)
            .expect_err("oversized pack")
            .contains("256 KiB")
    );
    fs::write(&file, "{}")?;
    let mut remaining = 3;
    read_messages(&file, &mut remaining)?;
    assert!(read_messages(&file, &mut remaining).is_err());
    Ok(())
}

#[test]
fn formatting_does_not_expand_placeholders_in_arguments() {
    let colors = ColorConfig {
        brand: "e".into(),
        primary: "#123456".into(),
        secondary: "a".into(),
    };
    assert_eq!(
        interpolate(
            "&{brand}{player} &{primary}{prefix} {missing} {player}",
            &colors,
            &[("player", "Alice"), ("prefix", "{player} &{secondary}")]
        ),
        "&eAlice &#123456{player} &{secondary} {missing} Alice"
    );
}

#[test]
fn bundled_languages_cover_the_same_keys_and_parameters() -> TestResult {
    fn names(template: &str) -> BTreeSet<&str> {
        template
            .split('{')
            .skip(1)
            .filter_map(|s| s.split_once('}').map(|(name, _)| name))
            .collect()
    }

    let tables = bundled()?;
    for (locale, messages) in &tables {
        assert!(tables[DEFAULT].keys().eq(messages.keys()), "{locale}");
        for (key, text) in messages {
            assert!(!text.trim().is_empty(), "{locale}: {key}");
            assert_eq!(names(text), names(&tables[DEFAULT][key]), "{locale}: {key}");
        }
    }
    Ok(())
}
