//! Real shared synthetic world. Only actual gathered deposits, voluntary construction
//! labor and independently requested daily shelter protection; no injected building.
use originai::world_v3::{InterestV4, Life, Position, Resource, StructureKind, WorldV3};
use serde_json::json;
use std::{collections::BTreeMap, env, time::Instant};
fn advance(w: &mut WorldV3, days: u32) -> Result<u64, Box<dyn std::error::Error>> {
    let mut queued = days;
    let mut work = 0u64;
    loop {
        let p = w
            .advance(queued, 4096)
            .map_err(|e| format!("day {} {e:?}", w.completed_day()))?;
        work += u64::from(p.work_used);
        queued = 0;
        if p.pending_days == 0 {
            return Ok(work);
        }
        if p.work_used == 0 {
            return Err("stalled".into());
        }
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    let n: usize = args.get(1).map_or(Ok(10000), |s| s.parse())?;
    let prep: u32 = args.get(2).map_or(Ok(30), |s| s.parse())?;
    let days: u32 = args.get(3).map_or(Ok(10), |s| s.parse())?;
    let mut w = WorldV3::synthetic_region_v16(12345, n).map_err(|e| format!("{e:?}"))?;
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
            continue;
        }
        groups.entry(key).or_default().push(a.id());
    }
    let mut camps = Vec::new();
    let mut accepted = 0;
    let mut posted = 0;
    let mut deposits = [0u64; 3];
    for ids in groups.values() {
        let founder = ids[0];
        if let Ok(site) = w.establish_settlement(founder, &format!("Shelter benchmark {founder}")) {
            camps.push(site);
            for &id in &ids[1..] {
                if w.invite_member(site, id).unwrap_or(false) {
                    accepted += 1;
                }
            }
            for (i, (r, n)) in [
                (Resource::Wood, 10),
                (Resource::Stone, 4),
                (Resource::Fiber, 2),
            ]
            .into_iter()
            .enumerate()
            {
                if w.gather(founder, r, n)
                    .and_then(|_| w.deposit(founder, site, r, n))
                    .is_ok()
                {
                    deposits[i] += u64::from(n);
                }
            }
            if w.propose_structure(founder, site, StructureKind::BasicShelter)
                .is_ok()
            {
                posted += 1;
            }
        }
    }
    let start = Instant::now();
    let prep_work = advance(&mut w, prep)?;
    let prep_ms = start.elapsed().as_secs_f64() * 1000.;
    let built = camps
        .iter()
        .filter(|&&c| w.settlement(c).unwrap().has_shelter())
        .count();
    let prep_capacity: u64 = camps
        .iter()
        .map(|&c| u64::from(w.shelter_capacity_v16(c)))
        .sum();
    w.set_finite_shelter_v16(true)
        .map_err(|e| format!("{e:?}"))?;
    let start = Instant::now();
    let work = advance(&mut w, days)?;
    let simulation_ms = start.elapsed().as_secs_f64() * 1000.;
    let s = w.shelter_summary_v16().unwrap();
    let day = w.completed_day();
    let mut latest_claims = 0u64;
    let mut full_sites = 0u64;
    let mut actual_health_samples = 0u64;
    let mut actual_exposure = 0u64;
    let mut actual_recovered = 0u64;
    for &site in &camps {
        if let Some(r) = w.shelter_use_v16(site).filter(|r| r.last_day == day) {
            latest_claims += r.claims.len() as u64;
            if r.claims
                .last()
                .is_some_and(|c| r.claims.len() >= usize::from(c.capacity_at_claim))
            {
                full_sites += 1;
            }
            for c in &r.claims {
                let actor = w.entity(c.actor).unwrap();
                let effects = actor.health_state().last_effects();
                if effects.day == day {
                    actual_health_samples += 1;
                    actual_exposure += u64::from(effects.exposure_damage);
                    actual_recovered += u64::from(effects.health_recovered);
                }
            }
        }
    }
    let hash = w.hash().map_err(|e| format!("{e:?}"))?;
    let bytes = w.to_compact_v16().map_err(|e| format!("{e:?}"))?;
    let restored = WorldV3::from_compact_v16(&bytes).map_err(|e| format!("{e:?}"))?;
    assert_eq!(restored.hash().unwrap(), hash);
    assert_eq!(restored.shelter_summary_v16(), Some(s));
    let living = w.entities().filter(|a| a.life() == Life::Alive).count();
    println!(
        "{}",
        json!({"population_initial":n,"completed_day":day,"living":living,"actual_camps":camps.len(),
      "accepted_members":accepted,"actual_deposited_wood_stone_fiber":deposits,"actual_projects_posted":posted,
      "actual_built_at_policy_start":built,"actual_capacity_at_start":prep_capacity,"prep_days":prep,"prep_work":prep_work,"prep_ms":prep_ms,
      "shelter_sites_with_claims":s.sites,"actual_protected_person_days":s.total_protected_days,"latest_day_claims":latest_claims,
      "latest_day_full_sites":full_sites,"latest_day_claim_health_samples":actual_health_samples,"latest_day_claim_exposure_damage":actual_exposure,
      "latest_day_claim_health_recovered":actual_recovered,"work":work,"simulation_ms":simulation_ms,"compact_bytes":bytes.len(),"state_hash":hash,
      "save_load_hash_equal":true,"physical_device":false})
    );
    Ok(())
}
