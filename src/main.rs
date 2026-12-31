use cnaax::app::{self, App, FailOn};
use cnaax::ui;
use cnaax::util::{go_quote, join_path};
use cnaax::version;
use std::env;
use std::process;

#[derive(Clone)]
struct Flags {
    rules_dir: String,
    profiles_dir: String,
    profile: String,
    role: String,
    json: bool,
    dry_run: bool,
    safe: bool,
    yes: bool,
    no_color: bool,
    exit_code: bool,
    fail_on: Option<FailOn>,
    args: Vec<String>,
}

impl Flags {
    fn defaults() -> Flags {
        Flags {
            rules_dir: default_rules_dir(),
            profiles_dir: default_profiles_dir(),
            profile: "standard".to_string(),
            role: "generic-server".to_string(),
            json: false,
            dry_run: false,
            safe: false,
            yes: false,
            no_color: false,
            exit_code: false,
            fail_on: None,
            args: Vec::new(),
        }
    }
}

enum ParseOutcome {
    Flags(Flags),
    Help,
    Error(String),
}

fn parse_bool(s: &str) -> Option<bool> {
    match s {
        "1" | "t" | "T" | "TRUE" | "true" | "True" => Some(true),
        "0" | "f" | "F" | "FALSE" | "false" | "False" => Some(false),
        _ => None,
    }
}

fn parse_flags(argv: &[String], defaults: &Flags) -> ParseOutcome {
    let mut flags = defaults.clone();

    let mut i = 0usize;
    while i < argv.len() {
        let s = &argv[i];
        if s.len() < 2 || !s.starts_with('-') {
            flags.args = argv[i..].to_vec();
            return ParseOutcome::Flags(flags);
        }
        let num_minuses = if s.as_bytes().get(1) == Some(&b'-') {
            if s.len() == 2 {
                flags.args = argv[i + 1..].to_vec();
                return ParseOutcome::Flags(flags);
            }
            2
        } else {
            1
        };
        let body = &s[num_minuses..];
        if body.is_empty() || body.starts_with('-') || body.starts_with('=') {
            return ParseOutcome::Error(format!("bad flag syntax: {}", s));
        }

        let (name, inline_value) = match body.find('=') {
            Some(idx) => (&body[..idx], Some(body[idx + 1..].to_string())),
            None => (body, None),
        };

        let is_bool = matches!(
            name,
            "json" | "dry-run" | "safe" | "yes" | "no-color" | "exit-code"
        );
        let is_string = matches!(name, "rules" | "profiles" | "profile" | "role" | "fail-on");

        if !is_bool && !is_string {
            if name == "help" || name == "h" {
                return ParseOutcome::Help;
            }
            return ParseOutcome::Error(format!("flag provided but not defined: -{}", name));
        }

        if is_bool {
            let val = match inline_value {
                Some(v) => match parse_bool(&v) {
                    Some(b) => b,
                    None => {
                        return ParseOutcome::Error(format!(
                            "invalid boolean value {} for -{}: parse error",
                            go_quote(&v),
                            name
                        ))
                    }
                },
                None => true,
            };
            match name {
                "json" => flags.json = val,
                "dry-run" => flags.dry_run = val,
                "safe" => flags.safe = val,
                "yes" => flags.yes = val,
                "no-color" => flags.no_color = val,
                "exit-code" => flags.exit_code = val,
                _ => {}
            }
            i += 1;
        } else {
            let val = match inline_value {
                Some(v) => v,
                None => {
                    if i + 1 >= argv.len() {
                        return ParseOutcome::Error(format!("flag needs an argument: -{}", name));
                    }
                    i += 1;
                    argv[i].clone()
                }
            };
            match name {
                "rules" => flags.rules_dir = val,
                "profiles" => flags.profiles_dir = val,
                "profile" => flags.profile = val,
                "role" => flags.role = val,
                "fail-on" => match app::parse_fail_on(&val) {
                    Ok(rule) => flags.fail_on = Some(rule),
                    Err(e) => return ParseOutcome::Error(e),
                },
                _ => {}
            }
            i += 1;
        }
    }
    ParseOutcome::Flags(flags)
}

fn print_flag_usage(cmd: &str, defaults: &Flags) {
    eprintln!("Usage of {}:", cmd);
    let entries: [(&str, &str, Option<&str>); 11] = [
        ("dry-run", "preview changes without applying them", None),
        ("exit-code", "for audit/verify, exit 1 when FAIL results are present", None),
        (
            "fail-on",
            "for audit/verify, exit 1 on matching status or severity (fail, warn, error, unsupported, skipped, not-applicable, any, info, low, medium, high, critical)",
            None,
        ),
        ("json", "machine-readable JSON output", None),
        ("no-color", "disable terminal colors (also honors NO_COLOR)", None),
        ("profile", "security profile", Some(defaults.profile.as_str())),
        ("profiles", "profiles directory", Some(defaults.profiles_dir.as_str())),
        ("role", "server role", Some(defaults.role.as_str())),
        ("rules", "rules directory", Some(defaults.rules_dir.as_str())),
        ("safe", "apply only controls accepted by the centralized safety policy", None),
        ("yes", "assume confirmation for permitted operations", None),
    ];
    for (name, desc, default) in entries {
        let is_string = matches!(name, "profile" | "profiles" | "role" | "rules" | "fail-on");
        if is_string {
            eprintln!("  -{} string", name);
        } else {
            eprintln!("  -{}", name);
        }
        let mut line = format!("    \t{}", desc);
        if let Some(def) = default {
            if !def.is_empty() {
                line.push_str(&format!(" (default {})", cnaax::util::go_quote(def)));
            }
        }
        eprintln!("{}", line);
    }
}

fn unexpected_args(cmd: &str, args: &[String]) -> String {
    format!(
        "unexpected argument(s) for {:?}: [{}] (flags must come before positional arguments)",
        cmd,
        args.join(" ")
    )
}

fn require_no_args(cmd: &str, args: &[String]) -> Result<(), String> {
    if !args.is_empty() {
        return Err(unexpected_args(cmd, args));
    }
    Ok(())
}

const SYSTEM_DATA_DIR: &str = "/usr/share/cnaax";

fn has_data_tree(dir: &str) -> bool {
    let root = std::path::Path::new(dir);
    root.join("rules").is_dir() && root.join("profiles").is_dir()
}

fn user_data_dir(xdg_data_home: Option<String>, home: Option<String>) -> Option<String> {
    if let Some(v) = xdg_data_home {
        if !v.is_empty() {
            return Some(join_path(&[&v, "cnaax"]));
        }
    }
    match home {
        Some(home) if !home.is_empty() => Some(join_path(&[&home, ".local", "share", "cnaax"])),
        _ => None,
    }
}

fn select_data_dir(
    is_root: bool,
    system_installed: bool,
    user_data: Option<&str>,
    user_installed: bool,
) -> String {
    if is_root {
        return SYSTEM_DATA_DIR.to_string();
    }
    if let Some(user) = user_data {
        if user_installed {
            return user.to_string();
        }
    }
    if system_installed {
        return SYSTEM_DATA_DIR.to_string();
    }
    user_data.unwrap_or(SYSTEM_DATA_DIR).to_string()
}

fn system_data_dir() -> String {
    let user = user_data_dir(env::var("XDG_DATA_HOME").ok(), env::var("HOME").ok());
    let user_installed = user.as_deref().map(has_data_tree).unwrap_or(false);
    select_data_dir(
        unsafe { libc::geteuid() } == 0,
        has_data_tree(SYSTEM_DATA_DIR),
        user.as_deref(),
        user_installed,
    )
}

fn default_rules_dir() -> String {
    if let Ok(v) = env::var("CNAAX_RULES_DIR") {
        if !v.is_empty() {
            return v;
        }
    }
    if let Ok(meta) = std::fs::metadata("rules") {
        if meta.is_dir() {
            return "rules".to_string();
        }
    }
    join_path(&[&system_data_dir(), "rules"])
}

fn default_profiles_dir() -> String {
    if let Ok(v) = env::var("CNAAX_PROFILES_DIR") {
        if !v.is_empty() {
            return v;
        }
    }
    if let Ok(meta) = std::fs::metadata("profiles") {
        if meta.is_dir() {
            return "profiles".to_string();
        }
    }
    join_path(&[&system_data_dir(), "profiles"])
}

fn usage() {
    ui::banner(version::HUMAN);
    println!();
    println!("  {}", ui::section_title("Usage"));
    println!("  cnaax detect");
    println!("  cnaax audit [--profile standard] [--role generic-server] [--json]");
    println!("  cnaax audit --exit-code | --fail-on warn|high|unsupported|...");
    println!("  cnaax plan [--profile strict] [--dry-run] [--json]");
    println!("  cnaax apply [--safe] [--dry-run] [--yes] [--role generic-server]");
    println!("  cnaax verify [--json]");
    println!("  cnaax rollback <transaction-id> [--json]");
    println!("  cnaax history [--json]");
    println!("  cnaax show <transaction-id> [--json]");
    println!("  cnaax rules list|validate [--rules DIR]");
    println!("  cnaax profile list|validate [--profiles DIR]");
    println!("  cnaax tui [--profile standard] [--role generic-server]");
    println!("  cnaax version");
    println!();
    println!(
        "  {}",
        ui::FAINT.s("Install: make install · Remove: make uninstall (scripts/install.sh, scripts/uninstall.sh)")
    );
    println!(
        "  {}",
        ui::FAINT.s("Tab switches TUI views · ? opens help · q twice quits")
    );
    println!();
    println!("  Flags must be given before positional arguments, for example:");
    println!("  cnaax rollback --json <transaction-id>.");
    println!();
    println!("  Valid roles: {}", cnaax::model::KNOWN_ROLES.join(", "));
}

fn effective_fail_on(flags: &Flags) -> Option<FailOn> {
    if let Some(rule) = flags.fail_on {
        return Some(rule);
    }
    if flags.exit_code {
        return Some(FailOn::Fail);
    }
    None
}

fn run_audit_command(application: &App, fail_on: Option<FailOn>) -> Result<i32, String> {
    let report = application.compute_audit()?;
    application.render_audit(&report)?;
    let failed = fail_on
        .map(|rule| app::audit_fails(&report, rule))
        .unwrap_or(false);
    Ok(if failed { 1 } else { 0 })
}

fn main() {
    let argv: Vec<String> = env::args().skip(1).collect();
    if argv.is_empty() {
        usage();
        process::exit(2);
    }

    let cmd = argv[0].clone();
    let defaults = Flags::defaults();
    let flags = match parse_flags(&argv[1..], &defaults) {
        ParseOutcome::Flags(f) => f,
        ParseOutcome::Help => {
            print_flag_usage(&cmd, &defaults);
            process::exit(0);
        }
        ParseOutcome::Error(e) => {
            eprintln!("{}", e);
            print_flag_usage(&cmd, &defaults);
            process::exit(2);
        }
    };

    if flags.no_color {
        ui::no_color();
    }

    match cmd.as_str() {
        "version" => {
            println!("{}", version::HUMAN);
            return;
        }
        "help" | "-h" | "--help" => {
            usage();
            return;
        }
        _ => {}
    }

    let audit_fail_on = effective_fail_on(&flags);
    let cfg = app::Config {
        rules_dir: flags.rules_dir,
        profiles_dir: flags.profiles_dir,
        profile: flags.profile,
        role: flags.role,
        json: flags.json,
        dry_run: flags.dry_run,
        safe: flags.safe,
        yes: flags.yes,
        no_color: flags.no_color,
    };

    let application = match App::new(cfg.clone()) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("Error: {}", e);
            process::exit(1);
        }
    };

    let mut err: Option<String> = None;
    match cmd.as_str() {
        "detect" => {
            if let Err(e) = require_no_args(&cmd, &flags.args) {
                err = Some(e);
            } else if let Err(e) = application.detect() {
                err = Some(e);
            }
        }
        "audit" => {
            if let Err(e) = require_no_args(&cmd, &flags.args) {
                err = Some(e);
            } else {
                match run_audit_command(&application, audit_fail_on) {
                    Ok(code) if code != 0 => process::exit(code),
                    Ok(_) => {}
                    Err(e) => err = Some(e),
                }
            }
        }
        "plan" => {
            if let Err(e) = require_no_args(&cmd, &flags.args) {
                err = Some(e);
            } else if let Err(e) = application.plan() {
                err = Some(e);
            }
        }
        "apply" => {
            if let Err(e) = require_no_args(&cmd, &flags.args) {
                err = Some(e);
            } else if let Err(e) = application.apply() {
                err = Some(e);
            }
        }
        "verify" => {
            if let Err(e) = require_no_args(&cmd, &flags.args) {
                err = Some(e);
            } else {
                match run_audit_command(&application, audit_fail_on) {
                    Ok(code) if code != 0 => process::exit(code),
                    Ok(_) => {}
                    Err(e) => err = Some(e),
                }
            }
        }
        "rollback" => {
            if flags.args.is_empty() {
                eprintln!("Usage: cnaax rollback <transaction-id>");
                process::exit(2);
            }
            if let Err(e) = require_no_args(&cmd, &flags.args[1..]) {
                err = Some(e);
            } else if let Err(e) = application.rollback(&flags.args[0]) {
                err = Some(e);
            }
        }
        "history" => {
            if let Err(e) = require_no_args(&cmd, &flags.args) {
                err = Some(e);
            } else if let Err(e) = application.history() {
                err = Some(e);
            }
        }
        "show" => {
            if flags.args.is_empty() {
                eprintln!("Usage: cnaax show <transaction-id>");
                process::exit(2);
            }
            if let Err(e) = require_no_args(&cmd, &flags.args[1..]) {
                err = Some(e);
            } else if let Err(e) = application.show(&flags.args[0]) {
                err = Some(e);
            }
        }
        "rules" => {
            let sub = flags
                .args
                .first()
                .cloned()
                .unwrap_or_else(|| "list".to_string());
            let rest: &[String] = if flags.args.is_empty() {
                &[]
            } else {
                &flags.args[1..]
            };
            if let Err(e) = require_no_args(&cmd, rest) {
                err = Some(e);
            } else {
                match sub.as_str() {
                    "list" => {
                        if let Err(e) = application.rules_list() {
                            err = Some(e);
                        }
                    }
                    "validate" => {
                        if let Err(e) = application.rules_validate() {
                            err = Some(e);
                        }
                    }
                    _ => err = Some(format!("unknown rules subcommand {:?}", sub)),
                }
            }
        }
        "profile" => {
            let sub = flags
                .args
                .first()
                .cloned()
                .unwrap_or_else(|| "list".to_string());
            let rest: &[String] = if flags.args.is_empty() {
                &[]
            } else {
                &flags.args[1..]
            };
            if let Err(e) = require_no_args(&cmd, rest) {
                err = Some(e);
            } else {
                match sub.as_str() {
                    "list" => {
                        if let Err(e) = application.profile_list() {
                            err = Some(e);
                        }
                    }
                    "validate" => {
                        if let Err(e) = application.profile_validate() {
                            err = Some(e);
                        }
                    }
                    _ => err = Some(format!("unknown profile subcommand {:?}", sub)),
                }
            }
        }
        "tui" => {
            if let Err(e) = require_no_args(&cmd, &flags.args) {
                err = Some(e);
            } else if let Err(e) = cnaax::tui::run(cfg) {
                err = Some(e);
            }
        }
        _ => {
            err = Some(format!("unknown command {:?}", cmd));
            usage();
        }
    }

    if let Some(e) = err {
        eprintln!("Error: {}", e);
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::{select_data_dir, user_data_dir};

    #[test]
    fn data_dir_prefers_installed_user_tree_then_system_package() {
        assert_eq!(
            select_data_dir(false, true, Some("/xdg/cnaax"), true),
            "/xdg/cnaax"
        );
        assert_eq!(
            select_data_dir(false, true, Some("/xdg/cnaax"), false),
            "/usr/share/cnaax"
        );
        assert_eq!(
            select_data_dir(false, false, Some("/xdg/cnaax"), false),
            "/xdg/cnaax"
        );
        assert_eq!(
            select_data_dir(false, false, None, false),
            "/usr/share/cnaax"
        );
    }

    #[test]
    fn data_dir_root_always_uses_system_package() {
        assert_eq!(
            select_data_dir(true, false, Some("/xdg/cnaax"), true),
            "/usr/share/cnaax"
        );
        assert_eq!(
            select_data_dir(true, true, Some("/xdg/cnaax"), false),
            "/usr/share/cnaax"
        );
    }

    #[test]
    fn user_data_dir_honors_xdg_then_home() {
        assert_eq!(
            user_data_dir(Some("/xdg".into()), Some("/home/u".into())),
            Some("/xdg/cnaax".into())
        );
        assert_eq!(
            user_data_dir(Some(String::new()), Some("/home/u".into())),
            Some("/home/u/.local/share/cnaax".into())
        );
        assert_eq!(
            user_data_dir(None, Some("/home/u".into())),
            Some("/home/u/.local/share/cnaax".into())
        );
        assert_eq!(user_data_dir(None, None), None);
    }
}
