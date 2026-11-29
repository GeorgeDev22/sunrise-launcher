//! Staged built-in mods (`<build>/builtins/<id>/`) for the Sunrise Extras menu
//! and the Installed page's required-library rows.
//!
//! Built-in toggles are stored as explicit `mod.<id>:true` / `mod.<id>:false`
//! entries in the profile's `sunrise-mods.txt` so toggling an extra never
//! modifies `sunrise-native-mods/` or triggers a native rebuild.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io;
use std::path::Path;
use sunrise_launcher_smod::dependencies::{self, Overrides};
use sunrise_launcher_smod::manifest::{self, Manifest, Package, Side};
use sunrise_launcher_smod::mod_list;

/// One user-facing Sunrise Extra (`builtin = true`, `library = false`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtraRow {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub version: String,
    /// Whether the built-in will load on the next launch (either on by choice or required).
    pub enabled: bool,
    /// Display names of enabled mods that require this built-in; non-empty locks the switch on.
    pub required_by: Vec<String>,
}

/// One pure built-in library (`builtin = true`, `library = true`), shown on Installed
/// only while at least one enabled mod requires it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequiredLibrary {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub version: String,
    /// Display names of enabled mods that require this library.
    pub required_by: Vec<String>,
}

/// Resolved built-ins for a profile + game build.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResolvedBuiltins {
    pub extras: Vec<ExtraRow>,
    pub libraries: Vec<RequiredLibrary>,
}

/// Read all valid built-in manifests staged under `<build_dir>/builtins/`.
pub fn staged(build_dir: &Path) -> Vec<Manifest> {
    let dir = build_dir.join(mod_list::BUILTINS_DIR);
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Ok(package) = Package::read(&path) else {
            continue;
        };
        if package.manifest.builtin {
            out.push(package.manifest);
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
    out
}

/// Save a built-in mod's on/off toggle in `<home>/sunrise-mods.txt`.
pub fn set_enabled(home: &Path, id: &str, on: bool) -> io::Result<()> {
    mod_list::set_builtin_enabled(home, id, on).map_err(io::Error::other)
}

/// Resolve all staged built-ins for `build_dir` against the profile at `home`.
pub fn resolve(build_dir: &Path, home: &Path) -> ResolvedBuiltins {
    let builtins = staged(build_dir);
    if builtins.is_empty() {
        return ResolvedBuiltins::default();
    }
    let mods_txt = std::fs::read_to_string(home.join(mod_list::FILE)).unwrap_or_default();
    let (explicit_on, explicit_off) = parse_mod_toggles(&mods_txt);
    let third_party = enabled_third_party(home, &explicit_on);
    let overrides = Overrides::read(&home.join(mod_list::DIR)).unwrap_or_default();
    resolve_from(
        &builtins,
        &third_party,
        &explicit_on,
        &explicit_off,
        &overrides,
    )
}

fn parse_mod_toggles(text: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut state: BTreeMap<String, bool> = BTreeMap::new();
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("mod.") else {
            continue;
        };
        let Some((id, value)) = rest.split_once(':') else {
            continue;
        };
        match value.trim() {
            "true" => {
                state.insert(id.to_owned(), true);
            }
            "false" => {
                state.insert(id.to_owned(), false);
            }
            _ => {}
        }
    }
    let mut on = BTreeSet::new();
    let mut off = BTreeSet::new();
    for (id, enabled) in state {
        if enabled {
            on.insert(id);
        } else {
            off.insert(id);
        }
    }
    (on, off)
}

fn enabled_third_party(home: &Path, explicit_on: &BTreeSet<String>) -> Vec<Manifest> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for folder in [mod_list::DIR, mod_list::NATIVE_DIR] {
        for path in manifest::find(&home.join(folder)) {
            let Ok(package) = Package::read(&path) else {
                continue;
            };
            let m = package.manifest;
            if m.builtin || !explicit_on.contains(&m.id) {
                continue;
            }
            if seen.insert(m.id.clone()) {
                out.push(m);
            }
        }
    }
    out
}

fn resolve_from(
    builtins: &[Manifest],
    third_party: &[Manifest],
    explicit_on: &BTreeSet<String>,
    explicit_off: &BTreeSet<String>,
    overrides: &Overrides,
) -> ResolvedBuiltins {
    // Pure libraries (`library = true`) never turn on by choice: mark them off in `disabled`
    // so `resolve_effective_mods` activates them strictly when required by an enabled mod.
    let mut disabled = explicit_off.clone();
    let mut enabled_explicit = explicit_on.clone();
    for b in builtins {
        if b.library {
            enabled_explicit.remove(&b.id);
            disabled.insert(b.id.clone());
        }
    }

    let available: Vec<&Manifest> = builtins.iter().chain(third_party.iter()).collect();
    let effective = dependencies::resolve_effective_mods(
        &available,
        &enabled_explicit,
        &disabled,
        Side::Client,
        overrides,
    )
    .unwrap_or_else(|_| {
        // Fall back gracefully if an unrelated third-party mod has a missing dependency.
        let only_builtins: Vec<&Manifest> = builtins.iter().collect();
        dependencies::resolve_effective_mods(
            &only_builtins,
            &enabled_explicit,
            &disabled,
            Side::Client,
            overrides,
        )
        .unwrap_or_default()
    });

    let display_names: HashMap<&str, &str> = available
        .iter()
        .map(|m| (m.id.as_str(), m.name.as_str()))
        .collect();
    let builtin_ids: BTreeSet<&str> = builtins.iter().map(|b| b.id.as_str()).collect();
    let mut direct_dependents: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for owner in &available {
        if !effective.enabled.contains(&owner.id) {
            continue;
        }
        for (target_id, dep) in &owner.dependencies {
            let details = dep.details();
            if details.optional
                || details.side == Side::Server
                || overrides.get(&owner.id, target_id).is_some()
                || !builtin_ids.contains(target_id.as_str())
                || !effective.enabled.contains(target_id)
            {
                continue;
            }
            let owner_name = display_names
                .get(owner.id.as_str())
                .copied()
                .unwrap_or(owner.id.as_str());
            direct_dependents
                .entry(target_id.as_str())
                .or_default()
                .insert(owner_name.to_owned());
        }
    }

    let mut extras = Vec::new();
    let mut libraries = Vec::new();
    for b in builtins {
        let enabled = effective.enabled.contains(&b.id);
        let required_by: Vec<String> = direct_dependents
            .remove(b.id.as_str())
            .map_or_else(Vec::new, |set| set.into_iter().collect());
        if b.library {
            if enabled && !required_by.is_empty() {
                libraries.push(RequiredLibrary {
                    id: b.id.clone(),
                    name: b.name.clone(),
                    description: b.description.clone(),
                    version: b.version.clone(),
                    required_by,
                });
            }
        } else {
            extras.push(ExtraRow {
                id: b.id.clone(),
                name: b.name.clone(),
                description: b.description.clone(),
                version: b.version.clone(),
                enabled,
                required_by,
            });
        }
    }
    ResolvedBuiltins { extras, libraries }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native_status;

    fn write_builtin(build_dir: &Path, id: &str, toml: &str) {
        let dir = build_dir.join(mod_list::BUILTINS_DIR).join(id);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(manifest::MANIFEST), toml).unwrap();
    }

    fn write_content_mod(home: &Path, id: &str, toml: &str) {
        let dir = home.join(mod_list::DIR).join(id);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(manifest::MANIFEST), toml).unwrap();
    }

    #[test]
    fn static_extra_toggle_persists_without_triggering_native_rebuild() {
        let build = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        write_builtin(
            build.path(),
            "sunrise_controllers",
            "id = 'sunrise_controllers'\nname = 'Controller Support'\nversion = '1.0.0'\n\
             description = 'Play with a gamepad.'\nbuiltin = true\ndefault_enabled = true\n",
        );

        let initial = resolve(build.path(), home.path());
        assert_eq!(initial.extras.len(), 1);
        assert!(initial.extras[0].enabled);
        assert!(initial.extras[0].required_by.is_empty());
        assert!(initial.libraries.is_empty());

        set_enabled(home.path(), "sunrise_controllers", false).unwrap();
        let txt = std::fs::read_to_string(home.path().join(mod_list::FILE)).unwrap();
        assert!(txt.contains("mod.sunrise_controllers:false"), "{txt}");
        assert!(native_status::enabled(home.path()).is_empty());

        let off = resolve(build.path(), home.path());
        assert!(!off.extras[0].enabled);

        set_enabled(home.path(), "sunrise_controllers", true).unwrap();
        let txt = std::fs::read_to_string(home.path().join(mod_list::FILE)).unwrap();
        assert!(txt.contains("mod.sunrise_controllers:true"), "{txt}");
        assert!(native_status::enabled(home.path()).is_empty());

        let on = resolve(build.path(), home.path());
        assert!(on.extras[0].enabled);
    }

    #[test]
    fn required_builtin_and_library_lock_on_without_rewriting_saved_toggle() {
        let build = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        write_builtin(
            build.path(),
            "sunrise_controllers",
            "id = 'sunrise_controllers'\nname = 'Controller Support'\nversion = '1.0.0'\n\
             builtin = true\ndefault_enabled = true\n",
        );
        write_builtin(
            build.path(),
            "sunrise_ui_lib",
            "id = 'sunrise_ui_lib'\nname = 'Sunrise UI Library'\nversion = '1.0.0'\n\
             builtin = true\ndefault_enabled = false\nlibrary = true\n",
        );

        // Player turns Controller Support off; pure library is not shown in Extras or Libraries.
        set_enabled(home.path(), "sunrise_controllers", false).unwrap();
        let before = resolve(build.path(), home.path());
        assert_eq!(before.extras.len(), 1);
        assert!(!before.extras[0].enabled);
        assert!(before.libraries.is_empty());

        // An enabled third-party mod requires both built-ins.
        write_content_mod(
            home.path(),
            "gamepad_hud",
            "id = 'gamepad_hud'\nname = 'Gamepad HUD'\nversion = '1.0.0'\n\
             api = '0.2'\ncapabilities = ['registries']\n\
             [dependencies]\nsunrise_controllers = '^1'\nsunrise_ui_lib = '^1'\n",
        );
        mod_list::set_builtin_enabled(home.path(), "gamepad_hud", true).unwrap();

        let with_dep = resolve(build.path(), home.path());
        assert_eq!(with_dep.extras.len(), 1);
        assert!(with_dep.extras[0].enabled);
        assert_eq!(with_dep.extras[0].required_by, vec!["Gamepad HUD"]);
        assert_eq!(with_dep.libraries.len(), 1);
        assert_eq!(with_dep.libraries[0].id, "sunrise_ui_lib");
        assert_eq!(with_dep.libraries[0].required_by, vec!["Gamepad HUD"]);

        // Saved toggle in sunrise-mods.txt was never rewritten.
        let txt = std::fs::read_to_string(home.path().join(mod_list::FILE)).unwrap();
        assert!(txt.contains("mod.sunrise_controllers:false"), "{txt}");

        // Turning the dependent off returns Controller Support to off and hides the library.
        mod_list::set_builtin_enabled(home.path(), "gamepad_hud", false).unwrap();
        let after = resolve(build.path(), home.path());
        assert!(!after.extras[0].enabled);
        assert!(after.extras[0].required_by.is_empty());
        assert!(after.libraries.is_empty());
    }
}
