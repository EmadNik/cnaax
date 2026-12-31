use cnaax::model::*;
use serde_json::json;

#[test]
fn parse_and_valid_helpers() {
    assert_eq!(parse_severity(" low "), SEV_LOW);
    assert_eq!(parse_severity("CrItIcAl"), SEV_CRITICAL);
    assert_eq!(parse_severity(" high-ish "), "HIGH-ISH");
    assert_eq!(parse_risk(" medium "), RISK_MEDIUM);
    assert_eq!(parse_risk(" high-ish "), "HIGH-ISH");
    assert!(valid_severity(SEV_INFO));
    assert!(!valid_severity("low"));
    assert!(valid_risk(RISK_CRITICAL));
    assert!(!valid_risk("LOW "));
    assert!(valid_role("Web-Server"));
    assert!(valid_role(" generic-server "));
    assert!(!valid_role(""));
    assert!(!valid_role("webserver"));
}

#[test]
fn rule_validation_ordering_and_messages() {
    let base = Rule {
        id: "R-1".into(),
        name: "Name".into(),
        category: "cat".into(),
        severity: SEV_LOW.into(),
        change_risk: RISK_LOW.into(),
        check: Step {
            handler: "users.uid0".into(),
            params: None,
        },
        ..Default::default()
    };
    assert!(base.validate().is_ok());

    let mut r = base.clone();
    r.id = "  ".into();
    assert_eq!(r.validate().unwrap_err(), "rule id is missing");

    // ID is validated before name, so an empty ID reports the ID error.
    let mut r = base.clone();
    r.id = "".into();
    r.name = "".into();
    assert_eq!(r.validate().unwrap_err(), "rule id is missing");

    let mut r = base.clone();
    r.name = " ".into();
    assert_eq!(r.validate().unwrap_err(), "rule R-1: name is missing");

    let mut r = base.clone();
    r.category = "".into();
    assert_eq!(r.validate().unwrap_err(), "rule R-1: category is missing");

    let mut r = base.clone();
    r.severity = "high".into();
    assert_eq!(
        r.validate().unwrap_err(),
        "rule R-1: invalid severity \"high\""
    );

    let mut r = base.clone();
    r.change_risk = "nope".into();
    assert_eq!(
        r.validate().unwrap_err(),
        "rule R-1: invalid change_risk \"nope\""
    );

    let mut r = base.clone();
    r.check.handler = "".into();
    assert_eq!(
        r.validate().unwrap_err(),
        "rule R-1: check handler is missing"
    );

    let p = Profile {
        name: " ".into(),
        ..Default::default()
    };
    assert_eq!(p.validate().unwrap_err(), "profile name is missing");
    let p = Profile {
        name: "ok".into(),
        ..Default::default()
    };
    assert!(p.validate().is_ok());
}

#[test]
fn json_empty_struct_omissions_and_nulls() {
    // Rule uses no omitempty on core strings/handler and omits optional data.
    let r = Rule::default();
    let v: serde_json::Value = serde_json::to_value(&r).unwrap();
    assert_eq!(
        v,
        json!({
            "id": "",
            "name": "",
            "description": "",
            "category": "",
            "severity": "",
            "change_risk": "",
            "role_constraints": {},
            "check": {"handler": ""},
            "remediation": {"handler": ""},
            "verify": {"handler": ""},
            "rollback": {"handler": ""},
            "impact": {},
            "requires_confirmation": false
        })
    );

    // AuditReport results is nil -> null; non-nil empty -> [].
    let report = AuditReport {
        results: None,
        ..Default::default()
    };
    let v: serde_json::Value = serde_json::to_value(&report).unwrap();
    assert!(v.get("results").unwrap().is_null());
    assert!(v.get("profile").is_none());
    assert_eq!(v["generated_at"], "0001-01-01T00:00:00Z");
    assert_eq!(v["system"]["systemd"], false);
    assert_eq!(v["system"]["ssh"]["server_installed"], false);
    assert_eq!(v["summary"]["pass"], 0);
    assert_eq!(v["score"], 0);

    let report = AuditReport {
        results: Some(Vec::new()),
        ..report
    };
    let v: serde_json::Value = serde_json::to_value(&report).unwrap();
    assert_eq!(v["results"], json!([]));

    // Profile.rules has no omitempty: nil -> null, empty -> [].
    let p = Profile::default();
    let v: serde_json::Value = serde_json::to_value(&p).unwrap();
    assert_eq!(v["rules"], serde_json::Value::Null);
    let p = Profile {
        rules: Some(Vec::new()),
        ..Default::default()
    };
    let v: serde_json::Value = serde_json::to_value(&p).unwrap();
    assert_eq!(v["rules"], json!([]));
}

#[test]
fn params_preserve_types_and_map_order() {
    let mut params = std::collections::BTreeMap::new();
    params.insert("z".to_string(), json!("0644"));
    params.insert("a".to_string(), json!(644));
    params.insert("float".to_string(), json!(1.5));
    params.insert("bool".to_string(), json!(true));
    params.insert("nul".to_string(), serde_json::Value::Null);
    let rule = Rule {
        check: Step {
            handler: "file.permission".into(),
            params: Some(params),
        },
        ..Default::default()
    };
    let data = marshal_pretty_json(&rule).unwrap();
    assert!(data.contains("\"a\": 644"));
    assert!(data.contains("\"z\": \"0644\""));
    assert!(data.contains("\"float\": 1.5"));
    // BTreeMap ordering is lexical, matching Go's encoding/json sorted keys.
    let ia = data.find("\"a\"").unwrap();
    let iz = data.find("\"z\"").unwrap();
    assert!(ia < iz);
}

#[test]
fn timestamp_encoding_and_roundtrip() {
    use chrono::{TimeZone, Utc};
    let t = Utc.with_ymd_and_hms(2026, 10, 23, 12, 34, 56).unwrap()
        + chrono::Duration::nanoseconds(123_400_000);
    let tx = Transaction {
        id: "t".into(),
        started_at: t,
        completed_at: zero_time(),
        ..Default::default()
    };
    let data = marshal_pretty_json(&tx).unwrap();
    assert!(
        data.contains("\"started_at\": \"2026-10-23T12:34:56.1234Z\""),
        "{}",
        data
    );
    assert!(
        data.contains("\"completed_at\": \"0001-01-01T00:00:00Z\""),
        "{}",
        data
    );
    // Pretty JSON has no trailing newline.
    assert!(!data.ends_with('\n'));
    let back: Transaction = serde_json::from_str(&data).unwrap();
    assert_eq!(back.started_at, t);
    assert_eq!(back.completed_at, zero_time());
}

#[test]
fn json_html_escaping() {
    let mut tx = Transaction {
        id: "<&>".into(),
        profile: "\u{2028}\u{2029}".into(),
        ..Default::default()
    };
    tx.completed_at = tx.started_at;
    let data = marshal_pretty_json(&tx).unwrap();
    assert!(data.contains("\\u003c\\u0026\\u003e"));
    assert!(data.contains("\\u2028\\u2029"));
    assert!(!data.contains("<&>"));
}
