use crate::fsutil::{Fs, OsFs};
use crate::model::*;
use crate::rules::walk_yaml_files;
use crate::util::go_quote;
use std::collections::{BTreeMap, HashMap, HashSet};

pub fn load_dir(dir: &str) -> Result<HashMap<String, Profile>, String> {
    let files = walk_yaml_files(dir)?;
    let mut profiles: HashMap<String, Profile> = HashMap::new();
    for path in files {
        let data = OsFs.read_file(&path).map_err(|e| e.to_string())?;
        let text = std::str::from_utf8(&data).map_err(|e| format!("yaml: invalid UTF-8: {}", e))?;
        let mut p: Profile = serde_yaml::from_str(text).map_err(|e| e.to_string())?;
        p.description = p.description.trim().to_string();
        p.validate().map_err(|e| format!("{}: {}", path, e))?;
        if profiles.contains_key(&p.name) {
            return Err(format!(
                "duplicate profile name {} in {}",
                go_quote(&p.name),
                path
            ));
        }
        profiles.insert(p.name.clone(), p);
    }
    Ok(profiles)
}

pub fn resolve_rules(
    p: &Profile,
    profiles: &HashMap<String, Profile>,
    rule_ids: &HashSet<String>,
) -> Result<Vec<String>, String> {
    let mut visited = HashSet::new();
    let mut visiting = HashSet::new();
    let mut out = Vec::new();
    let mut seen = HashSet::new();

    fn walk(
        name: &str,
        profiles: &HashMap<String, Profile>,
        rule_ids: &HashSet<String>,
        visited: &mut HashSet<String>,
        visiting: &mut HashSet<String>,
        out: &mut Vec<String>,
        seen: &mut HashSet<String>,
    ) -> Result<(), String> {
        if visiting.contains(name) {
            return Err(format!(
                "circular profile inheritance involving {}",
                go_quote(name)
            ));
        }
        if visited.contains(name) {
            return Ok(());
        }
        let profile = profiles
            .get(name)
            .ok_or_else(|| format!("unknown profile {}", go_quote(name)))?;
        visiting.insert(name.to_string());
        for parent in &profile.inherits {
            walk(parent, profiles, rule_ids, visited, visiting, out, seen)?;
        }
        if let Some(rules) = &profile.rules {
            for raw in rules {
                let rule_id = raw.trim();
                if rule_id.is_empty() {
                    continue;
                }
                if !rule_ids.contains(rule_id) {
                    return Err(format!(
                        "profile {} references unknown rule {}",
                        go_quote(name),
                        go_quote(rule_id)
                    ));
                }
                if seen.contains(rule_id) {
                    continue;
                }
                seen.insert(rule_id.to_string());
                out.push(rule_id.to_string());
            }
        }
        visiting.remove(name);
        visited.insert(name.to_string());
        Ok(())
    }

    walk(
        &p.name,
        profiles,
        rule_ids,
        &mut visited,
        &mut visiting,
        &mut out,
        &mut seen,
    )?;
    Ok(out)
}

#[allow(dead_code)]
pub fn sorted_profile_names(profiles: &HashMap<String, Profile>) -> Vec<String> {
    let mut names: Vec<String> = profiles.keys().cloned().collect();
    names.sort();
    names
}

#[allow(dead_code)]
pub fn profile_map_sorted(profiles: &HashMap<String, Profile>) -> BTreeMap<String, Profile> {
    profiles
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}
