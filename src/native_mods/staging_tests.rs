//! Concurrency and per-build staging regression tests for `native_mods`.
use super::*;

#[cfg(unix)]
mod concurrent {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    const PINNED: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const MIXINS: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const DEVELOPER: &str = "developer-concurrent-staging";
    const CHILD: &str = "SUNRISE_NATIVE_CONCURRENT_STAGING_CHILD";
    const TEST: &str =
        "native_mods::staging_tests::concurrent::concurrent_profile_builds_isolate_staging_and_select_own_mods";

    fn pack_smod(home: &Path, id: &str, body: &str) {
        let mods_dir = home.join(INSTALLED);
        fs::create_dir_all(&mods_dir).unwrap();
        let manifest = format!(
            "id='{id}'\nname='{id}'\nversion='0.1.0'\napi='{}'\ncapabilities=['registries']\n[native]\ngame='26.3'\nsunrise='{PINNED}'\nmixins='{MIXINS}'\n",
            sunrise_launcher_smod::manifest::API,
        );
        let cargo = format!(
            "[package]\nname='{id}'\nversion='0.1.0'\n[dependencies]\nsunrise-client='0.1'\n"
        );
        let bytes = sunrise_launcher_smod::manifest::Package::write_files(
            &manifest,
            &[
                ("Cargo.toml", cargo.as_bytes()),
                ("Cargo.lock", b"version = 4\n".as_slice()),
                ("src/lib.rs", body.as_bytes()),
            ],
        )
        .unwrap();
        fs::write(mods_dir.join(format!("{id}.smod")), bytes).unwrap();
        crate::browser::mod_list::set_enabled(home, id, true).unwrap();
    }

    fn write_fixture_tools(fixture: &Path) -> (PathBuf, PathBuf, PathBuf) {
        let bin = fixture.join("bin");
        fs::create_dir_all(&bin).unwrap();
        for name in ["cc", "pkg-config"] {
            let program = bin.join(name);
            fs::write(&program, b"#!/bin/sh\nexit 0\n").unwrap();
            fs::set_permissions(&program, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let sdk = fixture.join("prebuilt");
        let runtime = sdk.join("runtime/bin");
        fs::create_dir_all(&runtime).unwrap();
        fs::write(sdk.join("sunrise-prebuilt.json"), b"fixture package").unwrap();
        fs::write(runtime.join(backend::CLIENT), b"fixture client").unwrap();

        let tool = fixture.join("developer-tool");
        fs::write(
            &tool,
            r#"#!/usr/bin/env python3
import hashlib
import json
from pathlib import Path
import sys
import time

here = Path(__file__).parent
plan = json.loads(input())
if sys.argv[1] == 'native-layout':
    sdk = Path(plan['prebuilt'])
    print(json.dumps({'package': {name: str(sdk / name) for name in ('runtime', 'api', 'engine')}}))
    sys.exit(0)
assert sys.argv[1] == 'native-build', sys.argv
mods_dir = Path(plan['mods'])
mod_ids = sorted(entry.name for entry in mods_dir.iterdir() if entry.is_dir())
assert mod_ids, f'no staged mods in {mods_dir}'
for mod in mod_ids:
    for rel in ('sunrise-mod.toml', 'Cargo.toml', 'src/lib.rs'):
        assert (mods_dir / mod / rel).is_file(), f'missing {mod}/{rel}'
with (here / 'seen-builds.jsonl').open('a') as log:
    print(json.dumps(mod_ids), file=log)

entered = here / 'first-in-build'
release = here / 'release-first'
if not entered.exists():
    entered.write_text(','.join(mod_ids))
    deadline = time.monotonic() + 10.0
    while not release.exists() and time.monotonic() < deadline:
        time.sleep(0.05)

work = Path(plan['work'])
work.mkdir(parents=True, exist_ok=True)
ext = 'dylib' if sys.platform == 'darwin' else 'so'
rev = (here / 'revision').read_text()
rust_ver = (here / 'rust-version').read_text()
client_name = (here / 'client-name').read_text()
records = []
libraries = []
for mod in mod_ids:
    name = f'lib{mod}.{ext}'
    lib = work / name
    lib.write_bytes(mod.encode())
    libraries.append(str(lib))
    records.append({
        'file': name,
        'sha256': hashlib.sha256(mod.encode()).hexdigest(),
        'kind': 'mod',
        'mod': mod,
        'identity': f'{rev} {mod} 0.1.0 {rust_ver} unwind',
    })
print(json.dumps({
    'event': 'built',
    'route': 'prebuilt-api',
    'binary': str(Path(plan['package']['runtime']) / 'bin' / client_name),
    'libraries': libraries,
    'records': records,
    'mods': mod_ids,
    'internals': {},
}))
"#,
        )
        .unwrap();
        fs::set_permissions(&tool, fs::Permissions::from_mode(0o700)).unwrap();
        fs::write(fixture.join("revision"), PINNED).unwrap();
        fs::write(fixture.join("rust-version"), rust_toolchain::VERSION).unwrap();
        fs::write(fixture.join("client-name"), backend::CLIENT).unwrap();
        (bin, sdk, tool)
    }

    fn install_developer_base() {
        let dir = backend::version_dir(DEVELOPER);
        fs::create_dir_all(backend::resources(DEVELOPER)).unwrap();
        fs::write(
            backend::resources(DEVELOPER).join("sunrise-resources.json"),
            "{}",
        )
        .unwrap();
        fs::write(
            dir.join("developer.json"),
            format!(r#"{{"revision":"{PINNED}"}}"#),
        )
        .unwrap();
        fs::write(dir.join(backend::CLIENT), b"fixture client").unwrap();
        fs::write(dir.join(".installed"), "").unwrap();

        let host = rust_toolchain::host().unwrap();
        let rust =
            rust_toolchain::root().join(format!("{}-{}", rust_toolchain::VERSION, host.target));
        fs::create_dir_all(&rust).unwrap();
        fs::write(rust.join(".installed"), b"").unwrap();
    }

    #[test]
    fn concurrent_profile_builds_isolate_staging_and_select_own_mods() {
        if std::env::var_os(CHILD).is_none() {
            let home = tempfile::tempdir().unwrap();
            let fixture = home.path().join("fixture");
            fs::create_dir_all(&fixture).unwrap();
            let (bin, sdk, tool) = write_fixture_tools(&fixture);
            let path = std::env::var_os("PATH").unwrap_or_default();
            let path = std::env::join_paths([bin].into_iter().chain(std::env::split_paths(&path)))
                .unwrap();
            let output = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", TEST, "--nocapture"])
                .env(CHILD, &fixture)
                .env("SUNRISE_LAUNCHER_HOME", home.path().join("launcher"))
                .env("SUNRISE_HOME", home.path().join("home"))
                .env(
                    "SUNRISE_LAUNCHER_LOCATION_FILE",
                    home.path().join("location"),
                )
                .env("SUNRISE_NO_KEYCHAIN", "1")
                .env("SUNRISE_LAUNCHER_NO_SELF_UPDATE", "1")
                .env("XDG_DATA_HOME", home.path().join("data"))
                .env("XDG_CONFIG_HOME", home.path().join("config"))
                .env("PATH", path)
                .env(sdk_cache::DEVELOPER_SDK, sdk)
                .env(sdk_cache::DEVELOPER_TOOL, tool)
                .env_remove(sdk_cache::BASE_VAR)
                .output()
                .unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(
                output.status.success(),
                "{stdout}\n{}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(
                stdout.contains("1 passed; 0 failed"),
                "child did not run {TEST}: {stdout}"
            );
            return;
        }

        let fixture = PathBuf::from(std::env::var_os(CHILD).unwrap());
        install_developer_base();
        ask_unreviewed_with(|_| true);

        let profile_a = instances::create("Profile A", None).unwrap();
        let profile_b = instances::create("Profile B", None).unwrap();
        pack_smod(&profile_a.home, "alpha", "pub fn alpha() {}\n");
        pack_smod(&profile_b.home, "beta", "pub fn beta() {}\n");

        let entered = fixture.join("first-in-build");
        let release = fixture.join("release-first");
        let steps_a = Mutex::new(Vec::new());
        let steps_b = Mutex::new(Vec::new());

        let (res_a, res_b) = std::thread::scope(|scope| {
            let a = scope.spawn(|| {
                build_installed(
                    DEVELOPER,
                    &profile_a,
                    Some(Profile::Optimized),
                    false,
                    &Cancellation::default(),
                    |step| steps_a.lock().unwrap().push(step),
                    || None,
                )
            });
            let b = scope.spawn(|| {
                let deadline = Instant::now() + Duration::from_secs(10);
                while !entered.exists() && Instant::now() < deadline {
                    std::thread::sleep(Duration::from_millis(20));
                }
                assert!(entered.exists(), "first build never entered native-build");
                build_installed(
                    DEVELOPER,
                    &profile_b,
                    Some(Profile::Optimized),
                    false,
                    &Cancellation::default(),
                    |step| {
                        if step == Step::Waiting {
                            assert!(
                                !root().join("installed.incoming").exists(),
                                "shared installed.incoming must not be created"
                            );
                            let _ = fs::write(&release, b"go");
                        }
                        steps_b.lock().unwrap().push(step);
                    },
                    || None,
                )
            });
            (a.join().unwrap(), b.join().unwrap())
        });

        let ClientBuild::Native(ver_a) = res_a.expect("profile A build failed") else {
            panic!("expected native build for profile A");
        };
        let ClientBuild::Native(ver_b) = res_b.expect("profile B build failed") else {
            panic!("expected native build for profile B");
        };
        assert_ne!(
            ver_a, ver_b,
            "distinct mod sets must produce distinct builds"
        );

        let steps_b = steps_b.into_inner().unwrap();
        assert!(
            steps_b.contains(&Step::Waiting),
            "profile B should wait on profile A's build lease: {steps_b:?}"
        );
        assert!(
            !steps_b.contains(&Step::Plan(Plan::UpToDate, Profile::Optimized)),
            "profile B must not report UpToDate against profile A's build: {steps_b:?}"
        );

        let seen: Vec<Vec<String>> = fs::read_to_string(fixture.join("seen-builds.jsonl"))
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(
            seen,
            vec![vec!["alpha".to_string()], vec!["beta".to_string()]]
        );

        let mods_a: Vec<String> = crate::native_status::included(&ver_a)
            .unwrap()
            .into_iter()
            .map(|m| m.id)
            .collect();
        let mods_b: Vec<String> = crate::native_status::included(&ver_b)
            .unwrap()
            .into_iter()
            .map(|m| m.id)
            .collect();
        assert_eq!(mods_a, vec!["alpha"]);
        assert_eq!(mods_b, vec!["beta"]);

        assert_eq!(
            instances::find(&profile_a.id).unwrap().version.as_deref(),
            Some(ver_a.as_str())
        );
        assert_eq!(
            instances::find(&profile_b.id).unwrap().version.as_deref(),
            Some(ver_b.as_str())
        );
        assert!(!root().join("installed.incoming").exists());
        assert!(fs::read_dir(root()).unwrap().flatten().all(|e| !e
            .file_name()
            .to_string_lossy()
            .starts_with(".native-input-")));

        // Re-running each profile now reports UpToDate against its own build with no new compile.
        for (profile, expected) in [(&profile_a, &ver_a), (&profile_b, &ver_b)] {
            let fresh = instances::find(&profile.id).unwrap();
            let rerun_steps = std::cell::RefCell::new(Vec::new());
            let built = build_installed(
                DEVELOPER,
                &fresh,
                Some(Profile::Optimized),
                false,
                &Cancellation::default(),
                |step| rerun_steps.borrow_mut().push(step),
                || None,
            )
            .unwrap();
            assert!(
                matches!(&built, ClientBuild::Native(found) if found == expected),
                "{built:?}"
            );
            assert_eq!(
                rerun_steps.into_inner(),
                vec![Step::Plan(Plan::UpToDate, Profile::Optimized)]
            );
        }
        let seen_after = fs::read_to_string(fixture.join("seen-builds.jsonl")).unwrap();
        assert_eq!(seen_after.lines().count(), 2);
    }
}

#[test]
fn planning_routes_uses_transient_staging_without_installed_routes() {
    let _guard = crate::native_mods::tests::scratch_state();
    let home = tempfile::tempdir().unwrap();
    let mods_dir = home.path().join(INSTALLED);
    fs::create_dir_all(&mods_dir).unwrap();
    let manifest = format!(
        "id='route_check'\nname='route_check'\nversion='0.1.0'\napi='{}'\ncapabilities=['registries']\n[native]\ngame='26.3'\nsunrise='{}'\nmixins='{}'\n",
        sunrise_launcher_smod::manifest::API,
        "a".repeat(40),
        "b".repeat(40),
    );
    let bytes = sunrise_launcher_smod::manifest::Package::write_files(
        &manifest,
        &[
            (
                "Cargo.toml",
                b"[package]\nname='route_check'\nversion='0.1.0'\n[dependencies]\nsunrise-client='0.1'\n"
                    .as_slice(),
            ),
            ("src/lib.rs", b"pub fn route_check() {}\n".as_slice()),
        ],
    )
    .unwrap();
    fs::write(mods_dir.join("route_check.smod"), bytes).unwrap();
    crate::browser::mod_list::set_enabled(home.path(), "route_check", true).unwrap();

    let legacy = root().join("installed.routes");
    let _ = fs::remove_dir_all(&legacy);

    let routes = planning::routes(home.path(), None).unwrap();
    assert!(
        matches!(&routes.mods[..], [(id, Route::Unchecked { reason })]
            if id == "route_check" && reason.contains("Install Sunrise first")),
        "{routes:?}"
    );
    assert!(
        !legacy.exists(),
        "planning::routes must not create shared installed.routes"
    );
    assert!(fs::read_dir(root()).unwrap().flatten().all(|e| !e
        .file_name()
        .to_string_lossy()
        .starts_with(".native-routes-")));
}
