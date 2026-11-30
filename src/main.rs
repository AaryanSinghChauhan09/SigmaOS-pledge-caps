//! sigma-pledge — SigmaOS capability pledge CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_pledge_caps::Pledge`.
//! Pledge state persists as JSON under `$XDG_STATE_HOME/sigmaos/pledge.json`.
//! `freeze` is irreversible — once frozen, capabilities cannot be added.

use sigmaos_pledge_caps::{Cap, Pledge};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

const CAPS: &[(&str, Cap)] = &[
    ("file-read", Cap::FileRead),
    ("file-write", Cap::FileWrite),
    ("net-outbound", Cap::NetOutbound),
    ("net-inbound", Cap::NetInbound),
    ("exec", Cap::Exec),
    ("bind-privileged", Cap::BindPrivilegedPort),
    ("set-clock", Cap::SetClock),
    ("kernel-modules", Cap::KernelModules),
    ("set-id", Cap::SetId),
];

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/pledge.json")
}

fn load() -> Pledge {
    if let Ok(text) = fs::read_to_string(state_path()) {
        if let Ok(p) = serde_json::from_str::<Pledge>(&text) {
            return p;
        }
    }
    Pledge::empty()
}

fn save(p: &Pledge) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(p).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn parse_cap(s: &str) -> Result<Cap, String> {
    CAPS.iter()
        .find(|(n, _)| *n == s.to_lowercase())
        .map(|(_, c)| c.clone())
        .ok_or_else(|| format!("unknown capability '{s}'"))
}

fn usage() -> ! {
    eprintln!("usage: sigma-pledge <command> [args]");
    eprintln!("commands:");
    eprintln!("  allow <cap> [cap...]     grant capabilities (fails if frozen)");
    eprintln!("  drop <cap>               revoke a capability (fails if frozen)");
    eprintln!("  check <cap>              verify a capability is held");
    eprintln!("  freeze                   irreversibly freeze the pledge");
    eprintln!("  status                   frozen state, cap count, state path");
    eprintln!("  caps                     list all capability names");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut pledge = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "allow" => {
                if args.len() < 2 {
                    return Err("usage: sigma-pledge allow <cap> [cap...]".into());
                }
                for name in &args[1..] {
                    pledge.allow(parse_cap(name)?).map_err(|e| e.to_string())?;
                }
                save(&pledge)?;
                println!("granted {} capability/capabilities", args.len() - 1);
            }
            "drop" => {
                if args.len() != 2 {
                    return Err("usage: sigma-pledge drop <cap>".into());
                }
                if pledge.drop_cap(&parse_cap(&args[1])?) {
                    save(&pledge)?;
                    println!("dropped {}", args[1]);
                } else {
                    return Err(format!(
                        "capability '{}' not held or pledge frozen",
                        args[1]
                    ));
                }
            }
            "check" => {
                if args.len() != 2 {
                    return Err("usage: sigma-pledge check <cap>".into());
                }
                match pledge.check(&parse_cap(&args[1])?) {
                    Ok(()) => println!("held"),
                    Err(e) => return Err(e.to_string()),
                }
            }
            "freeze" => {
                pledge.freeze();
                save(&pledge)?;
                println!("pledge frozen (irreversible)");
            }
            "status" => {
                println!("frozen: {}", pledge.is_frozen());
                println!("capabilities: {}", pledge.cap_count());
                println!("state: {}", state_path().display());
            }
            "caps" => {
                for (name, _) in CAPS {
                    println!("{name}");
                }
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigma-pledge: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
