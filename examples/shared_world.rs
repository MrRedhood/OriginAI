//! One real shared world per benchmark. Reports measured release-build timings;
//! no isolated cohorts, no assumed hardware performance.
use originai::world_v3::{LodConfig, Position, WorldV3};
use serde_json::json;
use std::{env, fs, time::Instant};

fn peak_rss_kib() -> Option<u64> {
    let s = fs::read_to_string("/proc/self/status").ok()?;
    let line = s.lines().find(|line| line.starts_with("VmHWM:"))?;
    line.split_whitespace().nth(1)?.parse().ok()
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 {
        return Err("usage: shared_world POPULATION DAYS SEED".into());
    }
    let n: usize = args[1].parse()?;
    let days: u32 = args[2].parse()?;
    let seed: u64 = args[3].parse()?;
    let init = Instant::now();
    let mut w = if n == 5 {
        WorldV3::canonical(seed)
    } else {
        WorldV3::synthetic_region(seed, n).map_err(|e| format!("{e:?}"))?
    };
    if n != 5 {
        w.configure_lod(LodConfig {
            focus: Some(Position::ORIGIN),
            detailed_radius_cells: 64,
        })
        .map_err(|e| format!("{e:?}"))?;
    }
    let init_ms = init.elapsed().as_secs_f64() * 1000.0;
    let start = Instant::now();
    let mut p = w.advance(days, 1000).map_err(|e| format!("{e:?}"))?;
    let mut actor_updates = u64::from(p.actor_steps);
    let mut work_units = u64::from(p.work_used);
    let mut calls = 1u64;
    while p.pending_days > 0 {
        p = w.advance(0, 1000).map_err(|e| format!("{e:?}"))?;
        assert!(p.work_used > 0 && p.work_used <= 1000, "stalled scheduler");
        actor_updates += u64::from(p.actor_steps);
        work_units += u64::from(p.work_used);
        calls += 1;
    }
    let elapsed = start.elapsed().as_secs_f64();
    let simulation_peak = peak_rss_kib();
    let (s0, s1) = w.tier_counts();
    let (living, humans) = (w.get_living_entities(), w.get_living_humans());
    let save_start = Instant::now();
    let save = w.to_json().map_err(|e| format!("{e:?}"))?;
    let save_ms = save_start.elapsed().as_secs_f64() * 1000.0;
    let hash = w.hash().map_err(|e| format!("{e:?}"))?;
    let load_start = Instant::now();
    let restored = WorldV3::from_json(&save).map_err(|e| format!("{e:?}"))?;
    let load_ms = load_start.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(restored.hash().map_err(|e| format!("{e:?}"))?, hash);
    let report = json!({
        "scenario":if n==5 {"canonical_founders"} else {"synthetic_connected_region"},
        "seed":seed,"requested_population":n,"world_count":1,
        "initialization_ms":init_ms,"requested_days":days,"completed_days":w.completed_day(),
        "elapsed_simulation_seconds":elapsed,"actor_updates":actor_updates,"scheduler_work_units":work_units,
        "scheduler_calls":calls,"max_work_units_per_call":1000,
        "actor_updates_per_second":if elapsed>0.0 {actor_updates as f64/elapsed}else{0.0},
        "living_entities":living,"living_humans":humans,"active_detailed_s0":s0,
        "local_reduced_cognition_s1":s1,"aggregated_s2_s3_s4":0,
        "loaded_chunk_cache":w.loaded_chunks(),"modified_chunks":w.modified_chunks(),
        "pending_days":w.pending_days(),"in_progress_day":p.in_progress_day,"simulation_peak_rss_kib":simulation_peak,
        "save_size_bytes":save.len(),"save_ms":save_ms,"load_validation_ms":load_ms,
        "whole_process_peak_rss_kib":peak_rss_kib(),"save_load_hash_equal":true,"state_hash":hash,
        "hardware":env::consts::ARCH,"os":env::consts::OS,"physical_android":false
    });
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}
