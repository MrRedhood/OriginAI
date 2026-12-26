#![recursion_limit = "256"]
//! Measured real shared-world v6 activity. Synthetic settlements propose work
//! after physically gathering/depositing property; no worker is forced.
use originai::world_v3::{InterestV4, Position, ProcessingStateV6, RecipeV6, Resource, WorldV3};
use serde_json::json;
use std::{collections::BTreeMap, env, fs, time::Instant};
fn peak() -> Option<u64> {
    fs::read_to_string("/proc/self/status")
        .ok()?
        .lines()
        .find(|x| x.starts_with("VmHWM:"))?
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 {
        return Err("usage economy_world POPULATION DAYS SEED".into());
    }
    let n: usize = args[1].parse()?;
    let days: u32 = args[2].parse()?;
    let seed: u64 = args[3].parse()?;
    let start = Instant::now();
    let mut w = if n == 5 {
        WorldV3::canonical_v6(seed)
    } else {
        WorldV3::synthetic_region_v6(seed, n).map_err(|e| format!("create {e:?}"))?
    };
    let mut camps = 0usize;
    let mut eligible = 0usize;
    if n != 5 {
        let mut groups: BTreeMap<Position, Vec<u64>> = BTreeMap::new();
        for e in w.entities() {
            groups.entry(e.position()).or_default().push(e.id());
        }
        let cap = 128usize.min((n / 8).max(1));
        let skip = (groups.len() / cap).max(1);
        for (j, (_, ids)) in groups.iter().enumerate().step_by(skip).take(cap) {
            for &actor in ids {
                if let Ok(id) = w.establish_settlement(actor, &format!("Synthetic workshop {j}")) {
                    camps += 1;
                    for &peer in ids.iter().filter(|id| **id != actor).take(8) {
                        let _ = w.invite_member(id, peer);
                    }
                    for (r, v) in [
                        (Resource::Wood, 5),
                        (Resource::Stone, 3),
                        (Resource::Fiber, 3),
                        (Resource::Food, 6),
                        (Resource::Water, 6),
                    ] {
                        if w.gather(actor, r, v).is_ok() {
                            let _ = w.deposit(actor, id, r, v);
                        }
                    }
                    for recipe in [
                        RecipeV6::PrimitiveTool,
                        RecipeV6::SelectSeed,
                        RecipeV6::TwistFiber,
                    ] {
                        if w.offer_processing_v6(actor, id, recipe, 70).is_ok() {
                            eligible += 1;
                        }
                    }
                    break;
                }
            }
        }
    }
    w.configure_interest_v4(InterestV4 {
        focus: Some(Position::ORIGIN),
        detailed: 32,
        local: 10000,
        settlement: 10000,
        regional: 10000,
    })
    .map_err(|e| format!("interest {e:?}"))?;
    let init_ms = start.elapsed().as_secs_f64() * 1000.;
    let start = Instant::now();
    let (mut queued, mut calls, mut work) = (days, 0u64, 0u64);
    loop {
        let p = w
            .advance(queued, 4096)
            .map_err(|e| format!("advance day {} {e:?}", w.completed_day()))?;
        queued = 0;
        calls += 1;
        work += u64::from(p.work_used);
        if p.pending_days == 0 {
            break;
        }
        if p.work_used == 0 {
            return Err("stalled scheduler".into());
        }
    }
    let sim_ms = start.elapsed().as_secs_f64() * 1000.;
    let sim_peak = peak();
    let job_count = w.processing_jobs_v6().count();
    let finished = w
        .processing_jobs_v6()
        .filter(|j| j.state == ProcessingStateV6::Completed)
        .count();
    let hash = w.hash().map_err(|e| format!("hash {e:?}"))?;
    let start = Instant::now();
    let saved = w.to_compact_v6().map_err(|e| format!("save {e:?}"))?;
    let save_ms = start.elapsed().as_secs_f64() * 1000.;
    let start = Instant::now();
    let restored = WorldV3::from_compact_v6(&saved).map_err(|e| format!("load {e:?}"))?;
    let load_ms = start.elapsed().as_secs_f64() * 1000.;
    assert_eq!(
        hash,
        restored
            .hash()
            .map_err(|e| format!("restored hash {e:?}"))?
    );
    println!(
        "{}",
        json!({"scenario":if n==5{"canonical-five"}else{"synthetic-shared-settlement-work"},"population_initial":n,"days_requested":days,"seed":seed,"completed_day":w.completed_day(),"living":w.get_living_humans(),"camps":camps,"eligible_proposals":eligible,"job_records":job_count,"finished_jobs":finished,"processing_totals":w.processing_totals_v6(),"agriculture_totals":w.agriculture_totals_v6(),"structural_totals":w.structural_totals_v6(),"potable_consumed":w.potable_consumed_v6(),"barter_records":w.barter_offers_v6().count(),"initialization_ms":init_ms,"simulation_ms":sim_ms,"sim_peak_kib":sim_peak,"whole_peak_kib":peak(),"save_bytes":saved.len(),"save_ms":save_ms,"load_ms":load_ms,"calls":calls,"work":work,"budget":4096,"workers":1,"state_hash":hash,"save_load_hash_equal":true,"physical_device":false})
    );
    Ok(())
}
