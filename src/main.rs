#![forbid(unsafe_code)]
//! sigmaos-accessibility — assistive-technology profile daemon CLI.
//!
//! Usage:
//!   sigmaos-accessibility [--store f] init
//!   sigmaos-accessibility [--store f] profile add <id> <name> |
//!                          profile list | profile get <id> |
//!                          profile remove <id> | profile use <id>
//!   sigmaos-accessibility [--store f] feature enable|disable|status <feature>
//!   sigmaos-accessibility [--store f] zoom <level> | zoom get
//!   sigmaos-accessibility [--store f] setting get|set|list [key] [value]
//!   sigmaos-accessibility [--store f] stats | current
//!
//! Features: screen-reader|magnification|high-contrast|keyboard-nav|
//! voice-control|switch-control|eye-tracking|alt-input|captions|audio-desc
//! Store: --store > $SIGMAOS_A11Y_STORE > XDG state sigmaos-accessibility/a11y.json.

use sigmaos_accessibility::{AccessibilityDaemon, AccessibilityFeature, AccessibilityProfile};
use std::path::PathBuf;
use std::process::ExitCode;

fn store_path(args: &[String]) -> PathBuf {
    if let Some(i) = args.iter().position(|a| a == "--store") {
        if let Some(p) = args.get(i + 1) {
            return PathBuf::from(p);
        }
    }
    if let Ok(p) = std::env::var("SIGMAOS_A11Y_STORE") {
        return PathBuf::from(p);
    }
    let base = std::env::var("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".local/state")))
        .unwrap_or_else(|_| PathBuf::from("/tmp"));
    base.join("sigmaos-accessibility").join("a11y.json")
}

fn strip_store(args: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut skip = false;
    for a in args {
        if skip {
            skip = false;
            continue;
        }
        if a == "--store" {
            skip = true;
            continue;
        }
        out.push(a.clone());
    }
    out
}

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-accessibility: {msg}");
    ExitCode::FAILURE
}

fn usage() -> ! {
    eprintln!(
        "usage: sigmaos-accessibility [--store f] init|profile|feature|zoom|setting|stats|current"
    );
    std::process::exit(2);
}

fn parse_feature(s: &str) -> Option<AccessibilityFeature> {
    Some(match s {
        "screen-reader" | "screenreader" => AccessibilityFeature::ScreenReader,
        "magnification" => AccessibilityFeature::Magnification,
        "high-contrast" => AccessibilityFeature::HighContrast,
        "keyboard-nav" => AccessibilityFeature::KeyboardNavigation,
        "voice-control" => AccessibilityFeature::VoiceControl,
        "switch-control" => AccessibilityFeature::SwitchControl,
        "eye-tracking" => AccessibilityFeature::EyeTracking,
        "alt-input" => AccessibilityFeature::AlternativeInput,
        "captions" => AccessibilityFeature::Captions,
        "audio-desc" => AccessibilityFeature::AudioDescription,
        _ => return None,
    })
}

fn save(d: &AccessibilityDaemon, path: &std::path::Path) -> Result<(), String> {
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    d.save_to(path).map_err(|e| format!("save: {e}"))
}

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let path = store_path(&raw);
    let args = strip_store(&raw);
    let Some(cmd) = args.first() else { usage() };
    let rest = &args[1..];

    let mut d = AccessibilityDaemon::new();
    let loaded = match d.load_from(&path) {
        Ok(l) => l,
        Err(e) => return fail(format!("load {}: {e}", path.display())),
    };
    // First run: seed defaults.
    if !loaded && cmd != "init" {
        d.initialize();
    }

    let mut dirty = cmd != "init";
    let result: Result<(), String> = match cmd.as_str() {
        "init" => {
            d = AccessibilityDaemon::new();
            d.initialize();
            println!("initialized accessibility daemon");
            Ok(())
        }
        "current" => {
            match d.get_current_profile() {
                Some(p) => {
                    println!("profile: {} ({})", p.id, p.name);
                    println!("zoom: {}", p.zoom_level);
                    println!("active: {}", p.is_assistive_active());
                    for f in p.get_enabled_features() {
                        println!("  feature: {f:?}");
                    }
                }
                None => println!("no current profile"),
            }
            dirty = false;
            Ok(())
        }
        "profile" => match rest.first().map(String::as_str) {
            Some("add") => {
                let (Some(id), Some(name)) = (rest.get(1), rest.get(2)) else {
                    usage()
                };
                let p = AccessibilityProfile::new(id.clone(), name.clone());
                d.add_profile(p);
                println!("{id}");
                Ok(())
            }
            Some("list") => {
                for p in d.get_all_profiles() {
                    println!(
                        "{}\t{}\tactive={}\tcurrent={}",
                        p.id,
                        p.name,
                        p.is_assistive_active(),
                        d.get_current_profile()
                            .map(|c| c.id == p.id)
                            .unwrap_or(false)
                    );
                }
                dirty = false;
                Ok(())
            }
            Some("get") => {
                let Some(id) = rest.get(1) else { usage() };
                match d.get_profile(id) {
                    Some(p) => {
                        println!("id: {}", p.id);
                        println!("name: {}", p.name);
                        println!("zoom: {}", p.zoom_level);
                        println!("screen_reader: {}", p.screen_reader_active);
                        println!("high_contrast: {}", p.high_contrast);
                        println!("keyboard_nav: {}", p.keyboard_navigation);
                        println!("voice_control: {}", p.voice_control);
                        println!("captions: {}", p.captions);
                        println!("settings: {}", p.settings.len());
                        dirty = false;
                        Ok(())
                    }
                    None => Err(format!("profile '{id}' not found")),
                }
            }
            Some("remove") => {
                let Some(id) = rest.get(1) else { usage() };
                if d.remove_profile(id) {
                    Ok(())
                } else {
                    Err(format!("profile '{id}' not found"))
                }
            }
            Some("use") => {
                let Some(id) = rest.get(1) else { usage() };
                if d.set_current_profile(id) {
                    println!("current profile: {id}");
                    Ok(())
                } else {
                    Err(format!("profile '{id}' not found"))
                }
            }
            _ => usage(),
        },
        "feature" => {
            let (Some(action), Some(fname)) = (rest.first(), rest.get(1)) else {
                usage()
            };
            let Some(f) = parse_feature(fname) else {
                return fail("unknown feature (see header)");
            };
            match action.as_str() {
                "enable" => {
                    if d.enable_feature(f) {
                        println!("enabled {fname}");
                        Ok(())
                    } else {
                        Err("no current profile".into())
                    }
                }
                "disable" => {
                    if d.disable_feature(f) {
                        println!("disabled {fname}");
                        Ok(())
                    } else {
                        Err("no current profile".into())
                    }
                }
                "status" => {
                    println!(
                        "{}",
                        if d.is_feature_enabled(&f) {
                            "on"
                        } else {
                            "off"
                        }
                    );
                    dirty = false;
                    Ok(())
                }
                _ => usage(),
            }
        }
        "zoom" => match rest.first().map(String::as_str) {
            Some("get") | None => {
                println!("{}", d.get_zoom_level());
                dirty = false;
                Ok(())
            }
            Some(level) => match level.parse::<f32>() {
                Ok(v) if v > 0.0 => {
                    if d.set_zoom_level(v) {
                        println!("zoom: {v}");
                        Ok(())
                    } else {
                        Err("no current profile".into())
                    }
                }
                _ => return fail("zoom must be a positive number"),
            },
        },
        "setting" => match rest.first().map(String::as_str) {
            Some("get") => {
                let Some(key) = rest.get(1) else { usage() };
                match d.get_setting(key) {
                    Some(s) => {
                        println!("{} = {}", s.key, s.value);
                        dirty = false;
                        Ok(())
                    }
                    None => Err(format!("setting '{key}' not found")),
                }
            }
            Some("set") => {
                let (Some(key), Some(value)) = (rest.get(1), rest.get(2)) else {
                    usage()
                };
                d.add_setting(sigmaos_accessibility::AccessibilitySetting {
                    key: key.clone(),
                    value: value.clone(),
                    description: String::new(),
                    feature: AccessibilityFeature::AlternativeInput,
                    enabled: true,
                });
                println!("{key} = {value}");
                Ok(())
            }
            Some("list") => {
                for s in d.get_all_settings() {
                    println!("{}\t{}\t{:?}", s.key, s.value, s.feature);
                }
                dirty = false;
                Ok(())
            }
            _ => usage(),
        },
        "stats" => {
            let s = d.get_statistics();
            println!("profiles: {}", s.total_profiles);
            println!("active_profiles: {}", s.active_profiles);
            println!("settings: {}", s.total_settings);
            println!("enabled_features: {}", s.enabled_features);
            println!("screen_reader_profiles: {}", s.screen_reader_profiles);
            println!("high_contrast_profiles: {}", s.high_contrast_profiles);
            dirty = false;
            Ok(())
        }
        _ => usage(),
    };

    match result {
        Ok(()) => {
            if dirty {
                if let Err(e) = save(&d, &path) {
                    return fail(e);
                }
            }
            ExitCode::SUCCESS
        }
        Err(e) => fail(e),
    }
}
