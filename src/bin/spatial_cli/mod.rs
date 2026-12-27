//! Additive headless commands for actual spatial state. No legacy migration,
//! no new authoritative state, and no hidden work loops.
use super::Failure;
use originai::world_v3::{
    ProgressV3, V3Error, WorldV3, COMPACT_DICTIONARY_MAGIC_V11, COMPACT_MAGIC_V10,
    COMPACT_MAGIC_V11, COMPACT_MAGIC_V12, COMPACT_MAGIC_V13, COMPACT_MAGIC_V14, COMPACT_MAGIC_V15,
    COMPACT_MAGIC_V16, COMPACT_MAGIC_V17, COMPACT_MAGIC_V18, COMPACT_MAGIC_V19, COMPACT_MAGIC_V20,
    COMPACT_MAGIC_V4, COMPACT_MAGIC_V5, COMPACT_MAGIC_V6, COMPACT_MAGIC_V7, COMPACT_MAGIC_V8,
    COMPACT_MAGIC_V9, MAX_COMPACT_BYTES_V4, MAX_SAVE_BYTES,
};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs::File, io::Read, path::Path};

type Flags = BTreeMap<String, String>;
fn domain_error(context: &str, e: V3Error) -> Failure {
    format!("{context}: {e:?}").into()
}
fn required(f: &mut Flags, name: &str) -> Result<String, Failure> {
    f.remove(name)
        .ok_or_else(|| format!("missing {name}").into())
}
fn no_extra(f: &Flags) -> Result<(), Failure> {
    if let Some(key) = f.keys().next() {
        Err(format!("unknown option: {key}").into())
    } else {
        Ok(())
    }
}
fn version(f: &mut Flags) -> Result<u32, Failure> {
    let v: u32 = required(f, "--version")?.parse()?;
    if !(3..=20).contains(&v) {
        return Err(
            "spatial --version must be 3 through 20; use legacy commands for 1 or 2".into(),
        );
    }
    Ok(v)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Format {
    Json,
    Compact,
    Dictionary10,
}
impl Format {
    fn output(f: &mut Flags, v: u32) -> Result<Self, Failure> {
        match f.remove("--format").as_deref(){
            None|Some("json")=>Ok(Self::Json),
            Some("compact") if v>=4=>Ok(Self::Compact),
            Some("dictionary") if v==10=>Ok(Self::Dictionary10),
            Some("compact")=>Err("spatial version 3 supports JSON only".into()),
            Some("dictionary")=>Err("dictionary selects the optional OAI11D spatial10 format only; versions 11–20 use compact".into()),
            _=>Err("expected --format json, compact or dictionary".into()),
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Json => "json",
            Self::Compact => "compact",
            Self::Dictionary10 => "dictionary",
        }
    }
}
fn create(v: u32, f: &mut Flags) -> Result<WorldV3, Failure> {
    let seed: u64 = required(f, "--seed")?.parse()?;
    let scenario = required(f, "--scenario")?;
    let count = f
        .remove("--count")
        .map(|x| x.parse::<usize>())
        .transpose()?;
    let reserve = f
        .remove("--reserve")
        .map(|x| x.parse::<u32>())
        .transpose()?;
    let autonomy = match f.remove("--settlement-autonomy").as_deref() {
        None => None,
        Some("0") => Some(false),
        Some("1") => Some(true),
        _ => return Err("--settlement-autonomy must be 0 or 1".into()),
    };
    let auto_barter = match f.remove("--auto-barter").as_deref() {
        None => None,
        Some("0") => Some(false),
        Some("1") => Some(true),
        _ => return Err("--auto-barter must be 0 or 1".into()),
    };
    if auto_barter.is_some() && v < 14 {
        return Err("--auto-barter requires spatial version 14 or later".into());
    }
    let rationing = match f.remove("--rationing").as_deref() {
        None => None,
        Some("0") => Some(false),
        Some("1") => Some(true),
        _ => return Err("--rationing must be 0 or 1".into()),
    };
    if rationing.is_some() && v < 15 {
        return Err("--rationing requires spatial version 15 or later".into());
    }
    let shelter = match f.remove("--finite-shelter").as_deref() {
        None => None,
        Some("0") => Some(false),
        Some("1") => Some(true),
        _ => return Err("--finite-shelter must be 0 or 1".into()),
    };
    if shelter.is_some() && v < 16 {
        return Err("--finite-shelter requires spatial version 16 or later".into());
    }
    let diffusion = match f.remove("--survey-diffusion").as_deref() {
        None => None,
        Some("0") => Some(false),
        Some("1") => Some(true),
        _ => return Err("--survey-diffusion must be 0 or 1".into()),
    };
    if diffusion.is_some() && v < 17 {
        return Err("--survey-diffusion requires spatial version 17 or later".into());
    }
    let demand = match f.remove("--demand-cargo").as_deref() {
        None => None,
        Some("0") => Some(false),
        Some("1") => Some(true),
        _ => return Err("--demand-cargo must be 0 or 1".into()),
    };
    if demand.is_some() && v < 18 {
        return Err("--demand-cargo requires spatial version 18 or later".into());
    }
    let proficiency = match f.remove("--work-proficiency").as_deref() {
        None => None,
        Some("0") => Some(false),
        Some("1") => Some(true),
        _ => return Err("--work-proficiency must be 0 or 1".into()),
    };
    if proficiency.is_some() && v < 19 {
        return Err("--work-proficiency requires spatial version 19 or later".into());
    }
    let provisions = match f.remove("--camp-reserves").as_deref() {
        None => None,
        Some("0") => Some(false),
        Some("1") => Some(true),
        _ => return Err("--camp-reserves must be 0 or 1".into()),
    };
    if provisions.is_some() && v != 20 {
        return Err("--camp-reserves requires spatial version 20".into());
    }
    let waste = match f.remove("--waste-pressure").as_deref() {
        None => None,
        Some("0") => Some(false),
        Some("1") => Some(true),
        _ => return Err("--waste-pressure must be 0 or 1".into()),
    };
    if waste.is_some() && v != 20 {
        return Err("--waste-pressure requires spatial version 20".into());
    }
    let soil = match f.remove("--soil-care").as_deref() {
        None => None,
        Some("0") => Some(false),
        Some("1") => Some(true),
        _ => return Err("--soil-care must be 0 or 1".into()),
    };
    if soil.is_some() && v != 20 {
        return Err("--soil-care requires spatial version 20".into());
    }
    no_extra(f)?;
    if autonomy.is_some() && v < 11 {
        return Err("--settlement-autonomy requires spatial version 11–20".into());
    }
    let mut w = match scenario.as_str() {
        "canonical" => {
            if count.is_some() || reserve.is_some() {
                return Err("canonical always has exactly five founders; --count/--reserve are synthetic-only".into());
            }
            match v {
                3 => WorldV3::canonical(seed),
                4 => WorldV3::canonical_v4(seed),
                5 => WorldV3::canonical_v5(seed),
                6 => WorldV3::canonical_v6(seed),
                7 => WorldV3::canonical_v7(seed),
                8 => WorldV3::canonical_v8(seed),
                9 => WorldV3::canonical_v9(seed),
                10 => WorldV3::canonical_v10(seed),
                11 => WorldV3::canonical_v11(seed),
                12 => WorldV3::canonical_v12(seed),
                13 => WorldV3::canonical_v13(seed),
                14 => WorldV3::canonical_v14(seed),
                15 => WorldV3::canonical_v15(seed),
                16 => WorldV3::canonical_v16(seed),
                17 => WorldV3::canonical_v17(seed),
                18 => WorldV3::canonical_v18(seed),
                19 => WorldV3::canonical_v19(seed),
                20 => WorldV3::canonical_v20(seed),
                _ => unreachable!("validated version"),
            }
        }
        "synthetic_region" => {
            let n = count.ok_or("synthetic_region requires --count")?;
            let result = match (v, reserve) {
                (10, Some(limit)) => {
                    WorldV3::synthetic_region_with_record_limit_v10(seed, n, limit)
                }
                (11, Some(limit)) => {
                    WorldV3::synthetic_region_with_record_limit_v11(seed, n, limit)
                }
                (12, Some(limit)) => {
                    WorldV3::synthetic_region_with_record_limit_v12(seed, n, limit)
                }
                (13, Some(limit)) => {
                    WorldV3::synthetic_region_with_record_limit_v13(seed, n, limit)
                }
                (14, Some(limit)) => {
                    WorldV3::synthetic_region_with_record_limit_v14(seed, n, limit)
                }
                (15, Some(limit)) => {
                    WorldV3::synthetic_region_with_record_limit_v15(seed, n, limit)
                }
                (16, Some(limit)) => {
                    WorldV3::synthetic_region_with_record_limit_v16(seed, n, limit)
                }
                (17, Some(limit)) => {
                    WorldV3::synthetic_region_with_record_limit_v17(seed, n, limit)
                }
                (18, Some(limit)) => {
                    WorldV3::synthetic_region_with_record_limit_v18(seed, n, limit)
                }
                (19, Some(limit)) => {
                    WorldV3::synthetic_region_with_record_limit_v19(seed, n, limit)
                }
                (20, Some(limit)) => {
                    WorldV3::synthetic_region_with_record_limit_v20(seed, n, limit)
                }
                (_, Some(_)) => return Err("--reserve requires spatial version 10–20".into()),
                (3, None) => WorldV3::synthetic_region(seed, n),
                (4, None) => WorldV3::synthetic_region_v4(seed, n),
                (5, None) => WorldV3::synthetic_region_v5(seed, n),
                (6, None) => WorldV3::synthetic_region_v6(seed, n),
                (7, None) => WorldV3::synthetic_region_v7(seed, n),
                (8, None) => WorldV3::synthetic_region_v8(seed, n),
                (9, None) => WorldV3::synthetic_region_v9(seed, n),
                (10, None) => WorldV3::synthetic_region_v10(seed, n),
                (11, None) => WorldV3::synthetic_region_v11(seed, n),
                (12, None) => WorldV3::synthetic_region_v12(seed, n),
                (13, None) => WorldV3::synthetic_region_v13(seed, n),
                (14, None) => WorldV3::synthetic_region_v14(seed, n),
                (15, None) => WorldV3::synthetic_region_v15(seed, n),
                (16, None) => WorldV3::synthetic_region_v16(seed, n),
                (17, None) => WorldV3::synthetic_region_v17(seed, n),
                (18, None) => WorldV3::synthetic_region_v18(seed, n),
                (19, None) => WorldV3::synthetic_region_v19(seed, n),
                (20, None) => WorldV3::synthetic_region_v20(seed, n),
                _ => unreachable!("validated version"),
            };
            result.map_err(|e| domain_error("create", e))?
        }
        _ => return Err("expected --scenario canonical or synthetic_region".into()),
    };
    if let Some(enabled) = autonomy {
        w.set_settlement_autonomy_v11(enabled)
            .map_err(|e| domain_error("settlement autonomy", e))?;
    }
    if let Some(enabled) = auto_barter {
        w.set_auto_barter_v14(enabled)
            .map_err(|e| domain_error("automatic barter", e))?;
    }
    if let Some(enabled) = rationing {
        w.set_rationing_v15(enabled)
            .map_err(|e| domain_error("communal rationing", e))?;
    }
    if let Some(enabled) = shelter {
        w.set_finite_shelter_v16(enabled)
            .map_err(|e| domain_error("finite shelter", e))?;
    }
    if let Some(enabled) = diffusion {
        w.set_survey_diffusion_v17(enabled)
            .map_err(|e| domain_error("survey diffusion", e))?;
    }
    if let Some(enabled) = demand {
        w.set_demand_cargo_v18(enabled)
            .map_err(|e| domain_error("demand cargo", e))?;
    }
    if let Some(enabled) = proficiency {
        w.set_work_proficiency_v19(enabled)
            .map_err(|e| domain_error("work proficiency", e))?;
    }
    if let Some(enabled) = provisions {
        w.set_camp_reserves(enabled)
            .map_err(|e| domain_error("camp reserves require settlement autonomy", e))?;
    }
    if let Some(enabled) = waste {
        w.set_waste_pressure(enabled)
            .map_err(|e| domain_error("waste pressure", e))?;
    }
    if let Some(enabled) = soil {
        w.set_soil_care_v20(enabled)
            .map_err(|e| domain_error("soil care", e))?;
    }
    Ok(w)
}
// Match exact eight-byte magic, not names or extension. For an invalid
// compact marker the normal full JSON validator rejects its non-JSON bytes.
fn encoded_domain(m: [u8; 8]) -> Option<(u32, Format)> {
    Some(match m {
        COMPACT_MAGIC_V4 => (4, Format::Compact),
        COMPACT_MAGIC_V5 => (5, Format::Compact),
        COMPACT_MAGIC_V6 => (6, Format::Compact),
        COMPACT_MAGIC_V7 => (7, Format::Compact),
        COMPACT_MAGIC_V8 => (8, Format::Compact),
        COMPACT_MAGIC_V9 => (9, Format::Compact),
        COMPACT_MAGIC_V10 => (10, Format::Compact),
        COMPACT_DICTIONARY_MAGIC_V11 => (10, Format::Dictionary10),
        COMPACT_MAGIC_V11 => (11, Format::Compact),
        COMPACT_MAGIC_V12 => (12, Format::Compact),
        COMPACT_MAGIC_V13 => (13, Format::Compact),
        COMPACT_MAGIC_V14 => (14, Format::Compact),
        COMPACT_MAGIC_V15 => (15, Format::Compact),
        COMPACT_MAGIC_V16 => (16, Format::Compact),
        COMPACT_MAGIC_V17 => (17, Format::Compact),
        COMPACT_MAGIC_V18 => (18, Format::Compact),
        COMPACT_MAGIC_V19 => (19, Format::Compact),
        COMPACT_MAGIC_V20 => (20, Format::Compact),
        _ => return None,
    })
}
fn load(v: u32, path: &Path) -> Result<WorldV3, Failure> {
    if !std::fs::metadata(path)?.is_file() {
        return Err("input must be a regular snapshot file".into());
    }
    let mut file = File::open(path)?;
    let meta = file.metadata()?;
    if !meta.is_file() {
        return Err("input must be a regular snapshot file".into());
    }
    let mut first = [0u8; 8];
    file.read_exact(&mut first)?;
    let header = encoded_domain(first);
    if let Some((actual, _)) = header.filter(|(actual, _)| *actual != v) {
        return Err(format!(
            "snapshot spatial version {actual}, requested {v}; no implicit migration"
        )
        .into());
    }
    let limit = if header.is_some() {
        MAX_COMPACT_BYTES_V4
    } else {
        MAX_SAVE_BYTES
    };
    if meta.len() > limit as u64 {
        return Err("snapshot exceeds supported input size limit".into());
    }
    let mut bytes = first.to_vec();
    file.take((limit - first.len() + 1) as u64)
        .read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err("snapshot exceeds supported input size limit".into());
    }
    let w = match header {
        None => WorldV3::from_json(&bytes),
        Some((4, Format::Compact)) => WorldV3::from_compact_v4(&bytes),
        Some((5, Format::Compact)) => WorldV3::from_compact_v5(&bytes),
        Some((6, Format::Compact)) => WorldV3::from_compact_v6(&bytes),
        Some((7, Format::Compact)) => WorldV3::from_compact_v7(&bytes),
        Some((8, Format::Compact)) => WorldV3::from_compact_v8(&bytes),
        Some((9, Format::Compact)) => WorldV3::from_compact_v9(&bytes),
        Some((10, Format::Compact)) => WorldV3::from_compact_v10(&bytes),
        Some((10, Format::Dictionary10)) => WorldV3::from_compact_dictionary_v11(&bytes),
        Some((11, Format::Compact)) => WorldV3::from_compact_v11(&bytes),
        Some((12, Format::Compact)) => WorldV3::from_compact_v12(&bytes),
        Some((13, Format::Compact)) => WorldV3::from_compact_v13(&bytes),
        Some((14, Format::Compact)) => WorldV3::from_compact_v14(&bytes),
        Some((15, Format::Compact)) => WorldV3::from_compact_v15(&bytes),
        Some((16, Format::Compact)) => WorldV3::from_compact_v16(&bytes),
        Some((17, Format::Compact)) => WorldV3::from_compact_v17(&bytes),
        Some((18, Format::Compact)) => WorldV3::from_compact_v18(&bytes),
        Some((19, Format::Compact)) => WorldV3::from_compact_v19(&bytes),
        Some((20, Format::Compact)) => WorldV3::from_compact_v20(&bytes),
        _ => unreachable!("known format mapping"),
    }
    .map_err(|e| domain_error("snapshot validation", e))?;
    if w.spatial_version() != v {
        return Err(format!(
            "snapshot spatial version {}, requested {v}; no implicit migration",
            w.spatial_version()
        )
        .into());
    }
    Ok(w)
}
fn save(w: &WorldV3, format: Format, path: &Path) -> Result<(), Failure> {
    if format == Format::Json {
        return Ok(w.save_atomic(path)?);
    }
    match (w.spatial_version(), format) {
        (4, Format::Compact) => w.save_compact_atomic_v4(path),
        (5, Format::Compact) => w.save_compact_atomic_v5(path),
        (6, Format::Compact) => w.save_compact_atomic_v6(path),
        (7, Format::Compact) => w.save_compact_atomic_v7(path),
        (8, Format::Compact) => w.save_compact_atomic_v8(path),
        (9, Format::Compact) => w.save_compact_atomic_v9(path),
        (10, Format::Compact) => w.save_compact_atomic_v10(path),
        (10, Format::Dictionary10) => w.save_compact_dictionary_atomic_v11(path),
        (11, Format::Compact) => w.save_compact_atomic_v11(path),
        (12, Format::Compact) => w.save_compact_atomic_v12(path),
        (13, Format::Compact) => w.save_compact_atomic_v13(path),
        (14, Format::Compact) => w.save_compact_atomic_v14(path),
        (15, Format::Compact) => w.save_compact_atomic_v15(path),
        (16, Format::Compact) => w.save_compact_atomic_v16(path),
        (17, Format::Compact) => w.save_compact_atomic_v17(path),
        (18, Format::Compact) => w.save_compact_atomic_v18(path),
        (19, Format::Compact) => w.save_compact_atomic_v19(path),
        (20, Format::Compact) => w.save_compact_atomic_v20(path),
        _ => return Err("unsupported snapshot format for this spatial version".into()),
    }?;
    Ok(())
}
fn summary(
    w: &WorldV3,
    status: &str,
    output: Option<Format>,
    progress: Option<ProgressV3>,
) -> Result<Value, Failure> {
    let hash = w.hash().map_err(|e| domain_error("state hash", e))?;
    let mut result = json!({
        "status":status,"spatial_version":w.spatial_version(),"completed_day":w.completed_day(),
        "pending_days":w.pending_days(),"entity_records":w.population_size(),
        "living_entities":w.get_living_entities(),"living_humans":w.get_living_humans(),
        "game_over":w.game_over(),"state_hash":hash
    });
    if let Some(format) = output {
        result["output_format"] = json!(format.label());
    }
    if let Some(p) = progress {
        result["work_used"] = json!(p.work_used);
        result["actor_steps"] = json!(p.actor_steps);
        result["in_progress_day"] = json!(p.in_progress_day);
    }
    Ok(result)
}
fn report(value: Value) -> Result<(), Failure> {
    use std::io::Write;
    let mut stdout = std::io::stdout().lock();
    serde_json::to_writer(&mut stdout, &value)?;
    stdout.write_all(b"\n")?;
    Ok(())
}
pub(super) fn run(command: &str, mut flags: Flags) -> Result<(), Failure> {
    if command == "spatial-help" {
        no_extra(&flags)?;
        println!("spatial-create --version 3..20 --seed SEED --scenario canonical|synthetic_region [--count N] [--reserve N] [--settlement-autonomy 0|1] [--auto-barter 0|1] [--rationing 0|1] [--finite-shelter 0|1] [--survey-diffusion 0|1] [--demand-cargo 0|1] [--work-proficiency 0|1] [--soil-care 0|1] [--waste-pressure 0|1] [--camp-reserves 0|1] --output PATH [--format json|compact|dictionary]\nspatial-advance --version N --input PATH --days N --budget N --output PATH [--format ...]\nspatial-snapshot --version N --input PATH --output PATH [--format ...]\nspatial-validate --version N --input PATH\nspatial-hash --version N --input PATH");
        return Ok(());
    }
    let v = version(&mut flags)?;
    match command {
        "spatial-create" => {
            let output = required(&mut flags, "--output")?;
            let format = Format::output(&mut flags, v)?;
            let w = create(v, &mut flags)?;
            let info = summary(&w, "created", Some(format), None)?;
            save(&w, format, Path::new(&output))?;
            report(info)
        }
        "spatial-advance" => {
            let input = required(&mut flags, "--input")?;
            let output = required(&mut flags, "--output")?;
            let days: u32 = required(&mut flags, "--days")?.parse()?;
            let budget: u32 = required(&mut flags, "--budget")?.parse()?;
            if budget == 0 {
                return Err("--budget must be positive".into());
            }
            let format = Format::output(&mut flags, v)?;
            no_extra(&flags)?;
            let mut w = load(v, Path::new(&input))?;
            let p = w
                .advance(days, budget)
                .map_err(|e| domain_error("advance", e))?;
            let info = summary(
                &w,
                if p.pending_days == 0 {
                    "complete"
                } else {
                    "pending"
                },
                Some(format),
                Some(p),
            )?;
            save(&w, format, Path::new(&output))?;
            report(info)
        }
        "spatial-snapshot" => {
            let input = required(&mut flags, "--input")?;
            let output = required(&mut flags, "--output")?;
            let format = Format::output(&mut flags, v)?;
            no_extra(&flags)?;
            let w = load(v, Path::new(&input))?;
            let info = summary(&w, "saved", Some(format), None)?;
            save(&w, format, Path::new(&output))?;
            report(info)
        }
        "spatial-validate" | "spatial-hash" => {
            let input = required(&mut flags, "--input")?;
            no_extra(&flags)?;
            let w = load(v, Path::new(&input))?;
            if command == "spatial-validate" {
                report(summary(&w, "valid", None, None)?)
            } else {
                use std::io::Write;
                writeln!(
                    std::io::stdout().lock(),
                    "{}",
                    w.hash().map_err(|e| domain_error("state hash", e))?
                )?;
                Ok(())
            }
        }
        _ => Err("unknown spatial command; use spatial-help".into()),
    }
}
