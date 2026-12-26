//! Actual shared-world optional automatic barter, real complementary
//! owned stocks, no player trade directives or simulated exchange receipts.
use originai::world_v3::{InterestV4, Position, Resource, WorldV3};
use serde_json::json;
use std::{env, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    let n: usize = args.get(1).map_or(Ok(10000), |s| s.parse())?;
    let days: u32 = args.get(2).map_or(Ok(30), |s| s.parse())?;
    let mut w = WorldV3::synthetic_region_v14(12345, n).map_err(|e| format!("{e:?}"))?;
    w.configure_interest_v4(InterestV4 {
        focus: Some(Position::ORIGIN),
        detailed: 32,
        local: 64,
        settlement: 320,
        regional: 720,
    })
    .map_err(|e| format!("{e:?}"))?;
    let ids: Vec<_> = w.entities().map(|e| e.id()).collect();
    let mut wood_stocked = 0usize;
    let mut stone_stocked = 0usize;
    let mut supplied = 0usize;
    for id in ids {
        let r = if id % 2 == 0 {
            Resource::Stone
        } else {
            Resource::Wood
        };
        if w.gather(id, r, 6).is_ok() {
            if r == Resource::Wood {
                wood_stocked += 1;
            } else {
                stone_stocked += 1;
            }
        }
        if w.gather(id, Resource::Food, 8).is_ok() && w.gather(id, Resource::Water, 8).is_ok() {
            supplied += 1;
        }
    }
    w.set_auto_barter_v14(true).map_err(|e| format!("{e:?}"))?;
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
    let s = w.auto_barter_summary_v14().unwrap();
    assert_eq!(
        s.proposed,
        s.pending + s.accepted + s.closed_without_exchange
    );
    assert!(s.proposed <= s.history_limit);
    assert_eq!(w.barter_offers_v6().count(), s.proposed as usize);
    let hash = w.hash().map_err(|e| format!("{e:?}"))?;
    let bytes = w.to_compact_v14().map_err(|e| format!("{e:?}"))?;
    let restored = WorldV3::from_compact_v14(&bytes).map_err(|e| format!("{e:?}"))?;
    assert_eq!(restored.hash().unwrap(), hash);
    assert_eq!(restored.auto_barter_summary_v14().unwrap(), s);
    println!(
        "{}",
        json!({"population_initial":n,"completed_day":w.completed_day(),"living":w.get_living_humans(),
        "wood_stocked":wood_stocked,"stone_stocked":stone_stocked,"initial_stocked_food_water":supplied,
        "actual_autonomous_offers":s.proposed,"distinct_makers":s.distinct_makers,"actual_accepted":s.accepted,
        "pending":s.pending,"closed_without_exchange":s.closed_without_exchange,"history_limit":s.history_limit,
        "work":work,"calls":calls,"simulation_ms":simulation_ms,"compact_bytes":bytes.len(),"state_hash":hash,
        "save_load_hash_equal":true,"physical_device":false})
    );
    Ok(())
}
