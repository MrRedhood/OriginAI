#![recursion_limit = "256"]
//! Shared-world actual v7 local governance. Synthetic settlements form councils
//! only through the same voluntary, spatial participation rules as canonical worlds.
use originai::world_v3::{CouncilPolicyV7, InterestV4, Position, Resource, WorldV3};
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
        return Err("usage governance_world POPULATION DAYS SEED".into());
    }
    let n: usize = args[1].parse()?;
    let days: u32 = args[2].parse()?;
    let seed: u64 = args[3].parse()?;
    let start = Instant::now();
    let mut w = if n == 5 {
        WorldV3::canonical_v7(seed)
    } else {
        WorldV3::synthetic_region_v7(seed, n).map_err(|e| format!("create {e:?}"))?
    };
    let mut camps = Vec::new();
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
                if let Ok(id) = w.establish_settlement(actor, &format!("Synthetic council {j}")) {
                    camps.push(id);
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
                    for &peer in ids {
                        if w.form_council_v7(peer, id).is_ok() {
                            eligible += 1;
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
    let init_ms = start.elapsed().as_secs_f64() * 1000.;
    let start = Instant::now();
    let (mut calls, mut work) = (0u64, 0u64);
    for day in 0..days {
        if day % 7 == 6 {
            for &id in &camps {
                if let Some(actor) = w.council_v7(id).and_then(|c| c.leader) {
                    let _ = w.propose_policy_v7(actor, id, CouncilPolicyV7::FoodReserve);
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
    let sim_ms = start.elapsed().as_secs_f64() * 1000.;
    let sim_peak = peak();
    let councils: Vec<_> = camps.iter().filter_map(|&id| w.council_v7(id)).collect();
    let elected = councils.iter().filter(|c| c.leader.is_some()).count();
    let voters: usize = councils
        .iter()
        .map(|c| c.last_election.as_ref().map_or(0, |e| e.votes.len()))
        .sum();
    let policies: u64 = councils.iter().map(|c| c.adopted_policies).sum();
    let culture: u64 = camps
        .iter()
        .filter_map(|&id| w.community_culture_v7(id))
        .map(|c| c.participation_days.iter().sum::<u64>())
        .sum();
    let hash = w.hash().map_err(|e| format!("hash {e:?}"))?;
    let start = Instant::now();
    let saved = w.to_compact_v7().map_err(|e| format!("save {e:?}"))?;
    let save_ms = start.elapsed().as_secs_f64() * 1000.;
    let start = Instant::now();
    let restored = WorldV3::from_compact_v7(&saved).map_err(|e| format!("load {e:?}"))?;
    let load_ms = start.elapsed().as_secs_f64() * 1000.;
    assert_eq!(
        hash,
        restored
            .hash()
            .map_err(|e| format!("restored hash {e:?}"))?
    );
    println!(
        "{}",
        json!({"scenario":if n==5{"canonical-five"}else{"synthetic-shared-governance"},"population_initial":n,"days_requested":days,"seed":seed,"completed_day":w.completed_day(),"living":w.get_living_humans(),"camps":camps.len(),"initial_voluntary_councils":eligible,"council_records":councils.len(),"elected_current":elected,"most_recent_election_ballots_total":voters,"adopted_policies":policies,"council_events":w.council_event_counts_v7(),"culture_participation_days":culture,"treaty_records":w.treaties_v7().count(),"initialization_ms":init_ms,"simulation_ms":sim_ms,"sim_peak_kib":sim_peak,"whole_peak_kib":peak(),"save_bytes":saved.len(),"save_ms":save_ms,"load_ms":load_ms,"calls":calls,"work":work,"budget":4096,"workers":1,"state_hash":hash,"save_load_hash_equal":true,"physical_device":false})
    );
    Ok(())
}
