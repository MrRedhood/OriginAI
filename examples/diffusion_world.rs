//! Actual small shared-world science/diffusion scenario. Deliberate fixture
//! search is reported, not claimed as a high-population throughput benchmark.
use originai::world_v3::{
    ExpeditionStatusV8, Life, MigrationReply, MigrationStatus, Position, ResearchStatusV8,
    Resource, WorldV3,
};
use serde_json::json;
use std::{collections::BTreeSet, time::Instant};
fn step(w: &mut WorldV3, days: u32, budget: u32) -> Result<u64, String> {
    let mut queued = days;
    let mut work = 0;
    loop {
        let p = w
            .advance(queued, budget)
            .map_err(|e| format!("{e:?} at day {}", w.completed_day()))?;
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
fn source(seed: u64) -> Option<(WorldV3, u64, u64, u64)> {
    let mut w = WorldV3::synthetic_region_v17(seed, 1).ok()?;
    let site = w.establish_settlement(1, "Source").ok()?;
    let mut members = vec![1];
    for n in 0..9 {
        let a = w
            .spawn_synthetic(
                originai::world_v3::SpeciesId::Human,
                22 + n,
                Position::ORIGIN,
            )
            .ok()?;
        if w.invite_member(site, a).ok()? {
            members.push(a);
        }
    }
    let proposer = members.into_iter().find(|&a| {
        w.configure_science_agenda_v8(a, site, Position { x: 2, y: 0 }, Resource::Stone)
            .is_ok()
    })?;
    for r in [Resource::Stone, Resource::Fiber] {
        w.gather(proposer, r, 2).ok()?;
        w.deposit(proposer, site, r, 2).ok()?;
    }
    let mut work = 0;
    for _ in 0..70 {
        work += step(&mut w, 1, u32::MAX).ok()?;
        if let Some(t) = w.survey_technology_v8(site) {
            let r = w.research_v8(t.research)?;
            if r.status == ResearchStatusV8::Validated {
                let research = r.id;
                return Some((w, site, research, work));
            }
        }
    }
    None
}
type Trial = (WorldV3, u64, u32, u64, u32, u64);
fn trial(base: &WorldV3, source: u64, carrier: u64, x: i32) -> Option<Trial> {
    let mut w = base.clone();
    let p = Position { x, y: 0 };
    let f = w
        .spawn_synthetic(originai::world_v3::SpeciesId::Human, 25, p)
        .ok()?;
    let dest = w.establish_settlement(f, "Receiving camp").ok()?;
    for _ in 0..10 {
        let a = w
            .spawn_synthetic(originai::world_v3::SpeciesId::Human, 25, p)
            .ok()?;
        let _ = w.invite_member(dest, a).ok()?;
    }
    for r in [Resource::Stone, Resource::Fiber] {
        w.gather(f, r, 2).ok()?;
        w.deposit(f, dest, r, 2).ok()?;
    }
    let mut migration_work = 0;
    let mut accepted = false;
    for _ in 0..4 {
        if w.offer_migration_v4(carrier, dest).ok()? == MigrationReply::Accepted {
            accepted = true;
            break;
        }
        migration_work += step(&mut w, 1, u32::MAX).ok()?;
    }
    if !accepted {
        return None;
    }
    for _ in 0..12 {
        if w.migration_v4(carrier)
            .is_some_and(|m| m.status == MigrationStatus::Arrived)
        {
            break;
        }
        migration_work += step(&mut w, 1, u32::MAX).ok()?;
    }
    let m = w.migration_v4(carrier)?;
    if m.status != MigrationStatus::Arrived || m.from != Some(source) || m.destination != dest {
        return None;
    }
    let arrival = w.completed_day();
    let initial = w.clone();
    w.set_survey_diffusion_v17(true).ok()?;
    let mut adoption_work = 0;
    for _ in 0..16 {
        adoption_work += step(&mut w, 1, u32::MAX).ok()?;
        if w.adopted_survey_v17(dest).is_some() {
            let a = w.adopted_survey_v17(dest)?;
            if a.demonstration.carrier != carrier || a.demonstration.source != source {
                return None;
            }
            let elapsed = w.completed_day() - arrival;
            // Repeat the real selected state from its pre-adoption boundary
            // with different work budget. State hash and actual consumption agree.
            let mut replay = initial;
            replay.set_survey_diffusion_v17(true).ok()?;
            let replay_work = step(&mut replay, elapsed, 7).ok()?;
            if w.hash().ok()? != replay.hash().ok()? || adoption_work != replay_work {
                return None;
            }
            return Some((w, dest, arrival, migration_work, elapsed, adoption_work));
        }
    }
    None
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let setup = Instant::now();
    let mut source_attempts = 0u32;
    let mut migration_attempts = 0u32;
    let mut chosen = None;
    'search: for seed in 1..=48 {
        source_attempts += 1;
        let Some((base, source, research, source_work)) = source(seed) else {
            continue;
        };
        let r = base.research_v8(research).unwrap();
        let actors: BTreeSet<_> = [r.lead, r.validator, r.trial_workers[0], r.trial_workers[1]]
            .into_iter()
            .flatten()
            .collect();
        for carrier in actors {
            if base.entity(carrier).is_none_or(|a| a.life() != Life::Alive) {
                continue;
            }
            for x in [4, 6, 8, 10, -4, -6] {
                migration_attempts += 1;
                if let Some((w, dest, arrival, migration_work, adoption_days, adoption_work)) =
                    trial(&base, source, carrier, x)
                {
                    chosen = Some((
                        w,
                        seed,
                        source,
                        research,
                        source_work,
                        dest,
                        arrival,
                        migration_work,
                        adoption_days,
                        adoption_work,
                    ));
                    break 'search;
                }
            }
        }
    }
    let (
        mut w,
        seed,
        source,
        research,
        source_work,
        dest,
        arrival,
        migration_work,
        adoption_days,
        adoption_work,
    ) = chosen.ok_or("no actual adoption fixture")?;
    let setup_ms = setup.elapsed().as_secs_f64() * 1000.;
    let a = *w.adopted_survey_v17(dest).ok_or("missing adoption")?;
    let r = w
        .research_v8(research)
        .ok_or("missing source research")?
        .clone();
    let source_observations: Vec<_> = r
        .observations
        .iter()
        .map(|&id| {
            w.expedition_v8(id)
                .unwrap()
                .observation
                .as_ref()
                .unwrap()
                .observer
        })
        .collect();
    assert_eq!(source_observations.len(), 2);
    assert_ne!(source_observations[0], source_observations[1]);
    assert!(w.survey_technology_v8(dest).is_none());
    assert_eq!(w.effective_survey_days_v17(dest, a.learned_day), 2);
    assert_eq!(w.effective_survey_days_v17(dest, a.effective_day), 1);
    let stock = w.settlement(dest).unwrap();
    assert_eq!(stock.stock(Resource::Stone), 1);
    assert_eq!(stock.stock(Resource::Fiber), 1);
    let summary = w.diffusion_summary_v17().unwrap();
    let adoption_hash = w.hash().map_err(|e| format!("{e:?}"))?;
    let start = Instant::now();
    let compact = w.to_compact_v17().map_err(|e| format!("{e:?}"))?;
    let save_ms = start.elapsed().as_secs_f64() * 1000.;
    let start = Instant::now();
    let restored = WorldV3::from_compact_v17(&compact).map_err(|e| format!("{e:?}"))?;
    let load_ms = start.elapsed().as_secs_f64() * 1000.;
    assert_eq!(restored.hash().unwrap(), adoption_hash);
    assert_eq!(restored.diffusion_summary_v17(), Some(summary));
    // Attempt genuine future survey, keeping actual status if it fails. No
    // manufactured completion; adoption and resulting one-day requirement
    // are independently established above.
    w.set_survey_diffusion_v17(false)
        .map_err(|e| format!("{e:?}"))?;
    step(&mut w, 1, 4096)?;
    let at = w.settlement(dest).unwrap().position();
    let mut outbound = None;
    for _ in 0..24 {
        let id = w
            .spawn_synthetic(originai::world_v3::SpeciesId::Human, 25, at)
            .map_err(|e| format!("{e:?}"))?;
        if !w.invite_member(dest, id).map_err(|e| format!("{e:?}"))? {
            continue;
        }
        if w.gather(id, Resource::Food, 8).is_err() || w.gather(id, Resource::Water, 8).is_err() {
            continue;
        }
        for dx in [-2, 2, 3] {
            if let Ok(e) = w.offer_expedition_v8(
                id,
                Position {
                    x: at.x + dx,
                    y: at.y,
                },
                Resource::Stone,
            ) {
                if w.expedition_v8(e).unwrap().status == ExpeditionStatusV8::Outbound {
                    outbound = Some(e);
                    break;
                }
            }
        }
        if outbound.is_some() {
            break;
        }
    }
    let mut survey = None;
    if let Some(id) = outbound {
        assert_eq!(w.expedition_v8(id).unwrap().required_survey_days, 1);
        for _ in 0..16 {
            let status = w.expedition_v8(id).unwrap().status;
            if matches!(
                status,
                ExpeditionStatusV8::Completed
                    | ExpeditionStatusV8::Abandoned
                    | ExpeditionStatusV8::ParticipantEnded
            ) {
                break;
            }
            step(&mut w, 1, 4096)?;
        }
        let e = w.expedition_v8(id).unwrap();
        survey = Some(
            json!({"id":id,"required_days":e.required_survey_days,"progress":e.survey_progress,"status":format!("{:?}",e.status),"returned_observation":e.status==ExpeditionStatusV8::Completed&&e.observation.is_some()}),
        );
    }
    println!(
        "{}",
        json!({"fixture":"actual shared two-settlement synthetic science and migration","seed":seed,"source_search_attempts":source_attempts,"migration_search_attempts":migration_attempts,
      "setup_search_ms":setup_ms,"source":source,"destination":dest,"source_research":research,"source_research_validated_day":r.ended_day,"independent_source_observers":source_observations,
      "source_work":source_work,"migration_arrival_day":arrival,"migration_work":migration_work,"migration_traversed":a.demonstration.traversed,"carrier":a.demonstration.carrier,
      "demonstrated_day":a.demonstration.demonstrated_day,"learner":a.learner,"learned_day":a.learned_day,"effective_day":a.effective_day,"adoption_days_from_arrival":adoption_days,"adoption_work":adoption_work,
      "actual_community_material_consumed":{"stone":1,"fiber":1},"remaining_community_material":{"stone":1,"fiber":1},"attempts":summary.attempts,"refusals":summary.refusals,"adopted":summary.adopted,
      "population_at_adoption":restored.population_size(),"living_at_adoption":restored.get_living_humans(),"compact_bytes":compact.len(),"save_ms":save_ms,"load_ms":load_ms,
      "adoption_hash":adoption_hash,"split_budget_replay_equal":true,"save_load_hash_equal":true,"future_real_survey":survey,"physical_device":false})
    );
    Ok(())
}
