//! Actual shared-world medical-aid scenario, with explicitly gathered
//! Medicine for a subset of synthetic adults. No forced injury or consent.
use originai::world_v3::{InterestV4, Position, Resource, WorldV3};
use serde_json::json;
use std::{env, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    let n: usize = args.get(1).map_or(Ok(10000), |s| s.parse())?;
    let days: u32 = args.get(2).map_or(Ok(30), |s| s.parse())?;
    let mut w = WorldV3::synthetic_region_v13(12345, n).map_err(|e| format!("{e:?}"))?;
    w.configure_interest_v4(InterestV4 {
        focus: Some(Position::ORIGIN),
        detailed: 32,
        local: 64,
        settlement: 320,
        regional: 720,
    })
    .map_err(|e| format!("{e:?}"))?;
    let ids: Vec<_> = w.entities().map(|e| e.id()).step_by(4).collect();
    let mut initial_stocked = 0usize;
    for id in ids {
        if w.gather(id, Resource::Medicine, 4).is_ok() {
            initial_stocked += 1;
        }
    }
    let start = Instant::now();
    let mut work = 0u64;
    let mut calls = 0;
    let mut queued = days;
    loop {
        let p = w
            .advance(queued, 4096)
            .map_err(|e| format!("day {}: {e:?}", w.completed_day()))?;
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
    let simulation_ms = start.elapsed().as_secs_f64() * 1000.;
    let aid = w.medical_aid_summary_v13().unwrap();
    let hash = w.hash().map_err(|e| format!("{e:?}"))?;
    let bytes = w.to_compact_v13().map_err(|e| format!("{e:?}"))?;
    let restored = WorldV3::from_compact_v13(&bytes).map_err(|e| format!("{e:?}"))?;
    assert_eq!(hash, restored.hash().unwrap());
    assert_eq!(aid, restored.medical_aid_summary_v13().unwrap());
    println!(
        "{}",
        json!({"population_initial":n,"completed_day":w.completed_day(),"living":w.get_living_humans(),
        "initial_stocked_via_gather":initial_stocked,"initial_medicine_owned_units":4*initial_stocked,
        "actual_medical_assistance":aid.total,"actual_distinct_donors":aid.donors,"retained_events":aid.retained,
        "work":work,"calls":calls,"simulation_ms":simulation_ms,"compact_bytes":bytes.len(),"state_hash":hash,
        "save_load_hash_equal":true,"physical_device":false})
    );
    Ok(())
}
