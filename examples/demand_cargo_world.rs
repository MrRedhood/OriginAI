//! Real small two-settlement observed demand and cargo receipt scenario.
//! Setup uses actual accepted-route fixture travel, never injected contact/stock.
use originai::world_v3::{
    CargoStatusV10, Life, Position, Resource, SpeciesId, TaskStateV4, WorldV3,
};
use serde_json::json;
use std::time::Instant;
fn step(w: &mut WorldV3, days: u32, budget: u32) -> Option<u64> {
    let mut queued = days;
    let mut work = 0;
    loop {
        let p = w.advance(queued, budget).ok()?;
        work += u64::from(p.work_used);
        queued = 0;
        if p.pending_days == 0 {
            return Some(work);
        }
        if p.work_used == 0 {
            return None;
        }
    }
}
fn fill(w: &mut WorldV3, id: u64) {
    for r in [Resource::Food, Resource::Water] {
        if w.entity(id)
            .is_some_and(|a| a.life() == Life::Alive && a.inventory(r) < 10)
        {
            let _ = w.gather(id, r, 8);
        }
    }
}
type Pending = (WorldV3, u64, u64, u64, u64, u64, u64);
fn pending(seed: u64) -> Option<Pending> {
    let mut w = WorldV3::synthetic_region_v18(seed, 1).ok()?;
    let source = w.establish_settlement(1, "Home").ok()?;
    let target = Position { x: 1, y: 0 };
    let peer = w.spawn_synthetic(SpeciesId::Human, 30, target).ok()?;
    let dest = w.establish_settlement(peer, "Neighbor").ok()?;
    let task = w.post_supply_v4(peer, dest, Resource::Wood, 20, 100).ok()?;
    w.set_demand_cargo_v18(true).ok()?;
    if w.task_demand_v18(1).is_some() {
        return None;
    }
    fill(&mut w, 1);
    fill(&mut w, peer);
    w.gather(1, Resource::Wood, 12).ok()?;
    w.gather(1, Resource::Stone, 20).ok()?;
    let mut contact_work = 0;
    for _ in 0..5 {
        if w.entity(1)?.life() != Life::Alive || w.entity(peer)?.life() != Life::Alive {
            return None;
        }
        if w.task_demand_v18(1).is_some() {
            break;
        }
        let _ = w.request_destination(1, target);
        let _ = w.request_destination(peer, target);
        fill(&mut w, 1);
        fill(&mut w, peer);
        contact_work += step(&mut w, 1, u32::MAX)?;
    }
    let d = w.task_demand_v18(1)?;
    if d.peer != peer || d.destination != dest || d.task != task || d.resource != Resource::Wood {
        return None;
    }
    let mut offer_work = 0;
    for _ in 0..29 {
        if w.entity(1)?.life() != Life::Alive || w.entity(peer)?.life() != Life::Alive {
            return None;
        }
        if !w.cargo_active_v10(1) {
            let _ = w.request_destination(1, Position::ORIGIN);
        }
        if !w.cargo_active_v10(peer) {
            let _ = w.request_destination(peer, target);
        }
        fill(&mut w, 1);
        fill(&mut w, peer);
        if !w.cargo_active_v10(1)
            && w.entity(1)?.position() == Position::ORIGIN
            && w.entity(1)?.inventory(Resource::Wood) < 8
        {
            let _ = w.gather(1, Resource::Wood, 8);
        }
        offer_work += step(&mut w, 1, u32::MAX)?;
        let job = w
            .cargos_v10()
            .find(|j| {
                j.actor == 1
                    && j.source == source
                    && j.destination == dest
                    && j.status == CargoStatusV10::Outbound
                    && w.demand_cargo_link_v18(j.id).is_some()
            })
            .map(|j| j.id);
        if let Some(job) = job {
            return Some((w, source, dest, task, job, contact_work, offer_work));
        }
    }
    None
}
fn finish(w: &mut WorldV3, job: u64, budget: u32) -> Option<(CargoStatusV10, u64)> {
    let mut work = 0;
    for _ in 0..32 {
        let status = w.cargo_v10(job)?.status;
        if status != CargoStatusV10::Outbound {
            return Some((status, work));
        }
        work += step(w, 1, budget)?;
    }
    Some((w.cargo_v10(job)?.status, work))
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let setup = Instant::now();
    let mut searched = 0;
    let mut found = None;
    let mut refusal = None;
    for seed in 1..=256 {
        searched += 1;
        let Some((base, source, dest, task, job, contact_work, offer_work)) = pending(seed) else {
            continue;
        };
        if base.task_v4(task).unwrap().state != TaskStateV4::Open {
            continue;
        }
        let mut full = base.clone();
        let start = Instant::now();
        let Some((status, delivery_work)) = finish(&mut full, job, u32::MAX) else {
            continue;
        };
        let delivery_ms = start.elapsed().as_secs_f64() * 1000.;
        if status == CargoStatusV10::ReceiverRefused && refusal.is_none() {
            let l = full.demand_cargo_link_v18(job).unwrap();
            assert_eq!(l.credited, 0);
            assert!(l.credited_day.is_none());
            refusal = Some(
                json!({"seed":seed,"cargo":job,"status":"ReceiverRefused","credited":0,"state_hash":full.hash().unwrap()}),
            );
        }
        if status != CargoStatusV10::Delivered
            || full.demand_cargo_link_v18(job).unwrap().credited == 0
        {
            continue;
        }
        found = Some((
            seed,
            base,
            full,
            source,
            dest,
            task,
            job,
            contact_work,
            offer_work,
            delivery_work,
            delivery_ms,
        ));
        break;
    }
    let (
        seed,
        base,
        full,
        source,
        dest,
        task,
        job,
        contact_work,
        offer_work,
        delivery_work,
        delivery_ms,
    ) = found.ok_or("no genuine observed-demand delivery")?;
    let setup_ms = setup.elapsed().as_secs_f64() * 1000.;
    let j = base.cargo_v10(job).unwrap();
    let l = full.demand_cargo_link_v18(job).unwrap();
    let old_progress = base.task_v4(task).unwrap().progress;
    let new_progress = full.task_v4(task).unwrap().progress;
    assert!(new_progress >= old_progress + l.credited && l.credited > 0);
    let stock_before = base.settlement(dest).unwrap().stock(j.resource);
    let stock_after = full.settlement(dest).unwrap().stock(j.resource);
    assert!(stock_after >= stock_before + j.amount);
    let delivered_before = base.cargo_delivered_v10().unwrap()[j.resource as usize];
    let delivered_after = full.cargo_delivered_v10().unwrap()[j.resource as usize];
    assert_eq!(delivered_after, delivered_before + u64::from(j.amount));
    let mut canceled = base.clone();
    let owned = canceled.entity(j.actor).unwrap().inventory(j.resource);
    canceled
        .cancel_cargo_v10(j.actor)
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(
        canceled.entity(j.actor).unwrap().inventory(j.resource),
        owned + j.amount
    );
    assert_eq!(canceled.demand_cargo_link_v18(job).unwrap().credited, 0);
    assert_eq!(
        canceled.cargo_v10(job).unwrap().status,
        CargoStatusV10::Abandoned
    );
    let mut canceled_task = base.clone();
    let mut canceled_task_report = None;
    if canceled_task.cancel_supply_v4(j.receiver, task).is_ok() {
        canceled_task
            .set_demand_cargo_v18(false)
            .map_err(|e| format!("{e:?}"))?;
        if let Some((status, work)) = finish(&mut canceled_task, job, 7) {
            let link = canceled_task.demand_cargo_link_v18(job).unwrap();
            assert_eq!(link.credited, 0);
            assert_eq!(
                canceled_task.task_v4(task).unwrap().state,
                TaskStateV4::Cancelled
            );
            canceled_task_report = Some(
                json!({"actual_cargo_status":format!("{status:?}"),"credited":0,"task_progress":canceled_task.task_v4(task).unwrap().progress,"work":work}),
            );
        }
    }
    let start = Instant::now();
    let pending_bytes = base.to_compact_v18().map_err(|e| format!("{e:?}"))?;
    let pending_save_ms = start.elapsed().as_secs_f64() * 1000.;
    let start = Instant::now();
    let mut replay = WorldV3::from_compact_v18(&pending_bytes).map_err(|e| format!("{e:?}"))?;
    let pending_load_ms = start.elapsed().as_secs_f64() * 1000.;
    assert_eq!(base.hash().unwrap(), replay.hash().unwrap());
    let (_, split_work) = finish(&mut replay, job, 1).ok_or("split replay failed")?;
    let hash = full.hash().map_err(|e| format!("{e:?}"))?;
    assert_eq!(replay.hash().unwrap(), hash);
    assert_eq!(split_work, delivery_work);
    let completed = full.to_compact_v18().map_err(|e| format!("{e:?}"))?;
    assert_eq!(
        WorldV3::from_compact_v18(&completed)
            .unwrap()
            .hash()
            .unwrap(),
        hash
    );
    println!(
        "{}",
        json!({"fixture":"real observed demand and physical personal cargo in one shared two-settlement world","seed":seed,"search_attempts":searched,"setup_search_ms":setup_ms,
      "source":source,"destination":dest,"carrier":j.actor,"recipient":j.receiver,"task":task,"observed_day":l.demand.observed_day,"observed_remaining":l.demand.remaining,"priority":l.demand.priority,
      "actual_posted_day":j.posted_day,"route_steps":j.route_steps,"cargo_amount":j.amount,"resource":format!("{:?}",j.resource),"receipt_day":l.credited_day,"task_progress_before":old_progress,"task_progress_after":new_progress,
      "actual_task_credit":l.credited,"destination_stock_before":stock_before,"destination_stock_after":stock_after,"actual_cargo_delivered_delta":delivered_after-delivered_before,
      "contact_work":contact_work,"offer_work":offer_work,"delivery_work":delivery_work,"delivery_ms":delivery_ms,"canceled_cargo_owned_restored":j.amount,"canceled_cargo_credited":0,
      "canceled_task_path":canceled_task_report,"actual_refusal_fixture_if_observed":refusal,"pending_compact_bytes":pending_bytes.len(),"pending_save_ms":pending_save_ms,"pending_load_ms":pending_load_ms,
      "completed_compact_bytes":completed.len(),"state_hash":hash,"split_budget_replay_equal":true,"save_load_hash_equal":true,"physical_device":false})
    );
    Ok(())
}
