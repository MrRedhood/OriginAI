//! Real small paired two-harvest soil scenario, actual compost recovery.
use originai::world_v3::{
    FarmPlotV6, GoodV6, Life, ProcessingStateV6, RecipeV6, Resource, WorldV3,
};
use serde_json::json;
use std::time::Instant;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Crop {
    yield_units: u32,
    fertility: u8,
    health: u8,
    planted: u32,
    finished: u32,
    work: u64,
}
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
fn farmer(w: &WorldV3, id: u64) -> Option<u64> {
    let pos = w.settlement(id)?.position();
    w.settlement(id)?.members().find(|&a| {
        w.entity(a)
            .is_some_and(|e| e.life() == Life::Alive && e.position() == pos && e.age_years() >= 18)
    })
}
fn job(w: &mut WorldV3, site: u64, recipe: RecipeV6) -> Option<(u64, u64)> {
    let actor = farmer(w, site)?;
    let id = w.offer_processing_v6(actor, site, recipe, 100).ok()?;
    let mut work = 0;
    for _ in 0..60 {
        let j = w.processing_job_v6(id)?;
        if j.state == ProcessingStateV6::Completed {
            return Some((id, work));
        }
        if j.state != ProcessingStateV6::Open {
            return None;
        }
        work += step(w, 1, u32::MAX)?;
    }
    None
}
fn cycle(w: &mut WorldV3, site: u64) -> Option<Crop> {
    let a = farmer(w, site)?;
    w.gather(a, Resource::Food, 2).ok()?;
    w.deposit(a, site, Resource::Food, 2).ok()?;
    let available = w.settlement(site)?.stock(Resource::Water);
    if available < 40 {
        let n = 40 - available;
        if w.gather(a, Resource::Water, n).is_ok() {
            let _ = w.deposit(a, site, Resource::Water, n);
        }
    }
    let (_, select_work) = job(w, site, RecipeV6::SelectSeed)?;
    let (_, plant_work) = job(w, site, RecipeV6::PlantCrop)?;
    let planted = w.farm_plot_v6(site)?.planted_day;
    let fertility = w.farm_plot_v6(site)?.fertility;
    let mut work = select_work + plant_work;
    for _ in 0..85 {
        if w.farm_plot_v6(site)?.ripe() {
            break;
        }
        work += step(w, 1, u32::MAX)?;
    }
    let p = w.farm_plot_v6(site)?;
    if !FarmPlotV6::ripe(p) {
        return None;
    }
    let health = p.health;
    let (id, harvest_work) = job(w, site, RecipeV6::HarvestCrop)?;
    Some(Crop {
        yield_units: w.processing_job_v6(id)?.result_units,
        fertility,
        health,
        planted,
        finished: w.completed_day(),
        work: work + harvest_work,
    })
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let setup = Instant::now();
    let mut attempts = 0;
    let mut selected = None;
    for seed in 1..=200 {
        attempts += 1;
        let mut old = WorldV3::synthetic_region_v20(seed, 4).map_err(|e| format!("{e:?}"))?;
        let Some(site) = old.establish_settlement(1, "Farm").ok() else {
            continue;
        };
        if old.soil_fertility_v20(site).is_none() {
            continue;
        }
        for id in 2..=4 {
            let _ = old.invite_member(site, id).map_err(|e| format!("{e:?}"))?;
        }
        let mut w = old.clone();
        w.set_soil_care_v20(true).map_err(|e| format!("{e:?}"))?;
        let Some(first) = cycle(&mut w, site) else {
            continue;
        };
        let Some(old_first) = cycle(&mut old, site) else {
            continue;
        };
        if first != old_first {
            continue;
        }
        let Some(second) = cycle(&mut w, site) else {
            continue;
        };
        let Some(old_second) = cycle(&mut old, site) else {
            continue;
        };
        if second.yield_units >= old_second.yield_units
            || second.fertility >= old_second.fertility
            || second.health != old_second.health
            || second.planted != old_second.planted
            || second.finished != old_second.finished
        {
            continue;
        }
        let harvested = *w.soil_site_v20(site).unwrap();
        w.set_soil_care_v20(false).map_err(|e| format!("{e:?}"))?;
        let before = w.processing_totals_v6().unwrap();
        let Some((compost_job, compost_work)) = job(&mut w, site, RecipeV6::Compost) else {
            continue;
        };
        let manufactured = w.processing_totals_v6().unwrap();
        if w.goods_stock_v6(site).unwrap()[GoodV6::Compost as usize] != 2 {
            continue;
        }
        w.set_soil_care_v20(true).map_err(|e| format!("{e:?}"))?;
        let initial = w.clone();
        let prior = *w.soil_site_v20(site).unwrap();
        let start = w.completed_day();
        let mut amendment_work = 0;
        let mut done = false;
        for _ in 0..20 {
            let Some(work) = step(&mut w, 1, u32::MAX) else {
                break;
            };
            amendment_work += work;
            if w.soil_site_v20(site).unwrap().amendments > prior.amendments {
                done = true;
                break;
            }
        }
        if !done {
            continue;
        }
        let after = *w.soil_site_v20(site).unwrap();
        selected = Some((
            seed,
            site,
            first,
            second,
            old_second,
            harvested,
            before,
            manufactured,
            compost_job,
            compost_work,
            initial,
            prior,
            w,
            after,
            start,
            amendment_work,
        ));
        break;
    }
    let (
        seed,
        site,
        first,
        second,
        old_second,
        harvested,
        before,
        manufactured,
        compost_job,
        compost_work,
        initial,
        prior,
        w,
        after,
        start,
        amendment_work,
    ) = selected.ok_or("no genuine paired harvest and compost recovery")?;
    let setup_ms = setup.elapsed().as_secs_f64() * 1000.;
    let final_totals = w.processing_totals_v6().unwrap();
    assert_eq!(
        manufactured.3[GoodV6::OrganicWaste as usize],
        before.3[GoodV6::OrganicWaste as usize] + 2
    );
    assert_eq!(
        manufactured.2[GoodV6::Compost as usize],
        before.2[GoodV6::Compost as usize] + 2
    );
    assert_eq!(
        final_totals.3[GoodV6::Compost as usize] - manufactured.3[GoodV6::Compost as usize],
        u64::from(after.amendments - prior.amendments)
    );
    assert_eq!(
        u64::from(after.current),
        u64::from(after.base) + after.natural_recovered + after.compost_recovered - after.depleted
    );
    let start_save = Instant::now();
    let compact = initial.to_compact_v20().map_err(|e| format!("{e:?}"))?;
    let save_ms = start_save.elapsed().as_secs_f64() * 1000.;
    let start_load = Instant::now();
    let mut replay = WorldV3::from_compact_v20(&compact).map_err(|e| format!("{e:?}"))?;
    let load_ms = start_load.elapsed().as_secs_f64() * 1000.;
    assert_eq!(initial.hash().unwrap(), replay.hash().unwrap());
    let work = step(&mut replay, w.completed_day() - start, 1).ok_or("split replay failed")?;
    let hash = w.hash().map_err(|e| format!("{e:?}"))?;
    assert_eq!(replay.hash().unwrap(), hash);
    assert_eq!(work, amendment_work);
    let final_compact = w.to_compact_v20().map_err(|e| format!("{e:?}"))?;
    assert_eq!(
        WorldV3::from_compact_v20(&final_compact)
            .unwrap()
            .hash()
            .unwrap(),
        hash
    );
    println!(
        "{}",
        json!({"fixture":"actual paired repeated crop harvest and manufactured compost care","seed":seed,"search_attempts":attempts,"setup_search_ms":setup_ms,"settlement":site,
      "first_actual_yield_both":first.yield_units,"first_fertility":first.fertility,"first_work":first.work,"second_depleted_actual_yield":second.yield_units,"second_default_off_actual_yield":old_second.yield_units,
      "second_depleted_fertility":second.fertility,"second_default_off_fertility":old_second.fertility,"second_same_crop_health":second.health,"second_same_planted_day":second.planted,
      "second_depleted_work":second.work,"second_default_off_work":old_second.work,"actual_soil_harvests":harvested.harvests,"actual_depleted_units":harvested.depleted,"soil_after_harvest":harvested.current,
      "compost_recipe_job":compost_job,"compost_recipe_work":compost_work,"actual_organic_waste_used":2,"actual_compost_manufactured":2,"actual_compost_consumed":after.amendments-prior.amendments,
      "actual_compost_recovery":after.compost_recovered-prior.compost_recovered,"actual_natural_recovery":after.natural_recovered-prior.natural_recovered,"fertility_before_amend":prior.current,"fertility_after":after.current,
      "last_amender":after.last_amender,"amendment_work":amendment_work,"amendment_elapsed_days":w.completed_day()-start,"pending_compact_bytes":compact.len(),"pending_save_ms":save_ms,"pending_load_ms":load_ms,
      "final_compact_bytes":final_compact.len(),"state_hash":hash,"split_budget_replay_equal":true,"save_load_hash_equal":true,"physical_device":false})
    );
    Ok(())
}
