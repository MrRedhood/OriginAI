//! Synthetic shared-world, actually owned and deposited settlement supplies.
//! No inserted inventory or manufactured ration receipts.
use originai::world_v3::{InterestV4, Position, Resource, WorldV3};
use serde_json::json;
use std::{collections::BTreeMap, env, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    let n: usize = args.get(1).map_or(Ok(10000), |s| s.parse())?;
    let days: u32 = args.get(2).map_or(Ok(30), |s| s.parse())?;
    let mut w = WorldV3::synthetic_region_v15(12345, n).map_err(|e| format!("{e:?}"))?;
    w.configure_interest_v4(InterestV4 {
        focus: Some(Position::ORIGIN),
        detailed: 32,
        local: 64,
        settlement: 320,
        regional: 720,
    })
    .map_err(|e| format!("{e:?}"))?;
    let mut groups: BTreeMap<(i32, i32), Vec<u64>> = BTreeMap::new();
    for a in w.entities() {
        let p = a.position();
        let key = (p.x, p.y);
        if groups.len() >= 128 && !groups.contains_key(&key) {
            break;
        }
        groups.entry(key).or_default().push(a.id());
    }
    let mut camps = 0u32;
    let mut accepted = 0u32;
    let mut initial = [0u64; 2];
    for ids in groups.values() {
        let founder = ids[0];
        if let Ok(site) =
            w.establish_settlement(founder, &format!("Ration benchmark site {founder}"))
        {
            camps += 1;
            for &id in &ids[1..] {
                if w.invite_member(site, id).unwrap_or(false) {
                    accepted += 1;
                }
            }
            for (i, r) in [Resource::Food, Resource::Water].into_iter().enumerate() {
                if w.gather(founder, r, 8)
                    .and_then(|_| w.deposit(founder, site, r, 8))
                    .is_ok()
                {
                    initial[i] += 8;
                }
            }
        }
    }
    w.set_rationing_v15(true).map_err(|e| format!("{e:?}"))?;
    let start = Instant::now();
    let mut work = 0u64;
    let mut calls = 0;
    let mut queued = days;
    loop {
        let p = w
            .advance(queued, 4096)
            .map_err(|e| format!("day {} {e:?}", w.completed_day()))?;
        work += u64::from(p.work_used);
        calls += 1;
        queued = 0;
        if p.pending_days == 0 {
            break;
        }
        if p.work_used == 0 {
            return Err("stalled".into());
        }
    }
    let simulation_ms = start.elapsed().as_secs_f64() * 1000.;
    let s = w.ration_summary_v15().unwrap();
    let hash = w.hash().map_err(|e| format!("{e:?}"))?;
    let bytes = w.to_compact_v15().map_err(|e| format!("{e:?}"))?;
    let restored = WorldV3::from_compact_v15(&bytes).map_err(|e| format!("{e:?}"))?;
    assert_eq!(restored.hash().unwrap(), hash);
    assert_eq!(restored.ration_summary_v15(), Some(s));
    println!(
        "{}",
        json!({"population_initial":n,"completed_day":w.completed_day(),"living":w.get_living_humans(),
        "actual_camps":camps,"actual_accepted_members":accepted,"initial_owned_food_water_deposited":initial,
        "ration_sites":s.settlements,"actual_issued_food_raw_water_potable":s.issued,"actual_consumed_food_raw_water_potable":s.consumed,
        "retained_events":s.retained,"work":work,"calls":calls,"simulation_ms":simulation_ms,
        "compact_bytes":bytes.len(),"state_hash":hash,"save_load_hash_equal":true,"physical_device":false})
    );
    Ok(())
}
