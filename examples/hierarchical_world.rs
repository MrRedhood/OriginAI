#![recursion_limit = "256"]
//! Independent v4 shared-world measurements. Actual simulated residents,
//! consent-based benchmark settlements, hierarchical work, compact roundtrip.
use originai::world_v3::{InterestV4, Position, Resource, StructureKind, WorldV3};
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    time::Instant,
};

fn peak_rss_kib() -> Option<u64> {
    fs::read_to_string("/proc/self/status")
        .ok()?
        .lines()
        .find(|line| line.starts_with("VmHWM:"))?
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 {
        return Err("usage: hierarchical_world POPULATION DAYS SEED".into());
    }
    let n: usize = args[1].parse()?;
    let days: u32 = args[2].parse()?;
    let seed: u64 = args[3].parse()?;
    let init = Instant::now();
    let mut w = if n == 5 {
        WorldV3::canonical_v4(seed)
    } else {
        WorldV3::synthetic_region_v4(seed, n).map_err(|e| format!("{e:?}"))?
    };
    let mut accepted = 0usize;
    let mut created = 0usize;
    if n >= 10000 {
        // Synthetic fixture only; group actual co-located actors, no implicit
        // membership. A single proposal/transfer may be rejected by normal rules.
        let mut groups: BTreeMap<Position, Vec<u64>> = BTreeMap::new();
        for e in w.entities() {
            groups.entry(e.position()).or_default().push(e.id());
        }
        let cap = 128usize.min(n / 32);
        let step = (groups.len() / cap).max(1);
        for (j, (pos, ids)) in groups.iter().enumerate().step_by(step).take(cap) {
            let actor = ids[0];
            if let Ok(settlement) = w.establish_settlement(actor, &format!("Synthetic camp {j}")) {
                created += 1;
                for &id in ids.iter().skip(1) {
                    if w.invite_member(settlement, id).unwrap_or(false) {
                        accepted += 1;
                    }
                }
                if j % 4 == 0 {
                    // Gather and deposit real local stock; the engine checks
                    // availability, ownership and reservations.
                    let mut complete = true;
                    for (r, amount) in [
                        (Resource::Wood, 10),
                        (Resource::Stone, 4),
                        (Resource::Fiber, 2),
                    ] {
                        if w.gather(actor, r, amount)
                            .and_then(|_| w.deposit(actor, settlement, r, amount))
                            .is_err()
                        {
                            complete = false;
                            break;
                        }
                    }
                    if complete {
                        let _ = w.propose_structure(actor, settlement, StructureKind::BasicShelter);
                    }
                }
                assert_eq!(w.settlement(settlement).unwrap().position(), *pos);
            }
        }
    }
    if n == 100 || n == 1000 {
        w.configure_interest_v4(InterestV4 {
            focus: Some(Position::ORIGIN),
            detailed: 32,
            local: 10000,
            settlement: 10000,
            regional: 10000,
        })
        .map_err(|e| format!("{e:?}"))?;
    } else if n >= 10000 {
        w.configure_interest_v4(InterestV4 {
            focus: Some(Position::ORIGIN),
            detailed: 32,
            local: 64,
            settlement: 320,
            regional: 720,
        })
        .map_err(|e| format!("{e:?}"))?;
    }
    let init_ms = init.elapsed().as_secs_f64() * 1000.0;
    let start = Instant::now();
    let budget = 4096;
    let mut p = w
        .advance(days, budget)
        .map_err(|e| format!("advance: {e:?}"))?;
    let mut actor_steps = u64::from(p.actor_steps);
    let mut used = u64::from(p.work_used);
    let mut calls = 1u64;
    while p.pending_days > 0 {
        p = w
            .advance(0, budget)
            .map_err(|e| format!("advance: {e:?}"))?;
        assert!(p.work_used > 0 && p.work_used <= budget);
        actor_steps += u64::from(p.actor_steps);
        used += u64::from(p.work_used);
        calls += 1;
    }
    let elapsed = start.elapsed().as_secs_f64();
    let before_save = peak_rss_kib();
    let mut tiers = [0usize; 5];
    let mut cognition_updates = 0u64;
    for e in w.entities() {
        if e.life() == originai::world_v3::Life::Alive {
            if let Some(tier) = w.simulation_tier_v4(e.id()) {
                tiers[tier as usize] += 1;
            }
        }
        cognition_updates += u64::from(e.mind().cognition_steps());
    }
    let planet = w.planet_v4().ok_or("missing aggregate")?;
    assert_eq!(tiers.iter().sum::<usize>(), w.get_living_entities());
    assert_eq!(planet.people.living as usize, w.get_living_entities());
    assert_eq!(planet.people.humans, w.get_living_humans());
    let hash = w.hash().map_err(|e| format!("{e:?}"))?;
    let save_start = Instant::now();
    let path = env::temp_dir().join(format!(
        "originai-v4-bench-{}-{}.oav4",
        std::process::id(),
        seed
    ));
    let metrics = w.save_compact_atomic_v4(&path)?;
    let save_ms = save_start.elapsed().as_secs_f64() * 1000.0;
    let load_start = Instant::now();
    let restored = WorldV3::load_compact_file_v4(&path)?;
    let load_ms = load_start.elapsed().as_secs_f64() * 1000.0;
    let loaded_hash = restored.hash().map_err(|e| format!("{e:?}"))?;
    assert_eq!(hash, loaded_hash);
    let actual_bytes = fs::metadata(&path)?.len();
    fs::remove_file(&path)?;
    assert_eq!(actual_bytes, metrics.container_bytes);
    let mut distinct_regions = BTreeSet::new();
    for e in w.entities() {
        if e.life() == originai::world_v3::Life::Alive {
            distinct_regions.insert(originai::world_v3::RegionCoord::from_position(e.position()));
        }
    }
    let report = json!({
        "spatial_version":4,"world_count":1,"population_initial":n,"living_final":w.get_living_humans(),
        "seed":seed,"requested_days":days,"completed_days":w.completed_day(),"simulation_seconds":elapsed,"initialization_ms":init_ms,
        "actor_updates":actor_steps,"aggregate_work_items":w.aggregate_work_v4(),"work_units":used,
        "actor_updates_per_second":actor_steps as f64/elapsed.max(1e-9),"cognition_updates":cognition_updates,
        "s0":tiers[0],"s1":tiers[1],"s2":tiers[2],"s3":tiers[3],"s4":tiers[4],
        "aggregate_population":tiers[2]+tiers[3]+tiers[4],"settlements_created":created,"accepted_memberships":accepted,
        "settlement_count":w.settlements().count(),"region_count":planet.regions,"regions_with_living":distinct_regions.len(),
        "loaded_chunks":w.loaded_chunks(),"modified_chunks":w.modified_chunks(),"path_cache_size":w.route_cache_size(),
        "task_count":w.tasks_v4().count(),"pending_days":w.pending_days(),"in_progress_day":p.in_progress_day,
        "scheduler_calls":calls,"max_work_units_per_call":budget,"workers":1,
        "simulation_peak_rss_kib":before_save,"whole_process_peak_rss_kib":peak_rss_kib(),
        "save_size_bytes":actual_bytes,"raw_save_bytes":metrics.raw_bytes,"compressed_bytes":metrics.compressed_bytes,
        "save_ms":save_ms,"load_ms":load_ms,"hash":hash,"save_load_hash_equal":true,
        "hardware":env::consts::ARCH,"os":env::consts::OS,"physical_android":false
    });
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}
