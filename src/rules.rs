use crate::fsutil::{self, Fs, OsFs};
use crate::model::*;
use crate::util::join_path;
use std::fs;
use std::os::unix::ffi::OsStrExt;

/// go_ext mirrors Go's filepath.Ext on Unix. Unlike Rust's
/// Path::extension(), a file named ".yaml" has extension ".yaml".
fn go_ext(path: &str) -> &str {
    let base = match path.rfind('/') {
        Some(i) => &path[i + 1..],
        None => path,
    };
    match base.rfind('.') {
        Some(i) => &base[i..],
        None => "",
    }
}

fn is_yaml_path(path: &str) -> bool {
    let ext = go_ext(path).to_ascii_lowercase();
    ext == ".yaml" || ext == ".yml"
}

fn walk_dir(cur: &str, is_root: bool, out: &mut Vec<String>) -> Result<(), String> {
    if is_root {
        let meta = fs::symlink_metadata(cur)
            .map_err(|e| fsutil::path_err("lstat", cur, e).to_string())?;
        if !meta.is_dir() {
            if is_yaml_path(cur) {
                out.push(cur.to_string());
            }
            return Ok(());
        }
    }

    let rd = fs::read_dir(cur).map_err(|e| fsutil::path_err("open", cur, e).to_string())?;
    let mut entries: Vec<(Vec<u8>, String, bool)> = Vec::new();
    for entry in rd {
        let entry = entry.map_err(|e| fsutil::path_err("readdirent", cur, e).to_string())?;
        let name_os = entry.file_name();
        let name = String::from_utf8_lossy(name_os.as_bytes()).to_string();
        let child = join_path(&[cur, &name]);
        let ft = entry
            .file_type()
            .map_err(|e| fsutil::path_err("lstat", &child, e).to_string())?;
        entries.push((name_os.as_bytes().to_vec(), child, ft.is_dir()));
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    for (_, child, is_dir) in entries {
        if is_dir {
            walk_dir(&child, false, out)?;
        } else if is_yaml_path(&child) {
            out.push(child);
        }
    }
    Ok(())
}

/// Lists YAML files below dir with Go filepath.WalkDir ordering and error
/// semantics.
pub fn walk_yaml_files(dir: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    walk_dir(dir, true, &mut out)?;
    Ok(out)
}

fn read_rule_file(path: &str) -> Result<Rule, String> {
    let data = OsFs
        .read_file(path)
        .map_err(|e| e.to_string())?;
    let text = std::str::from_utf8(&data).map_err(|e| format!("yaml: invalid UTF-8: {}", e))?;
    serde_yaml::from_str::<Rule>(text).map_err(|e| e.to_string())
}

pub fn load_dir(dir: &str) -> Result<Vec<Rule>, String> {
    let files = walk_yaml_files(dir)?;
    let mut rules = Vec::new();
    for path in files {
        let mut rule = read_rule_file(&path)?;
        rule.severity = parse_severity(&rule.severity);
        rule.change_risk = parse_risk(&rule.change_risk);
        rule.lockout_risk = parse_risk(&rule.lockout_risk);
        rules.push(rule);
    }
    Ok(rules)
}
