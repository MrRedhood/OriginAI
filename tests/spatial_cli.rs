//! Process-level tests of real executable, not an emulated parser or mock world.
use originai::{
    world_v3::{
        WorldV3, COMPACT_DICTIONARY_MAGIC_V11, COMPACT_MAGIC_V10, COMPACT_MAGIC_V11,
        COMPACT_MAGIC_V12, COMPACT_MAGIC_V13, COMPACT_MAGIC_V14, COMPACT_MAGIC_V15,
        COMPACT_MAGIC_V16, COMPACT_MAGIC_V17, COMPACT_MAGIC_V18, COMPACT_MAGIC_V19,
        COMPACT_MAGIC_V4, COMPACT_MAGIC_V5, COMPACT_MAGIC_V6, COMPACT_MAGIC_V7, COMPACT_MAGIC_V8,
        COMPACT_MAGIC_V9, MAX_COMPACT_BYTES_V4, MAX_SAVE_BYTES,
    },
    Scenario, World,
};
use serde_json::Value;
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};
static SERIAL: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        loop {
            let id = SERIAL.fetch_add(1, Ordering::Relaxed);
            let p = std::env::temp_dir()
                .join(format!("originai-cli-spatial-{}-{id}", std::process::id()));
            match fs::create_dir(&p) {
                Ok(()) => return Self(p),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("temp dir: {e}"),
            }
        }
    }
    fn path(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().to_owned()
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn call(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_originai-cli"))
        .args(args)
        .output()
        .unwrap()
}
fn ok(args: &[&str]) -> Output {
    let out = call(args);
    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    out
}
fn data(args: &[&str]) -> Value {
    serde_json::from_slice(&ok(args).stdout).unwrap()
}
fn hash(v: &str, path: &str) -> String {
    String::from_utf8(ok(&["spatial-hash", "--version", v, "--input", path]).stdout)
        .unwrap()
        .trim()
        .to_owned()
}
fn fail(args: &[&str]) -> Output {
    let out = call(args);
    assert_eq!(
        out.status.code(),
        Some(1),
        "{args:?} unexpectedly succeeded"
    );
    assert!(!out.stderr.is_empty());
    out
}
fn canonical(v: u32) -> WorldV3 {
    match v {
        3 => WorldV3::canonical(7),
        4 => WorldV3::canonical_v4(7),
        5 => WorldV3::canonical_v5(7),
        6 => WorldV3::canonical_v6(7),
        7 => WorldV3::canonical_v7(7),
        8 => WorldV3::canonical_v8(7),
        9 => WorldV3::canonical_v9(7),
        10 => WorldV3::canonical_v10(7),
        11 => WorldV3::canonical_v11(7),
        12 => WorldV3::canonical_v12(7),
        13 => WorldV3::canonical_v13(7),
        14 => WorldV3::canonical_v14(7),
        15 => WorldV3::canonical_v15(7),
        16 => WorldV3::canonical_v16(7),
        17 => WorldV3::canonical_v17(7),
        18 => WorldV3::canonical_v18(7),
        19 => WorldV3::canonical_v19(7),
        _ => unreachable!(),
    }
}
#[test]
fn cli_creates_and_validates_each_supported_spatial_domain() {
    let d = Temp::new();
    let magics = [
        COMPACT_MAGIC_V4,
        COMPACT_MAGIC_V5,
        COMPACT_MAGIC_V6,
        COMPACT_MAGIC_V7,
        COMPACT_MAGIC_V8,
        COMPACT_MAGIC_V9,
        COMPACT_MAGIC_V10,
        COMPACT_MAGIC_V11,
        COMPACT_MAGIC_V12,
        COMPACT_MAGIC_V13,
        COMPACT_MAGIC_V14,
        COMPACT_MAGIC_V15,
        COMPACT_MAGIC_V16,
        COMPACT_MAGIC_V17,
        COMPACT_MAGIC_V18,
        COMPACT_MAGIC_V19,
    ];
    for version in 3..=19 {
        let v = version.to_string();
        let p = d.path(&format!("v{version}.snapshot"));
        let format = if version == 3 { "json" } else { "compact" };
        let created = data(&[
            "spatial-create",
            "--version",
            &v,
            "--seed",
            "7",
            "--scenario",
            "canonical",
            "--output",
            &p,
            "--format",
            format,
        ]);
        let w = canonical(version);
        assert_eq!(created["spatial_version"], version);
        assert_eq!(created["entity_records"], 5);
        assert_eq!(created["living_humans"], 5);
        assert_eq!(created["completed_day"], 0);
        assert_eq!(created["pending_days"], 0);
        assert_eq!(created["state_hash"], w.hash().unwrap());
        if version >= 4 {
            assert!(fs::read(&p)
                .unwrap()
                .starts_with(&magics[(version - 4) as usize]));
        } else {
            assert_eq!(fs::read(&p).unwrap(), w.to_json().unwrap());
        }
        let validated = data(&["spatial-validate", "--version", &v, "--input", &p]);
        assert_eq!(validated["status"], "valid");
        assert_eq!(validated["state_hash"], created["state_hash"]);
        assert_eq!(hash(&v, &p), w.hash().unwrap());
        let json = d.path(&format!("v{version}.json"));
        let snapshot = data(&[
            "spatial-snapshot",
            "--version",
            &v,
            "--input",
            &p,
            "--output",
            &json,
            "--format",
            "json",
        ]);
        assert_eq!(snapshot["state_hash"], created["state_hash"]);
        assert_eq!(fs::read(json).unwrap(), w.to_json().unwrap());
    }
    let v10 = d.path("v10.snapshot");
    let dictionary = d.path("v10-dictionary");
    data(&[
        "spatial-snapshot",
        "--version",
        "10",
        "--input",
        &v10,
        "--output",
        &dictionary,
        "--format",
        "dictionary",
    ]);
    assert!(fs::read(&dictionary)
        .unwrap()
        .starts_with(&COMPACT_DICTIONARY_MAGIC_V11));
    assert_eq!(hash("10", &dictionary), hash("10", &v10));
    fail(&[
        "spatial-validate",
        "--version",
        "11",
        "--input",
        &dictionary,
    ]);
}
#[test]
fn cli_advance_budget_is_exact_and_cursor_resumes_in_place() {
    let d = Temp::new();
    let initial = d.path("initial");
    let full = d.path("full");
    let split = d.path("split");
    data(&[
        "spatial-create",
        "--version",
        "12",
        "--seed",
        "12345",
        "--scenario",
        "synthetic_region",
        "--count",
        "40",
        "--output",
        &initial,
        "--format",
        "compact",
    ]);
    let complete = data(&[
        "spatial-advance",
        "--version",
        "12",
        "--input",
        &initial,
        "--days",
        "4",
        "--budget",
        "4294967295",
        "--output",
        &full,
        "--format",
        "compact",
    ]);
    assert_eq!(complete["status"], "complete");
    assert_eq!(complete["pending_days"], 0);
    let mut progress = data(&[
        "spatial-advance",
        "--version",
        "12",
        "--input",
        &initial,
        "--days",
        "4",
        "--budget",
        "1",
        "--output",
        &split,
        "--format",
        "compact",
    ]);
    assert_eq!(progress["status"], "pending");
    assert_eq!(progress["work_used"], 1);
    assert!(progress["pending_days"].as_u64().unwrap() > 0);
    let initial_hash = hash("12", &initial);
    for _ in 0..1000 {
        if progress["pending_days"].as_u64() == Some(0) {
            break;
        }
        progress = data(&[
            "spatial-advance",
            "--version",
            "12",
            "--input",
            &split,
            "--days",
            "0",
            "--budget",
            "17",
            "--output",
            &split,
            "--format",
            "compact",
        ]);
        assert!(progress["work_used"].as_u64().unwrap() <= 17);
    }
    assert_eq!(progress["pending_days"], 0);
    assert_eq!(progress["state_hash"], complete["state_hash"]);
    let mut direct = WorldV3::synthetic_region_v12(12345, 40).unwrap();
    direct.advance(4, u32::MAX).unwrap();
    assert_eq!(hash("12", &split), direct.hash().unwrap());
    assert_eq!(hash("12", &full), direct.hash().unwrap());
    assert_eq!(hash("12", &initial), initial_hash);
    assert_eq!(fs::read(split).unwrap(), fs::read(full).unwrap());
}
#[test]
fn cli_synthetic_only_opt_ins_are_explicit_and_loaded() {
    let d = Temp::new();
    let p = d.path("reserved");
    data(&[
        "spatial-create",
        "--version",
        "12",
        "--scenario",
        "synthetic_region",
        "--seed",
        "7",
        "--count",
        "6",
        "--reserve",
        "110000",
        "--settlement-autonomy",
        "1",
        "--output",
        &p,
    ]);
    let w = WorldV3::from_json(&fs::read(p).unwrap()).unwrap();
    assert_eq!(w.population_size(), 6);
    assert_eq!(w.record_capacity_v10().lifetime_limit, 110000);
    assert!(w.record_capacity_v10().opted_in);
    assert_eq!(w.settlement_autonomy_v11(), Some(true));
}
#[test]
fn cli_rejects_corruption_wrong_version_and_invalid_options_without_overwriting() {
    let d = Temp::new();
    let valid = d.path("valid");
    let out = d.path("existing");
    data(&[
        "spatial-create",
        "--version",
        "12",
        "--seed",
        "7",
        "--scenario",
        "canonical",
        "--output",
        &valid,
        "--format",
        "compact",
    ]);
    fs::write(&out, b"prior file").unwrap();
    let corrupt = d.path("corrupt");
    let mut b = fs::read(&valid).unwrap();
    let i = b.len() / 2;
    b[i] ^= 1;
    fs::write(&corrupt, b).unwrap();
    let cases: Vec<Vec<&str>> = vec![
        vec![
            "spatial-advance",
            "--version",
            "12",
            "--input",
            &corrupt,
            "--days",
            "1",
            "--budget",
            "1",
            "--output",
            &out,
        ],
        vec![
            "spatial-snapshot",
            "--version",
            "11",
            "--input",
            &valid,
            "--output",
            &out,
        ],
        vec![
            "spatial-advance",
            "--version",
            "12",
            "--input",
            &valid,
            "--days",
            "1",
            "--budget",
            "0",
            "--output",
            &out,
        ],
        vec![
            "spatial-advance",
            "--version",
            "12",
            "--input",
            &valid,
            "--days",
            "1",
            "--budget",
            "1",
            "--output",
            &out,
            "--unexpected",
            "1",
        ],
        vec![
            "spatial-create",
            "--version",
            "12",
            "--scenario",
            "canonical",
            "--seed",
            "7",
            "--count",
            "6",
            "--output",
            &out,
        ],
        vec![
            "spatial-create",
            "--version",
            "12",
            "--scenario",
            "canonical",
            "--seed",
            "7",
            "--reserve",
            "110000",
            "--output",
            &out,
        ],
        vec![
            "spatial-create",
            "--version",
            "9",
            "--scenario",
            "synthetic_region",
            "--count",
            "6",
            "--seed",
            "7",
            "--reserve",
            "110000",
            "--output",
            &out,
        ],
        vec![
            "spatial-create",
            "--version",
            "3",
            "--scenario",
            "canonical",
            "--seed",
            "7",
            "--output",
            &out,
            "--format",
            "compact",
        ],
        vec![
            "spatial-create",
            "--version",
            "12",
            "--scenario",
            "canonical",
            "--seed",
            "7",
            "--output",
            &out,
            "--format",
            "dictionary",
        ],
        vec![
            "spatial-create",
            "--version",
            "10",
            "--scenario",
            "canonical",
            "--seed",
            "7",
            "--output",
            &out,
            "--settlement-autonomy",
            "1",
        ],
        vec![
            "spatial-create",
            "--version",
            "1",
            "--scenario",
            "canonical",
            "--seed",
            "7",
            "--output",
            &out,
        ],
        vec![
            "spatial-create",
            "--version",
            "12",
            "--version",
            "12",
            "--scenario",
            "canonical",
            "--seed",
            "7",
            "--output",
            &out,
        ],
    ];
    for args in cases {
        fail(&args);
        assert_eq!(fs::read(&out).unwrap(), b"prior file");
    }
    // Sparse oversized files test exact bounded rejection without allocating
    // 96MiB/64MiB of source data. Linux/Android host FS supports set_len.
    let big = d.path("big-json");
    fs::write(&big, b"{\"version\":12}").unwrap();
    fs::OpenOptions::new()
        .write(true)
        .open(&big)
        .unwrap()
        .set_len(MAX_SAVE_BYTES as u64 + 1)
        .unwrap();
    fail(&["spatial-validate", "--version", "12", "--input", &big]);
    let big = d.path("big-compact");
    fs::write(&big, COMPACT_MAGIC_V12).unwrap();
    fs::OpenOptions::new()
        .write(true)
        .open(&big)
        .unwrap()
        .set_len(MAX_COMPACT_BYTES_V4 as u64 + 1)
        .unwrap();
    fail(&["spatial-validate", "--version", "12", "--input", &big]);
    assert_eq!(fs::read(&out).unwrap(), b"prior file");
}
#[test]
fn legacy_cli_bytes_replay_resume_remain_unchanged() {
    let d = Temp::new();
    for model in ["1", "2"] {
        let mut expected = if model == "1" {
            World::new(7, Scenario::FiveFounders)
        } else {
            World::autonomous(7, Scenario::FiveFounders)
        };
        expected.advance(5).unwrap();
        let expected = expected.to_json().unwrap();
        assert_eq!(
            ok(&[
                "simulate",
                "--model",
                model,
                "--scenario",
                "five_founders",
                "--seed",
                "7",
                "--days",
                "5"
            ])
            .stdout,
            expected
        );
        let p = d.path(&format!("legacy{model}"));
        ok(&[
            "simulate",
            "--model",
            model,
            "--scenario",
            "five_founders",
            "--seed",
            "7",
            "--days",
            "2",
            "--output",
            &p,
        ]);
        ok(&["resume", "--input", &p, "--days", "3", "--output", &p]);
        assert_eq!(fs::read(&p).unwrap(), expected);
        assert_eq!(ok(&["validate", "--input", &p]).stdout, expected);
        assert_eq!(ok(&["replay", "--input", &p]).stdout, expected);
        fail(&["spatial-validate", "--version", "3", "--input", &p]);
    }
}

#[test]
fn cli_auto_barter_is_explicit_spatial14_policy() {
    let d = Temp::new();
    let file = d.path("auto");
    data(&[
        "spatial-create",
        "--version",
        "14",
        "--seed",
        "12345",
        "--scenario",
        "synthetic_region",
        "--count",
        "8",
        "--auto-barter",
        "1",
        "--format",
        "compact",
        "--output",
        &file,
    ]);
    let w = WorldV3::from_compact_v14(&std::fs::read(&file).unwrap()).unwrap();
    assert!(w.auto_barter_summary_v14().unwrap().enabled);
    assert_eq!(w.auto_barter_summary_v14().unwrap().proposed, 0);
    let original = std::fs::read(&file).unwrap();
    for (v, flag) in [("13", "1"), ("14", "2")] {
        fail(&[
            "spatial-create",
            "--version",
            v,
            "--seed",
            "12345",
            "--scenario",
            "synthetic_region",
            "--count",
            "8",
            "--auto-barter",
            flag,
            "--format",
            "compact",
            "--output",
            &file,
        ]);
        assert_eq!(original, std::fs::read(&file).unwrap());
    }
}

#[test]
fn cli_rationing_is_explicit_spatial15_policy() {
    let d = Temp::new();
    let file = d.path("ration");
    data(&[
        "spatial-create",
        "--version",
        "15",
        "--seed",
        "12345",
        "--scenario",
        "synthetic_region",
        "--count",
        "8",
        "--auto-barter",
        "1",
        "--rationing",
        "1",
        "--format",
        "compact",
        "--output",
        &file,
    ]);
    let original = std::fs::read(&file).unwrap();
    let w = WorldV3::from_compact_v15(&original).unwrap();
    assert!(w.ration_summary_v15().unwrap().enabled);
    assert!(w.auto_barter_summary_v14().unwrap().enabled);
    for (v, flag) in [("14", "1"), ("15", "2")] {
        fail(&[
            "spatial-create",
            "--version",
            v,
            "--seed",
            "12345",
            "--scenario",
            "synthetic_region",
            "--count",
            "8",
            "--rationing",
            flag,
            "--format",
            "compact",
            "--output",
            &file,
        ]);
        assert_eq!(original, std::fs::read(&file).unwrap());
    }
}

#[test]
fn cli_finite_shelter_is_explicit_spatial16_policy() {
    let d = Temp::new();
    let file = d.path("finite");
    data(&[
        "spatial-create",
        "--version",
        "16",
        "--seed",
        "12345",
        "--scenario",
        "synthetic_region",
        "--count",
        "8",
        "--rationing",
        "1",
        "--auto-barter",
        "1",
        "--finite-shelter",
        "1",
        "--format",
        "compact",
        "--output",
        &file,
    ]);
    let original = std::fs::read(&file).unwrap();
    let w = WorldV3::from_compact_v16(&original).unwrap();
    assert!(w.shelter_summary_v16().unwrap().enabled);
    assert!(w.ration_summary_v15().unwrap().enabled);
    assert!(w.auto_barter_summary_v14().unwrap().enabled);
    for (v, flag) in [("15", "1"), ("16", "2")] {
        fail(&[
            "spatial-create",
            "--version",
            v,
            "--seed",
            "12345",
            "--scenario",
            "synthetic_region",
            "--count",
            "8",
            "--finite-shelter",
            flag,
            "--format",
            "compact",
            "--output",
            &file,
        ]);
        assert_eq!(original, std::fs::read(&file).unwrap());
    }
}

#[test]
fn cli_survey_diffusion_is_explicit_spatial17_policy() {
    let d = Temp::new();
    let file = d.path("diffusion");
    data(&[
        "spatial-create",
        "--version",
        "17",
        "--seed",
        "12345",
        "--scenario",
        "synthetic_region",
        "--count",
        "8",
        "--rationing",
        "1",
        "--auto-barter",
        "1",
        "--finite-shelter",
        "1",
        "--survey-diffusion",
        "1",
        "--format",
        "compact",
        "--output",
        &file,
    ]);
    let original = std::fs::read(&file).unwrap();
    let w = WorldV3::from_compact_v17(&original).unwrap();
    assert!(w.diffusion_summary_v17().unwrap().enabled);
    assert!(w.shelter_summary_v16().unwrap().enabled);
    assert!(w.ration_summary_v15().unwrap().enabled);
    assert!(w.auto_barter_summary_v14().unwrap().enabled);
    for (v, flag) in [("16", "1"), ("17", "2")] {
        fail(&[
            "spatial-create",
            "--version",
            v,
            "--seed",
            "12345",
            "--scenario",
            "synthetic_region",
            "--count",
            "8",
            "--survey-diffusion",
            flag,
            "--format",
            "compact",
            "--output",
            &file,
        ]);
        assert_eq!(original, std::fs::read(&file).unwrap());
    }
}

#[test]
fn cli_observed_demand_cargo_is_explicit_spatial18_policy() {
    let d = Temp::new();
    let file = d.path("demand");
    data(&[
        "spatial-create",
        "--version",
        "18",
        "--seed",
        "12345",
        "--scenario",
        "synthetic_region",
        "--count",
        "8",
        "--rationing",
        "1",
        "--auto-barter",
        "1",
        "--finite-shelter",
        "1",
        "--survey-diffusion",
        "1",
        "--demand-cargo",
        "1",
        "--format",
        "compact",
        "--output",
        &file,
    ]);
    let original = std::fs::read(&file).unwrap();
    let w = WorldV3::from_compact_v18(&original).unwrap();
    assert!(w.demand_cargo_summary_v18().unwrap().enabled);
    assert!(w.diffusion_summary_v17().unwrap().enabled);
    for (v, flag) in [("17", "1"), ("18", "2")] {
        fail(&[
            "spatial-create",
            "--version",
            v,
            "--seed",
            "12345",
            "--scenario",
            "synthetic_region",
            "--count",
            "8",
            "--demand-cargo",
            flag,
            "--format",
            "compact",
            "--output",
            &file,
        ]);
        assert_eq!(original, std::fs::read(&file).unwrap());
    }
}

#[test]
fn cli_work_proficiency_is_explicit_spatial19_policy() {
    let d = Temp::new();
    let file = d.path("craft");
    data(&[
        "spatial-create",
        "--version",
        "19",
        "--seed",
        "12345",
        "--scenario",
        "synthetic_region",
        "--count",
        "8",
        "--rationing",
        "1",
        "--auto-barter",
        "1",
        "--finite-shelter",
        "1",
        "--survey-diffusion",
        "1",
        "--demand-cargo",
        "1",
        "--work-proficiency",
        "1",
        "--format",
        "compact",
        "--output",
        &file,
    ]);
    let original = std::fs::read(&file).unwrap();
    let w = WorldV3::from_compact_v19(&original).unwrap();
    assert!(w.proficiency_summary_v19().unwrap().enabled);
    assert!(w.demand_cargo_summary_v18().unwrap().enabled);
    for (v, flag) in [("18", "1"), ("19", "2")] {
        fail(&[
            "spatial-create",
            "--version",
            v,
            "--seed",
            "12345",
            "--scenario",
            "synthetic_region",
            "--count",
            "8",
            "--work-proficiency",
            flag,
            "--format",
            "compact",
            "--output",
            &file,
        ]);
        assert_eq!(original, std::fs::read(&file).unwrap());
    }
}

#[test]
fn cli_soil_care_is_explicit_spatial20_policy() {
    let d = Temp::new();
    let file = d.path("soil-care");
    data(&[
        "spatial-create",
        "--version",
        "20",
        "--seed",
        "12345",
        "--scenario",
        "synthetic_region",
        "--count",
        "8",
        "--rationing",
        "1",
        "--auto-barter",
        "1",
        "--finite-shelter",
        "1",
        "--survey-diffusion",
        "1",
        "--demand-cargo",
        "1",
        "--work-proficiency",
        "1",
        "--soil-care",
        "1",
        "--format",
        "compact",
        "--output",
        &file,
    ]);
    let original = std::fs::read(&file).unwrap();
    let w = WorldV3::from_compact_v20(&original).unwrap();
    assert!(w.soil_summary_v20().unwrap().enabled);
    assert!(w.proficiency_summary_v19().unwrap().enabled);
    for (v, flag) in [("19", "1"), ("20", "2")] {
        fail(&[
            "spatial-create",
            "--version",
            v,
            "--seed",
            "12345",
            "--scenario",
            "synthetic_region",
            "--count",
            "8",
            "--soil-care",
            flag,
            "--format",
            "compact",
            "--output",
            &file,
        ]);
        assert_eq!(original, std::fs::read(&file).unwrap());
    }
}

#[test]
fn cli_waste_pressure_round_trips_and_rejects_invalid_policy() {
    let dir = Temp::new();
    let dest = dir.path("waste");
    let args = |version: &str, enabled: &str| {
        [
            "spatial-create",
            "--version",
            version,
            "--seed",
            "1",
            "--scenario",
            "canonical",
            "--waste-pressure",
            enabled,
            "--format",
            "compact",
            "--output",
            &dest,
        ]
        .map(String::from)
    };
    let valid = args("20", "1");
    data(&valid.each_ref().map(String::as_str));
    let original = std::fs::read(&dest).unwrap();
    assert!(WorldV3::from_compact_v20(&original)
        .unwrap()
        .waste_pressure_enabled());
    for bad in [args("19", "1"), args("20", "2")] {
        fail(&bad.each_ref().map(String::as_str));
        assert_eq!(original, std::fs::read(&dest).unwrap());
    }
}

#[test]
fn camp_reserves_require_explicit_settlement_autonomy() {
    let dir = Temp::new();
    let file = dir.path("reserves");
    let mut args = [
        "spatial-create",
        "--seed",
        "1",
        "--scenario",
        "canonical",
        "--version",
        "20",
        "--camp-reserves",
        "1",
        "--output",
        &file,
        "--settlement-autonomy",
        "0",
    ];
    fail(&args);
    assert!(!std::path::Path::new(&file).exists());
    args[12] = "1";
    data(&args);
    let w = WorldV3::from_json(&std::fs::read(file).unwrap()).unwrap();
    assert!(w.camp_reserves());
    assert_eq!(w.settlements().count(), 0);
}
