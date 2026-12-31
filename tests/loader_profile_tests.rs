mod common;

use cnaax::policy;
use cnaax::rules;
use common::TempDir;
use std::collections::{HashMap, HashSet};

#[test]
fn load_rule_baseline() {
    let dir = TempDir::new("rules");
    let content = r#"
id: CNAAX-TEST-001
name: Test rule
description: Test rule description
category: test
severity: LOW
change_risk: LOW
check:
  handler: file.permission
  params:
    path: /etc/hostname
    mode: "0644"
"#;
    std::fs::write(dir.join("test-rule.yaml"), content).unwrap();
    let loaded = rules::load_dir(&dir.str()).unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].id, "CNAAX-TEST-001");
}

#[test]
fn recursive_load_order_and_extensions() {
    let dir = TempDir::new("rules-walk");
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    let rule = |id: &str| {
        format!(
            "id: {id}\nname: n\ncategory: c\nseverity: low\nchange_risk: low\ncheck:\n  handler: users.uid0\n"
        )
    };
    std::fs::write(dir.join("b.yaml"), rule("B")).unwrap();
    std::fs::write(dir.join("a.YAML"), rule("A")).unwrap();
    std::fs::write(dir.join("c.Yml"), rule("C")).unwrap();
    std::fs::write(dir.join("ignored.txt"), "id: X").unwrap();
    std::fs::write(dir.join("sub/z.yaml"), rule("Z")).unwrap();
    std::fs::write(dir.join("sub/y.yml"), rule("Y")).unwrap();

    let loaded = rules::load_dir(&dir.str()).unwrap();
    let ids: Vec<&str> = loaded.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, vec!["A", "B", "C", "Y", "Z"]);
    assert_eq!(loaded[0].severity, "LOW");
}

#[test]
fn missing_dir_and_invalid_yaml() {
    let dir = TempDir::new("rules-errors");
    let missing = format!("{}/nope", dir.str());
    let err = rules::load_dir(&missing).unwrap_err();
    assert!(
        err.contains("lstat") || err.contains("no such file"),
        "err = {}",
        err
    );

    std::fs::write(dir.join("bad.yaml"), "id: [unterminated\n").unwrap();
    assert!(rules::load_dir(&dir.str()).is_err());
}

#[test]
fn unknown_yaml_keys_ignored_and_normalization() {
    let dir = TempDir::new("rules-norm");
    std::fs::write(
        dir.join("r.yaml"),
        "id: R\nname: n\ncategory: c\nseverity: ' high '\nchange_risk: 'Critical'\nlockout_risk: 'medium'\nunknown_key: 1\ncheck:\n  handler: users.uid0\n",
    )
    .unwrap();
    let loaded = rules::load_dir(&dir.str()).unwrap();
    assert_eq!(loaded[0].severity, "HIGH");
    assert_eq!(loaded[0].change_risk, "CRITICAL");
    assert_eq!(loaded[0].lockout_risk, "MEDIUM");
}

#[test]
fn resolve_rules_baseline() {
    let dir = TempDir::new("profiles");
    std::fs::write(
        dir.join("basic.yaml"),
        "name: basic\nrules:\n  - CNAAX-TEST-001\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("standard.yaml"),
        "name: standard\ninherits:\n  - basic\nrules:\n  - CNAAX-TEST-002\n",
    )
    .unwrap();
    let profiles = policy::load_dir(&dir.str()).unwrap();
    let rule_ids: HashSet<String> = ["CNAAX-TEST-001", "CNAAX-TEST-002"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let resolved = policy::resolve_rules(&profiles["standard"], &profiles, &rule_ids).unwrap();
    assert_eq!(resolved.len(), 2);
    assert_eq!(resolved, vec!["CNAAX-TEST-001", "CNAAX-TEST-002"]);
}

#[test]
fn reject_unknown_rule() {
    let mut profiles = HashMap::new();
    profiles.insert(
        "bad".to_string(),
        cnaax::model::Profile {
            name: "bad".into(),
            rules: Some(vec!["CNAAX-MISSING".into()]),
            ..Default::default()
        },
    );
    let err = policy::resolve_rules(&profiles["bad"], &profiles, &HashSet::new()).unwrap_err();
    assert!(err.contains("unknown rule"), "err = {}", err);
    assert!(err.contains("CNAAX-MISSING"), "err = {}", err);
}

#[test]
fn profile_loading_validation_and_dedup() {
    use cnaax::model::Profile;
    let dir = TempDir::new("profiles-errors");
    std::fs::write(
        dir.join("p.yaml"),
        "name: p\ndescription: '  hello  '\nrules: []\n",
    )
    .unwrap();
    let profiles = policy::load_dir(&dir.str()).unwrap();
    assert_eq!(profiles["p"].description, "hello");

    let dir2 = TempDir::new("profiles-dup");
    std::fs::write(dir2.join("a.yaml"), "name: same\n").unwrap();
    std::fs::write(dir2.join("b.yaml"), "name: same\n").unwrap();
    let err = policy::load_dir(&dir2.str()).unwrap_err();
    assert!(
        err.contains("duplicate profile name \"same\""),
        "err = {}",
        err
    );
    assert!(err.contains("b.yaml"), "err = {}", err);

    let dir3 = TempDir::new("profiles-missing-name");
    std::fs::write(dir3.join("a.yaml"), "rules:\n - R\n").unwrap();
    let err = policy::load_dir(&dir3.str()).unwrap_err();
    assert!(err.contains("a.yaml"), "err = {}", err);
    assert!(err.contains("profile name is missing"), "err = {}", err);

    // Resolve edge cases: dedup first occurrence, trim IDs, skip empty IDs,
    // case-sensitive matching, cycle detection, shared ancestor allowed.
    let rule_ids: HashSet<String> = ["R1", "R2", "R3"].iter().map(|s| s.to_string()).collect();
    let mut profiles: HashMap<String, Profile> = HashMap::new();
    profiles.insert(
        "parent".into(),
        Profile {
            name: "parent".into(),
            rules: Some(vec![" R1 ".into(), "".into(), "R1".into()]),
            ..Default::default()
        },
    );
    profiles.insert(
        "child".into(),
        Profile {
            name: "child".into(),
            inherits: vec!["parent".into()],
            rules: Some(vec!["R2".into(), "R1".into()]),
            ..Default::default()
        },
    );
    let resolved = policy::resolve_rules(&profiles["child"], &profiles, &rule_ids).unwrap();
    assert_eq!(resolved, vec!["R1", "R2"]);

    profiles.insert(
        "cycle1".into(),
        Profile {
            name: "cycle1".into(),
            inherits: vec!["cycle2".into()],
            ..Default::default()
        },
    );
    profiles.insert(
        "cycle2".into(),
        Profile {
            name: "cycle2".into(),
            inherits: vec!["cycle1".into()],
            ..Default::default()
        },
    );
    let err = policy::resolve_rules(&profiles["cycle1"], &profiles, &rule_ids).unwrap_err();
    assert!(
        err.contains("circular profile inheritance"),
        "err = {}",
        err
    );

    profiles.insert(
        "badref".into(),
        Profile {
            name: "badref".into(),
            rules: Some(vec!["r1".into()]),
            ..Default::default()
        },
    );
    let err = policy::resolve_rules(&profiles["badref"], &profiles, &rule_ids).unwrap_err();
    assert!(err.contains("unknown rule"), "err = {}", err);
}

#[test]
fn shipped_catalog_counts_and_validation() {
    let root = env!("CARGO_MANIFEST_DIR");
    let loaded_rules = rules::load_dir(&format!("{root}/rules")).unwrap();
    assert_eq!(loaded_rules.len(), 12, "shipped rule count");
    let profiles = policy::load_dir(&format!("{root}/profiles")).unwrap();
    assert_eq!(profiles.len(), 9, "shipped profile count");
    let rule_ids: HashSet<String> = loaded_rules.iter().map(|r| r.id.clone()).collect();
    for (name, p) in &profiles {
        p.validate()
            .unwrap_or_else(|e| panic!("profile {}: {}", name, e));
        let resolved = policy::resolve_rules(p, &profiles, &rule_ids)
            .unwrap_or_else(|e| panic!("resolve {}: {}", name, e));
        if name == "container-host" {
            assert_eq!(resolved.len(), 10, "container-host resolved count");
        }
    }
    for r in &loaded_rules {
        r.validate()
            .unwrap_or_else(|e| panic!("rule {}: {}", r.id, e));
    }
}
