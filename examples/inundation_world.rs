//! Shared-world deterministic automatic founding and local membership benchmark.
use originai::world_v3::{InterestV4, Position, Resource, SettlementLifecycleV11, WorldV3};
use serde_json::json;
use std::{collections::BTreeSet, env, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    let n: usize = args.get(1).map_or(Ok(1000), |s| s.parse())?;
    let days: u32 = args.get(2).map_or(Ok(30), |s| s.parse())?;
    let mut w = WorldV3::synthetic_region_v12(12345, n).map_err(|e| format!("{e:?}"))?;
    w.configure_interest_v4(InterestV4 {
        focus: Some(Position::ORIGIN),
        detailed: 32,
        local: 64,
        settlement: 320,
        regional: 720,
    })
    .map_err(|e| format!("{e:?}"))?;
    // Initial actual lawful gathers by distinct actors; no stock injection.
    // No manual establishment or membership directive during scenario.
    let ids: Vec<_> = w
        .entities()
        .map(|e| e.id())
        .step_by((n / 512).max(1))
        .take(512)
        .collect();
    let mut prepared = 0;
    for id in ids {
        if w.gather(id, Resource::Food, 8).is_ok() && w.gather(id, Resource::Water, 8).is_ok() {
            prepared += 1;
        }
    }
    assert_eq!(w.settlements().count(), 0);
    w.set_settlement_autonomy_v11(true)
        .map_err(|e| format!("{e:?}"))?;
    let started = Instant::now();
    let mut calls = 0;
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
    let sim_ms = started.elapsed().as_secs_f64() * 1000.;
    let mut occupied = 0;
    let mut vacant = 0;
    let mut abandoned = 0;
    let mut members = 0usize;
    let mut autonomously_founded = 0;
    let mut reoccupations = 0u64;
    let mut locations = BTreeSet::new();
    for s in w.settlements() {
        let l = w.settlement_lifecycle_v11(s.id()).unwrap();
        assert!(locations.insert(s.position()));
        match l.status {
            SettlementLifecycleV11::Occupied => occupied += 1,
            SettlementLifecycleV11::Vacant => vacant += 1,
            SettlementLifecycleV11::Abandoned => abandoned += 1,
        };
        members += s.members().count();
        autonomously_founded += u32::from(l.record.autonomous_founder);
        reoccupations += u64::from(l.record.reoccupations);
    }
    assert_eq!(occupied + vacant + abandoned, w.settlements().count());
    assert_eq!(autonomously_founded, w.settlements().count() as u32);
    assert!(members <= w.get_living_entities());
    let mut affected_days = 0u64;
    let mut flood_food = 0u64;
    let mut flood_crop = 0u64;
    let mut flood_wear = 0u64;
    for site in w.settlements() {
        if let Some(r) = w.inundation_record_v12(site.id()) {
            affected_days += u64::from(r.affected_days);
            flood_food += r.food_spoiled_total;
            flood_crop += r.crop_health_lost_total;
            flood_wear += r.structure_wear_total;
        }
    }
    let h = w.hash().map_err(|e| format!("{e:?}"))?;
    let bytes = w.to_compact_v12().map_err(|e| format!("{e:?}"))?;
    let copy = WorldV3::from_compact_v12(&bytes).map_err(|e| format!("{e:?}"))?;
    assert_eq!(h, copy.hash().unwrap());
    println!(
        "{}",
        json!({"population_initial":n,"completed_day":w.completed_day(),"living":w.get_living_humans(),"prepared_initial_by_actual_gather":prepared,"actual_autonomous_foundings":autonomously_founded,"occupied":occupied,"vacant":vacant,"abandoned":abandoned,"reoccupations":reoccupations,"actual_members":members,"work":work,"calls":calls,"simulation_ms":sim_ms,"compact_bytes":bytes.len(),"state_hash":h,"save_load_hash_equal":true,"physical_device":false,"inundation_sites":w.inundation_records_v12(),"inundation_days":affected_days,"actual_food_spoiled":flood_food,"actual_crop_damage":flood_crop,"actual_structure_wear":flood_wear})
    );
    Ok(())
}
