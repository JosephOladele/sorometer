//! Runs the `sorometer` binary end to end on scenarios that need no WASM
//! (the Stellar Asset Contract is built into the host).

use std::{fs, path::PathBuf, process::Command};

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_sorometer"))
}

fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(&dir).unwrap();
    dir
}

const TRANSFER: &str = r#"
accounts = ["alice", "bob"]

[[tokens]]
name = "usdc"
admin = "alice"
mint = { alice = 1_000_000 }

[[calls]]
name = "transfer"
contract = "usdc"
function = "transfer"
args = ["@alice", "@bob", "i128:100"]
"#;

#[test]
fn run_prints_a_table_and_writes_json() {
    let dir = scratch("run");
    let config = dir.join("sorometer.toml");
    let report = dir.join("report.json");
    fs::write(&config, TRANSFER).unwrap();

    let out = bin()
        .args(["run", "-c"])
        .arg(&config)
        .arg("-o")
        .arg(&report)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{stdout}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(stdout.contains("transfer"), "{stdout}");
    let json = fs::read_to_string(&report).unwrap();
    assert!(json.contains("\"instructions\""), "{json}");
}

#[test]
fn budget_overrun_exits_1() {
    let dir = scratch("budget");
    let config = dir.join("sorometer.toml");
    let budget = dir.join("budget.toml");
    fs::write(&config, TRANSFER).unwrap();
    fs::write(&budget, "[calls.transfer]\ninstructions = 1\n").unwrap();

    let out = bin()
        .args(["run", "-c"])
        .arg(&config)
        .arg("--budget")
        .arg(&budget)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("over its budget of 1"));
}

#[test]
fn bad_scenario_exits_2_with_the_reason() {
    let dir = scratch("bad");
    let config = dir.join("sorometer.toml");
    fs::write(&config, TRANSFER.replace("i128:100", "i128:lots")).unwrap();

    let out = bin().args(["run", "-c"]).arg(&config).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("not a valid i128"));
}

#[test]
fn init_refuses_to_overwrite() {
    let dir = scratch("init");
    let config = dir.join("sorometer.toml");
    let _ = fs::remove_file(&config);
    assert!(bin().arg("init").arg(&config).status().unwrap().success());
    let again = bin().arg("init").arg(&config).output().unwrap();
    assert_eq!(again.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&again.stderr).contains("--force"));
}

#[test]
fn warn_at_outside_1_to_100_exits_2() {
    let dir = scratch("warn-at");
    let config = dir.join("sorometer.toml");
    fs::write(&config, TRANSFER).unwrap();
    for bad in ["0", "101"] {
        let out = bin()
            .args(["run", "-c"])
            .arg(&config)
            .args(["--warn-at", bad])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "--warn-at {bad}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("1..=100"),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let ok = bin()
        .args(["run", "-c"])
        .arg(&config)
        .args(["--warn-at", "100"])
        .status()
        .unwrap();
    assert!(ok.success());
}
