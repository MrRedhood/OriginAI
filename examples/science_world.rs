#![recursion_limit = "256"]
//! Actual shared-world survey workload. Only explicit synthetic benchmark
//! proposals are issued; actors must gather supplies and agree to travel.
use originai::world_v3::{
    ExpeditionStatusV8, InterestV4, Position, ResearchStatusV8, Resource, WorldV3,
};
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
    let args: Vec<_> = env::args().collect();
    if args.len() != 4 {
        return Err("usage science_world POPULATION DAYS SEED".into());
    }
    let n: usize = args[1].parse()?;
    let days: u32 = args[2].parse()?;
    let seed: u64 = args[3].parse()?;
    let started = Instant::now();
    let mut w = if n == 5 {
        WorldV3::canonical_v8(seed)
    } else {
        WorldV3::synthetic_region_v8(seed, n).map_err(|e| format!("create {e:?}"))?
    };
    let mut camps = Vec::new();
    let mut accepted = 0usize;
    if n != 5 {
        let mut groups: BTreeMap<Position, Vec<u64>> = BTreeMap::new();
        for e in w.entities() {
            groups.entry(e.position()).or_default().push(e.id());
        }
        let cap = 128usize.min((n / 8).max(1));
        let skip = (groups.len() / cap).max(1);
        for (j, (pos, ids)) in groups.iter().enumerate().step_by(skip).take(cap) {
            for &a in ids {
                if let Ok(c) = w.establish_settlement(a, &format!("Synthetic survey camp {j}")) {
                    camps.push(c);
                    for &peer in ids.iter().filter(|id| **id != a).take(8) {
                        let _ = w.invite_member(c, peer);
                    }
                    for r in [Resource::Stone, Resource::Fiber] {
                        if w.gather(a, r, 2).is_ok() {
                            let _ = w.deposit(a, c, r, 2);
                        }
                    }
                    // Location selected as test directive without injecting stock observations.
                    let target = Position {
                        x: pos.x + 2,
                        y: pos.y,
                    };
                    let members: Vec<_> = w.settlement(c).unwrap().members().collect();
                    let mut local = 0;
                    for actor in members {
                        for r in [Resource::Food, Resource::Water] {
                            let _ = w.gather(actor, r, 8);
                        }
                        if let Ok(id) = w.offer_expedition_v8(actor, target, Resource::Stone) {
                            if w.expedition_v8(id)
                                .is_some_and(|r| r.status == ExpeditionStatusV8::Outbound)
                            {
                                accepted += 1;
                                local += 1;
                            }
                        }
                        if local >= 2 {
                            break;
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
    let init_ms = started.elapsed().as_secs_f64() * 1000.;
    let started = Instant::now();
    let (mut calls, mut work) = (0u64, 0u64);
    for day in 0..days {
        if day % 3 == 2 {
            for &c in &camps {
                if w.survey_technology_v8(c).is_some() {
                    continue;
                }
                let archive: Vec<_> = w.survey_archive_v8(c).map(|o| o.expedition).collect();
                if archive.len() < 2 {
                    continue;
                }
                let members: Vec<_> = w
                    .settlement(c)
                    .map(|s| s.members().collect())
                    .unwrap_or_default();
                for a in members {
                    if w.propose_survey_research_v8(a, c, archive[0], archive[1])
                        .is_ok()
                    {
                        break;
                    }
                }
            }
        }
        let mut queued = 1;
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
        if w.get_living_humans() == 0 {
            break;
        }
    }
    let sim_ms = started.elapsed().as_secs_f64() * 1000.;
    let sim_peak = peak();
    let completed = w
        .expeditions_v8()
        .filter(|e| e.status == ExpeditionStatusV8::Completed)
        .count();
    let research = w.research_records_v8().count();
    let validated = w
        .research_records_v8()
        .filter(|r| r.status == ResearchStatusV8::Validated)
        .count();
    let failed = w
        .research_records_v8()
        .filter(|r| r.status == ResearchStatusV8::Failed)
        .count();
    let observations: usize = camps.iter().map(|&c| w.survey_archive_v8(c).count()).sum();
    let (food_used, water_used) = w.expeditions_v8().fold((0u64, 0u64), |(f, w), e| {
        (f + u64::from(e.food_used), w + u64::from(e.water_used))
    });
    let hash = w.hash().map_err(|e| format!("hash {e:?}"))?;
    let started = Instant::now();
    let saved = w.to_compact_v8().map_err(|e| format!("save {e:?}"))?;
    let save_ms = started.elapsed().as_secs_f64() * 1000.;
    let started = Instant::now();
    let restored = WorldV3::from_compact_v8(&saved).map_err(|e| format!("load {e:?}"))?;
    let load_ms = started.elapsed().as_secs_f64() * 1000.;
    assert_eq!(
        hash,
        restored
            .hash()
            .map_err(|e| format!("restored hash {e:?}"))?
    );
    println!(
        "{}",
        json!({"scenario":if n==5{"canonical-five"}else{"synthetic-shared-real-survey"},"population_initial":n,"days_requested":days,"seed":seed,"completed_day":w.completed_day(),"living":w.get_living_humans(),"camps":camps.len(),"accepted_expeditions":accepted,"expedition_records":w.expeditions_v8().count(),"returned_expeditions":completed,"archived_observations":observations,"research_records":research,"validated_research":validated,"failed_research":failed,"survey_technology_count":camps.iter().filter(|&&c|w.survey_technology_v8(c).is_some()).count(),"expedition_extra_food_used":food_used,"expedition_extra_water_used":water_used,"initialization_ms":init_ms,"simulation_ms":sim_ms,"sim_peak_kib":sim_peak,"whole_peak_kib":peak(),"save_bytes":saved.len(),"save_ms":save_ms,"load_ms":load_ms,"calls":calls,"work":work,"budget":4096,"workers":1,"state_hash":hash,"save_load_hash_equal":true,"physical_device":false})
    );
    Ok(())
}
