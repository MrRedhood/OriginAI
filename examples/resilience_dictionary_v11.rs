#![recursion_limit = "256"]
//! Actual same-world ecology, human fictional health and capacity measurements.
//! This is developer tooling; no real epidemiology or medical model.
use originai::world_v3::{
    CompactPreflightV10, InterestV4, Life, Position, RegionCoord, Resource, WorldV3,
};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    time::Instant,
};
fn peak() -> Option<u64> {
    fs::read_to_string("/proc/self/status")
        .ok()?
        .lines()
        .find(|x| x.starts_with("VmHWM:"))?
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()
}
fn percentile(samples: &[f64], p: f64) -> f64 {
    samples[((samples.len().saturating_sub(1) as f64) * p).ceil() as usize]
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<_> = env::args().collect();
    if !(a.len() == 4 || a.len() == 5 && (a[4] == "--preflight-only" || a[4] == "--atomic-file")) {
        return Err(
            "usage resilience_dictionary_v11 POPULATION DAYS SEED [--preflight-only|--atomic-file]"
                .into(),
        );
    }
    let n: usize = a[1].parse()?;
    let days: u32 = a[2].parse()?;
    let seed: u64 = a[3].parse()?;
    let started = Instant::now();
    let mut w = if n == 5 {
        WorldV3::canonical_v10(seed)
    } else {
        WorldV3::synthetic_region_with_record_limit_v10(seed, n, 110_000)
            .map_err(|e| format!("create {e:?}"))?
    };
    let mut chunks = BTreeSet::new();
    let mut camps = 0;
    if n != 5 {
        let mut groups: BTreeMap<Position, Vec<u64>> = BTreeMap::new();
        for e in w.entities() {
            groups.entry(e.position()).or_default().push(e.id());
            chunks.insert(e.position().chunk());
        }
        let cap = 128usize.min((n / 8).max(1));
        let skip = (groups.len() / cap).max(1);
        for (j, (_, ids)) in groups.iter().enumerate().step_by(skip).take(cap) {
            for &actor in ids {
                if let Ok(c) = w.establish_settlement(actor, &format!("Synthetic habitat camp {j}"))
                {
                    camps += 1;
                    for &peer in ids.iter().filter(|id| **id != actor).take(8) {
                        let _ = w.invite_member(c, peer);
                    }
                    // Real initial collection, not free injection or habitat edits.
                    for (r, amount) in [
                        (Resource::Wood, 10),
                        (Resource::Fiber, 5),
                        (Resource::Stone, 3),
                        (Resource::Food, 6),
                        (Resource::Water, 6),
                    ] {
                        if w.gather(actor, r, amount).is_ok() {
                            let _ = w.deposit(actor, c, r, amount);
                        }
                    }
                    break;
                }
            }
        }
    }
    w.configure_interest_v4(InterestV4 {
        focus: Some(Position::ORIGIN),
        detailed: 32,
        local: 64,
        settlement: 320,
        regional: 720,
    })
    .map_err(|e| format!("interest {e:?}"))?;
    let init_ms = started.elapsed().as_secs_f64() * 1000.;
    let started = Instant::now();
    let (mut calls, mut work, mut actor_steps) = (0u64, 0u64, 0u64);
    let mut samples = Vec::new();
    let mut queued = days;
    let mut error = None;
    loop {
        let tick = Instant::now();
        let p = match w.advance(queued, 4096) {
            Ok(p) => p,
            Err(e) => {
                error = Some(format!("advance day {} {e:?}", w.completed_day()));
                break;
            }
        };
        samples.push(tick.elapsed().as_secs_f64() * 1000.);
        queued = 0;
        calls += 1;
        work += u64::from(p.work_used);
        actor_steps += u64::from(p.actor_steps);
        if p.pending_days == 0 {
            break;
        }
        if p.work_used == 0 {
            return Err("stalled scheduler".into());
        }
    }
    let sim_ms = started.elapsed().as_secs_f64() * 1000.;
    let sim_peak = peak();
    let mut tiers = [0usize; 5];
    let mut regions = BTreeSet::new();
    for e in w.entities().filter(|e| e.life() == Life::Alive) {
        chunks.insert(e.position().chunk());
        regions.insert(RegionCoord::from_position(e.position()));
        if let Some(t) = w.simulation_tier_v4(e.id()) {
            tiers[t as usize] += 1;
        }
    }
    let mut habitat_cells = 0usize;
    let mut degraded = 0usize;
    let mut min_quality = 1000;
    let mut habitat_damage = [0u64; 2];
    for c in chunks {
        if let Ok(q) = w.ecology_snapshot_v9(c) {
            if !q.known {
                continue;
            }
            habitat_cells += 1;
            min_quality = min_quality.min(q.vegetation.min(q.wildlife_support));
            if q.vegetation < 1000 || q.wildlife_support < 1000 {
                degraded += 1;
            }
            for (i, d) in q.damage.iter().enumerate() {
                habitat_damage[i] += d;
            }
        }
    }
    let disease = w.disease_population_v9().unwrap_or([0; 4]);
    assert_eq!(disease.iter().sum::<u32>(), w.get_living_humans());
    assert_eq!(tiers.iter().sum::<usize>(), w.get_living_entities());
    samples.sort_by(|a, b| a.total_cmp(b));
    if samples.is_empty() {
        samples.push(0.);
    }
    let hash = w.hash().map_err(|e| format!("hash {e:?}"))?;
    let footprint = w.footprint_v10().map_err(|e| format!("footprint {e:?}"))?;
    let encoded_raw = w
        .dictionary_raw_bytes_v11()
        .map_err(|e| format!("dictionary raw {e:?}"))?;
    let mut report = json!({
      "scenario":if n==5{"canonical-five"}else{"synthetic-shared-habitat-health"},"population_initial":n,"days_requested":days,"seed":seed,"completed_day":w.completed_day(),"living":w.get_living_humans(),"camps":camps,
      "ecology_total_modified_cells":w.ecology_cells_v9(),"ecology_sampled_known_cells":habitat_cells,"ecology_sampled_degraded_cells":degraded,"ecology_sampled_min_quality":min_quality,"ecology_sampled_damage":habitat_damage,
      "disease_stage_counts":disease,"disease_event_counts":w.disease_event_counts_v9(),"sanitation_jobs":w.sanitation_jobs_v9().count(),"sanitation_water_spent":w.sanitation_spent_v9(),
      "tiers":tiers,"aggregate_population":tiers[2]+tiers[3]+tiers[4],"settlement_count":w.settlements().count(),"regions_with_living":regions.len(),"loaded_chunks":w.loaded_chunks(),"modified_chunks":w.modified_chunks(),"path_cache_size":w.route_cache_size(),"task_count":w.tasks_v4().count(),"pending_days":w.pending_days(),
      "initialization_ms":init_ms,"simulation_ms":sim_ms,"sim_peak_kib":sim_peak,"calls":calls,"work":work,"actor_steps":actor_steps,"step_p50_ms":percentile(&samples,0.50),"step_p95_ms":percentile(&samples,0.95),"step_p99_ms":percentile(&samples,0.99),"step_max_ms":samples.last(),"budget":4096,"workers":1,
      "state_hash":hash,"serialized_footprint":footprint,"physical_device":false,"dictionary_wire_raw_bytes":encoded_raw,"spatial_version":w.spatial_version(),"persistence_format":"OAI11D","lifetime_record_capacity":w.record_capacity_v10().lifetime_limit,"ready_births":w.record_capacity_v10().ready_births,"total_records":w.population_size(),"actual_births":w.population_size().saturating_sub(n)
    });
    let started = Instant::now();
    let preflight = w
        .dictionary_preflight_v11()
        .map_err(|e| format!("preflight {e:?}"))?;
    report["preflight_ms"] = json!(started.elapsed().as_secs_f64() * 1000.);
    report["preflight"] = json!(match preflight {
        CompactPreflightV10::Fits(_) => "fits",
        CompactPreflightV10::RawLimit => "raw_limit",
        CompactPreflightV10::CompressedLimit => "compressed_limit",
        CompactPreflightV10::OtherLimit => "other_limit",
        CompactPreflightV10::EncodingFailure => "encoding_failure",
    });
    if let CompactPreflightV10::Fits(m) = preflight {
        report["raw_save_bytes"] = json!(m.raw_bytes);
        report["compact_preflight_bytes"] = json!(m.container_bytes);
    }
    if let Some(e) = error {
        report["status"] = json!("advance_failed");
        report["error"] = json!(e);
        report["save_load_hash_equal"] = json!(false);
    } else if a.len() == 5 && a[4] == "--preflight-only" {
        report["status"] = json!("preflight_only");
        report["save_load_hash_equal"] = Value::Null;
    } else if matches!(preflight, CompactPreflightV10::Fits(_)) {
        let started = Instant::now();
        let restored = if a.get(4).is_some_and(|v| v == "--atomic-file") {
            // Unique caller-owned temporary directory; never overwrite external data.
            let dir = std::env::temp_dir()
                .join(format!("originai-dictionary-bench-{}", std::process::id()));
            fs::create_dir(&dir)?;
            struct Cleanup(std::path::PathBuf);
            impl Drop for Cleanup {
                fn drop(&mut self) {
                    let _ = fs::remove_dir_all(&self.0);
                }
            }
            let _cleanup = Cleanup(dir.clone());
            let path = dir.join("world.oai11d");
            let m = w.save_compact_dictionary_atomic_v11(&path)?;
            report["save_ms"] = json!(started.elapsed().as_secs_f64() * 1000.);
            report["save_bytes"] = json!(fs::metadata(&path)?.len());
            assert_eq!(m.container_bytes, fs::metadata(&path)?.len());
            let start = Instant::now();
            let restored = WorldV3::load_compact_dictionary_file_v11(&path)?;
            report["load_ms"] = json!(start.elapsed().as_secs_f64() * 1000.);
            report["persistence_execution"] = "atomic_file".into();
            restored
        } else {
            let bytes = w
                .to_compact_dictionary_v11()
                .map_err(|e| format!("save {e:?}"))?;
            report["save_ms"] = json!(started.elapsed().as_secs_f64() * 1000.);
            report["save_bytes"] = json!(bytes.len());
            let start = Instant::now();
            let restored =
                WorldV3::from_compact_dictionary_v11(&bytes).map_err(|e| format!("load {e:?}"))?;
            report["load_ms"] = json!(start.elapsed().as_secs_f64() * 1000.);
            report["persistence_execution"] = "bounded_buffer".into();
            restored
        };
        assert_eq!(
            hash,
            restored
                .hash()
                .map_err(|e| format!("restored hash {e:?}"))?
        );
        report["save_load_hash_equal"] = json!(true);
        report["status"] = json!("passed");
    } else {
        report["status"] = json!("save_capacity_or_encoding_failure");
        report["save_load_hash_equal"] = json!(false);
    }
    report["whole_peak_kib"] = json!(peak());
    println!("{report}");
    Ok(())
}
