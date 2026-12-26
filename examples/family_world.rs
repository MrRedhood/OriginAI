#![recursion_limit = "256"]
//! Actual v5 shared-world workload; no scripted couples, forced conception or
//! injected resources. Controlled birth/ascension fixtures are separate tests.
use originai::world_v3::{InterestV4, Life, Position, PregnancyStatusV5, WorldV3};
use serde_json::json;
use std::{env, fs, time::Instant};
fn peak_rss() -> Option<u64> {
    fs::read_to_string("/proc/self/status")
        .ok()?
        .lines()
        .find(|l| l.starts_with("VmHWM:"))?
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<String> = env::args().collect();
    if a.len() != 4 {
        return Err("usage: family_world POPULATION DAYS SEED".into());
    }
    let n: usize = a[1].parse()?;
    let days: u32 = a[2].parse()?;
    let seed: u64 = a[3].parse()?;
    let start = Instant::now();
    let mut w = if n == 5 {
        WorldV3::canonical_v5(seed)
    } else {
        WorldV3::synthetic_region_v5(seed, n).map_err(|e| format!("{e:?}"))?
    };
    w.configure_interest_v4(InterestV4 {
        focus: Some(Position::ORIGIN),
        detailed: 32,
        local: 10000,
        settlement: 10000,
        regional: 10000,
    })
    .map_err(|e| format!("{e:?}"))?;
    let init_ms = start.elapsed().as_secs_f64() * 1000.;
    let start = Instant::now();
    let mut calls = 0u64;
    let mut work = 0u64;
    let mut actor_steps = 0u64;
    let mut queued = days;
    loop {
        let p = w.advance(queued, 4096).map_err(|e| format!("{e:?}"))?;
        queued = 0;
        calls += 1;
        work += u64::from(p.work_used);
        actor_steps += u64::from(p.actor_steps);
        if p.pending_days == 0 {
            break;
        }
        if p.work_used == 0 {
            return Err("no simulation progress".into());
        }
    }
    let sim_ms = start.elapsed().as_secs_f64() * 1000.;
    let sim_peak = peak_rss();
    let hash = w.hash().map_err(|e| format!("{e:?}"))?;
    let total = w.population_size();
    let alive = w.get_living_humans();
    let born = w
        .pregnancies_v5()
        .filter(|p| p.status == PregnancyStatusV5::Born)
        .count();
    let lost = w
        .pregnancies_v5()
        .filter(|p| p.status == PregnancyStatusV5::Lost)
        .count();
    let active = w
        .pregnancies_v5()
        .filter(|p| {
            matches!(
                p.status,
                PregnancyStatusV5::Ongoing | PregnancyStatusV5::Ready
            )
        })
        .count();
    let deaths = w.entities().filter(|e| e.life() == Life::Dead).count();
    let counts = w.family_event_counts_v5();
    let conception = w.conception_counts_v5();
    assert_eq!(total, n + born);
    assert_eq!(total, alive as usize + deaths);
    let start = Instant::now();
    let snapshot = w.to_compact_v5().map_err(|e| format!("{e:?}"))?;
    let save_ms = start.elapsed().as_secs_f64() * 1000.;
    let start = Instant::now();
    let restored = WorldV3::from_compact_v5(&snapshot).map_err(|e| format!("{e:?}"))?;
    let load_ms = start.elapsed().as_secs_f64() * 1000.;
    assert_eq!(restored.hash().map_err(|e| format!("{e:?}"))?, hash);
    println!(
        "{}",
        json!({"scenario":if n==5{"canonical-five"}else{"synthetic-shared"},"population_initial":n,"days_requested":days,"completed_day":w.completed_day(),"seed":seed,"living":alive,"deceased":deaths,"total_records":total,"births":born,"pregnancy_losses":lost,"active_pregnancies":active,"conception_counts":conception,"family_event_counts":counts,"calls":calls,"work":work,"actor_steps":actor_steps,"workers":1,"budget":4096,"initialization_ms":init_ms,"simulation_ms":sim_ms,"sim_peak_kib":sim_peak,"whole_peak_kib":peak_rss(),"save_bytes":snapshot.len(),"save_ms":save_ms,"load_ms":load_ms,"state_hash":hash,"save_load_hash_equal":true,"physical_device":false})
    );
    Ok(())
}
