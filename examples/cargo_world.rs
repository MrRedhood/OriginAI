//! Real bounded cargo offers in one shared synthetic world, not separate pairs.
use originai::world_v3::{CargoStatusV10, InterestV4, Position, Resource, WorldV3};
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    time::Instant,
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    let n: usize = args.get(1).map_or(Ok(1000), |s| s.parse())?;
    let days: u32 = args.get(2).map_or(Ok(10), |s| s.parse())?;
    let mut w = WorldV3::synthetic_region_v10(12345, n).map_err(|e| format!("{e:?}"))?;
    w.configure_interest_v4(InterestV4 {
        focus: Some(Position::ORIGIN),
        detailed: 32,
        local: 64,
        settlement: 320,
        regional: 720,
    })
    .map_err(|e| format!("{e:?}"))?;
    let mut locations = BTreeMap::new();
    for e in w.entities() {
        locations.entry(e.position()).or_insert(e.id());
    }
    let mut used = BTreeSet::new();
    let mut proposed = 0u32;
    for (&pos, &actor) in &locations {
        if proposed >= 64 {
            break;
        }
        if used.contains(&actor) {
            continue;
        }
        'neighbor: for distance in 1..=4 {
            for (dx, dy) in [(distance, 0), (0, distance), (-distance, 0), (0, -distance)] {
                let q = Position {
                    x: pos.x + dx,
                    y: pos.y + dy,
                };
                let Some(&peer) = locations.get(&q) else {
                    continue;
                };
                if used.contains(&peer) {
                    continue;
                }
                if w.establish_settlement(actor, &format!("Cargo source {actor}"))
                    .is_err()
                {
                    break 'neighbor;
                }
                if w.establish_settlement(peer, &format!("Cargo receiver {peer}"))
                    .is_err()
                {
                    break 'neighbor;
                }
                used.insert(actor);
                used.insert(peer);
                for id in [actor, peer] {
                    for r in [Resource::Food, Resource::Water] {
                        let _ = w.gather(id, r, 8);
                    }
                }
                if w.gather(actor, Resource::Wood, 8).is_err() {
                    break 'neighbor;
                }
                if w.offer_cargo_v10(actor, peer, Resource::Wood, 8).is_ok() {
                    proposed += 1;
                }
                break 'neighbor;
            }
        }
    }
    let now = Instant::now();
    let mut calls = 0u64;
    let mut work = 0u64;
    let mut queued = days;
    loop {
        let p = w
            .advance(queued, 4096)
            .map_err(|e| format!("advance {} {e:?}", w.completed_day()))?;
        calls += 1;
        work += u64::from(p.work_used);
        queued = 0;
        if p.pending_days == 0 {
            break;
        }
        if p.work_used == 0 {
            return Err("stalled".into());
        }
    }
    let sim_ms = now.elapsed().as_secs_f64() * 1000.;
    let mut by_status = BTreeMap::<String, u32>::new();
    let mut verified_delivered = 0u64;
    for j in w.cargos_v10() {
        *by_status.entry(format!("{:?}", j.status)).or_default() += 1;
        if j.status == CargoStatusV10::Delivered {
            assert!(j.receiver_present && j.ended_day.unwrap() > j.posted_day);
            verified_delivered += u64::from(j.amount);
        }
    }
    let delivered = w.cargo_delivered_v10().unwrap();
    assert_eq!(verified_delivered, delivered[Resource::Wood as usize]);
    let hash = w.hash().map_err(|e| format!("{e:?}"))?;
    let bytes = w.to_compact_v10().map_err(|e| format!("{e:?}"))?;
    let read = WorldV3::from_compact_v10(&bytes).map_err(|e| format!("{e:?}"))?;
    assert_eq!(hash, read.hash().unwrap());
    println!(
        "{}",
        json!({"population_initial":n,"living":w.get_living_humans(),"completed_day":w.completed_day(),"proposed":proposed,"recorded_actual_status":by_status,"delivered":delivered,"sim_ms":sim_ms,"calls":calls,"work":work,"compact_bytes":bytes.len(),"state_hash":hash,"save_load_hash_equal":true,"physical_device":false})
    );
    Ok(())
}
