//! Real small processing training/paired-efficiency scenario, not mass performance.
use originai::world_v3::{
    GoodV6, Life, ProcessingStateV6, RecipeV6, Resource, WorkDomainV19, WorldV3,
};
use serde_json::json;
use std::time::Instant;
fn feed(w: &mut WorldV3) {
    for r in [Resource::Food, Resource::Water] {
        if w.entity(1)
            .is_some_and(|a| a.life() == Life::Alive && a.inventory(r) < 8)
        {
            let _ = w.gather(1, r, 8);
        }
    }
}
fn day(w: &mut WorldV3, budget: u32) -> Option<u64> {
    let mut p = w.advance(1, budget).ok()?;
    let mut work = u64::from(p.work_used);
    while p.pending_days > 0 {
        p = w.advance(0, budget).ok()?;
        work += u64::from(p.work_used);
    }
    Some(work)
}
fn post(w: &mut WorldV3, site: u64, recipe: RecipeV6) -> Option<u64> {
    if w.entity(1)?.life() != Life::Alive
        || w.entity(1)?.position() != w.settlement(site)?.position()
    {
        return None;
    }
    for (r, n) in [
        Resource::Food,
        Resource::Water,
        Resource::Wood,
        Resource::Stone,
        Resource::Fiber,
        Resource::Medicine,
    ]
    .into_iter()
    .zip(recipe.raw())
    {
        if n > 0 {
            w.gather(1, r, n).ok()?;
            w.deposit(1, site, r, n).ok()?;
        }
    }
    w.offer_processing_v6(1, site, recipe, 100).ok()
}
fn finish(w: &mut WorldV3, site: u64, job: u64, budget: u32) -> Option<u64> {
    let mut work = 0;
    for _ in 0..40 {
        let j = w.processing_job_v6(job)?;
        if j.state == ProcessingStateV6::Completed {
            return Some(work);
        }
        if j.state != ProcessingStateV6::Open || w.entity(1)?.life() != Life::Alive {
            return None;
        }
        let at = w.settlement(site)?.position();
        // Existing accepted-route fixture primitive, not a forced work action.
        if w.entity(1)?.position() != at {
            let _ = w.request_destination(1, at);
        }
        feed(w);
        work += day(w, budget)?;
    }
    (w.processing_job_v6(job)?.state == ProcessingStateV6::Completed).then_some(work)
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let setup = Instant::now();
    let mut searched = 0;
    let mut paired_attempts = 0;
    let mut selected = None;
    'search: for seed in 1..=96 {
        searched += 1;
        let mut w = WorldV3::synthetic_region_v19(seed, 1).map_err(|e| format!("{e:?}"))?;
        let Ok(site) = w.establish_settlement(1, "Workshop") else {
            continue;
        };
        w.set_work_proficiency_v19(true)
            .map_err(|e| format!("{e:?}"))?;
        feed(&mut w);
        let mut training_jobs = Vec::new();
        let mut training_work = 0u64;
        for _ in 0..3 {
            let Some(job) = post(&mut w, site, RecipeV6::PrimitiveTool) else {
                break;
            };
            let Some(work) = finish(&mut w, site, job, u32::MAX) else {
                break;
            };
            training_jobs.push(job);
            training_work += work;
        }
        if training_jobs.len() != 3 {
            continue;
        }
        let Some(p) = w.work_profile_v19(1) else {
            continue;
        };
        if p.days != [6, 0, 0, 0, 0] || p.work != [6, 0, 0, 0, 0] {
            continue;
        }
        let training_day = w.completed_day();
        for delay in 0..4 {
            paired_attempts += 1;
            let mut base = w.clone();
            let mut okay = true;
            for _ in 0..delay {
                feed(&mut base);
                if day(&mut base, u32::MAX).is_none() {
                    okay = false;
                    break;
                }
            }
            if !okay {
                continue;
            }
            let Some(job) = post(&mut base, site, RecipeV6::SplitTimber) else {
                continue;
            };
            let mut trained = base.clone();
            let mut generic = base.clone();
            generic
                .set_work_proficiency_v19(false)
                .map_err(|e| format!("{e:?}"))?;
            let begin = Instant::now();
            let Some(trained_work) = finish(&mut trained, site, job, u32::MAX) else {
                continue;
            };
            let trained_ms = begin.elapsed().as_secs_f64() * 1000.;
            let begin = Instant::now();
            let Some(generic_work) = finish(&mut generic, site, job, u32::MAX) else {
                continue;
            };
            let generic_ms = begin.elapsed().as_secs_f64() * 1000.;
            if trained.completed_day() < generic.completed_day()
                && trained
                    .work_profile_v19(1)
                    .is_some_and(|p| p.work[0] == 8 && p.days[0] == 7)
            {
                selected = Some((
                    seed,
                    site,
                    training_jobs,
                    training_work,
                    training_day,
                    delay,
                    base,
                    job,
                    trained,
                    generic,
                    trained_work,
                    generic_work,
                    trained_ms,
                    generic_ms,
                ));
                break 'search;
            }
        }
    }
    let (
        seed,
        site,
        training_jobs,
        training_work,
        training_day,
        delay,
        base,
        job,
        trained,
        generic,
        trained_work,
        generic_work,
        trained_ms,
        generic_ms,
    ) = selected.ok_or("no actual paired proficiency acceleration")?;
    let setup_ms = setup.elapsed().as_secs_f64() * 1000.;
    let bp = base.work_profile_v19(1).unwrap();
    let p = trained.work_profile_v19(1).unwrap();
    assert_eq!(p.last_domain, WorkDomainV19::MaterialCraft);
    assert_eq!(p.last_units, 2);
    assert_eq!(p.last_job, job);
    assert_eq!(
        trained.processing_job_v6(job).unwrap().progress,
        generic.processing_job_v6(job).unwrap().progress
    );
    assert_eq!(
        trained.processing_totals_v6().unwrap(),
        generic.processing_totals_v6().unwrap()
    );
    assert_eq!(
        trained.goods_stock_v6(site).unwrap(),
        generic.goods_stock_v6(site).unwrap()
    );
    let before = base.processing_totals_v6().unwrap();
    let after = trained.processing_totals_v6().unwrap();
    let before_tool = base.storage_metrics_v6(site).unwrap().0;
    let after_tool = trained.storage_metrics_v6(site).unwrap().0;
    assert_eq!(before_tool, after_tool + 1);
    assert_eq!(generic.storage_metrics_v6(site).unwrap().0, after_tool);
    let output_before = base.goods_stock_v6(site).unwrap()[GoodV6::SplitTimber as usize];
    let output_after = trained.goods_stock_v6(site).unwrap()[GoodV6::SplitTimber as usize];
    assert_eq!(output_after, output_before + 1);
    assert_eq!(
        after.0[Resource::Wood as usize],
        before.0[Resource::Wood as usize] + 2
    );
    let mut replay = base.clone();
    let replay_work = finish(&mut replay, site, job, 1).ok_or("split replay failed")?;
    let hash = trained.hash().map_err(|e| format!("{e:?}"))?;
    assert_eq!(replay.hash().unwrap(), hash);
    assert_eq!(replay_work, trained_work);
    let begin = Instant::now();
    let compact = trained.to_compact_v19().map_err(|e| format!("{e:?}"))?;
    let save_ms = begin.elapsed().as_secs_f64() * 1000.;
    let begin = Instant::now();
    let loaded = WorldV3::from_compact_v19(&compact).map_err(|e| format!("{e:?}"))?;
    let load_ms = begin.elapsed().as_secs_f64() * 1000.;
    assert_eq!(loaded.hash().unwrap(), hash);
    assert_eq!(loaded.work_profile_v19(1), Some(p));
    println!(
        "{}",
        json!({"fixture":"actual one-person voluntary processing training, paired same-job world clones","seed":seed,"fixture_search_seeds":searched,"paired_search_attempts":paired_attempts,"setup_search_ms":setup_ms,
      "training_jobs":training_jobs,"training_work_items":training_work,"training_completed_day":training_day,"pre_job_delay":delay,"trained_actual_days_before":bp.days,"trained_actual_work_before":bp.work,
      "same_job":job,"required_work":trained.processing_job_v6(job).unwrap().required,"trained_elapsed_days":trained.completed_day()-base.completed_day(),"generic_elapsed_days":generic.completed_day()-base.completed_day(),
      "trained_scheduler_work":trained_work,"generic_scheduler_work":generic_work,"trained_ms":trained_ms,"generic_ms":generic_ms,"trained_actual_days_after":p.days,"trained_actual_work_after":p.work,
      "trained_last_useful_units":p.last_units,"trained_bonus_units":trained.proficiency_summary_v19().unwrap().bonus,"raw_wood_used_both":after.0[Resource::Wood as usize]-before.0[Resource::Wood as usize],
      "tool_uses_before":before_tool,"tool_uses_after_both":after_tool,"split_timber_output_both":output_after-output_before,"all_processing_totals_and_goods_equal":true,
      "state_hash":hash,"split_budget_replay_equal":true,"compact_bytes":compact.len(),"save_ms":save_ms,"load_ms":load_ms,"save_load_hash_equal":true,"physical_device":false})
    );
    Ok(())
}
