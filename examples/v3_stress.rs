//! Extended v3 stress workload. Run release on the host in scheduled CI.
//! Fail closed on mismatches. Reports measured behavior, never Android FPS.
use originai::{
    mind::MEMORY_LIMIT,
    world_v3::{LodConfig, Position, V3Error, WorldV3, MAX_CACHED_CHUNKS, MAX_MODIFIED_CHUNKS},
};
use serde_json::json;
use std::{fs, time::Instant};

fn rss(name: &str) -> Option<u64> {
    let s = fs::read_to_string("/proc/self/status").ok()?;
    s.lines()
        .find(|l| l.starts_with(name))?
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()
}
fn rng(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9e3779b97f4a7c15);
    let mut y = *x;
    y = (y ^ (y >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    y = (y ^ (y >> 27)).wrapping_mul(0x94d049bb133111eb);
    y ^ (y >> 31)
}
fn verify(w: &WorldV3) -> usize {
    // The loader validates exact conservation, every ID, all paths, cursor,
    // health, settlement memberships and bounded knowledge/memory.
    let raw = w.to_json().unwrap();
    let restored = WorldV3::from_json(&raw).unwrap();
    assert_eq!(w.hash().unwrap(), restored.hash().unwrap());
    let (s0, s1) = w.tier_counts();
    assert_eq!(s0 + s1, w.get_living_entities());
    assert!(w.get_living_humans() as usize <= w.get_living_entities());
    assert!(w.loaded_chunks() <= MAX_CACHED_CHUNKS);
    assert!(w.modified_chunks() <= MAX_MODIFIED_CHUNKS);
    for e in w.entities() {
        assert!(e.mind().knowledge().len() <= 24);
        assert!(e.mind().history().entries.len() <= MEMORY_LIMIT);
    }
    raw.len()
}
fn advance_exact(
    w: &mut WorldV3,
    days: u32,
    mut budget_rng: Option<&mut u64>,
    checkpoint_every: u64,
) -> (u64, u64, u64) {
    // Queue with zero budget to explicitly exercise persistent scheduled work.
    let mut p = w.advance(days, 0).unwrap();
    assert_eq!(p.work_used, 0);
    let mut steps = 0u64;
    let mut calls = 0u64;
    let mut checkpoints = 0u64;
    while p.pending_days > 0 {
        let budget = budget_rng
            .as_mut()
            .map_or(8192, |r| 1 + (rng(r) % 2048) as u32);
        p = w.advance(0, budget).unwrap();
        assert!(p.work_used > 0 && p.work_used <= budget);
        steps += u64::from(p.actor_steps);
        calls += 1;
        if checkpoint_every > 0 && calls.is_multiple_of(checkpoint_every) && p.pending_days > 0 {
            let bytes = w.to_json().unwrap();
            let resumed = WorldV3::from_json(&bytes).unwrap();
            assert_eq!(resumed.hash().unwrap(), w.hash().unwrap());
            *w = resumed;
            checkpoints += 1;
        }
    }
    verify(w);
    (steps, calls, checkpoints)
}
fn connected_budget_stress() -> serde_json::Value {
    let seed = 12345;
    let mut one = WorldV3::synthetic_region(seed, 10_000).unwrap();
    let config = LodConfig {
        focus: Some(Position::ORIGIN),
        detailed_radius_cells: 64,
    };
    one.configure_lod(config).unwrap();
    let mut split = one.clone();
    let mut r = 0x1718_a199_7122_5342;
    let warm_rss = rss("VmRSS:");
    let t = Instant::now();
    let (a, ac, _) = advance_exact(&mut one, 30, None, 0);
    let (b, bc, checkpoints) = advance_exact(&mut split, 30, Some(&mut r), 32);
    assert!(checkpoints > 0);
    assert_eq!(a, b);
    assert_eq!(one.hash().unwrap(), split.hash().unwrap());
    assert_eq!(one.population_size(), 10_000);
    assert_eq!(split.population_size(), 10_000);
    let (s0, s1) = split.tier_counts();
    let peak = rss("VmHWM:");
    // Broad Linux CI guard: actual process includes both worlds and serialized
    // validation copies. Not a low-end Android guarantee.
    if let Some(kib) = peak {
        assert!(
            kib < 512 * 1024,
            "v3 two-world stress exceeded 512 MiB host guard: {kib} KiB"
        );
    }
    json!({"population_per_world":10000,"independent_comparison_runs":2,
        "worlds_per_run":1,"days":30,"actor_updates_each":a,
        "normal_calls":ac,"random_budget_calls":bc,"mid_day_save_loads":checkpoints,
        "hash":split.hash().unwrap(),"equal_completed_hash":true,
        "living":split.get_living_entities(),"s0":s0,"s1":s1,"aggregated":0,
        "initial_rss_kib":warm_rss,"peak_rss_kib":peak,
        "elapsed_seconds_for_both_runs":t.elapsed().as_secs_f64()})
}
fn randomized() -> serde_json::Value {
    let mut results = Vec::new();
    for seed in [7, 41, 113, 12345] {
        // Compact population remains one world; movement is randomized only
        // within its guaranteed passable origin chunk.
        let mut a = WorldV3::synthetic(seed, 100).unwrap();
        let mut b = a.clone();
        let mut rand = seed ^ 0x93da_613a;
        let mut steps = 0u64;
        let mut transitions = 0u32;
        let mut routes = 0u32;
        for round in 0..60 {
            if a.game_over() {
                break;
            }
            let focus = if round % 2 == 0 {
                Some(Position::ORIGIN)
            } else {
                None
            };
            let cfg = LodConfig {
                focus,
                detailed_radius_cells: 2,
            };
            a.configure_lod(cfg).unwrap();
            b.configure_lod(cfg).unwrap();
            transitions += 1;
            let actor = 1 + rng(&mut rand) % 100;
            let p = Position {
                x: (rng(&mut rand) % 32) as i32,
                y: (rng(&mut rand) % 32) as i32,
            };
            let before = a.hash().unwrap();
            let aa = a.request_destination(actor, p);
            let bb = b.request_destination(actor, p);
            assert_eq!(aa, bb);
            if aa.is_ok() {
                routes += 1;
            } else {
                assert_eq!(a.hash().unwrap(), before);
            }
            let (x, _, _) = advance_exact(&mut a, 1, None, 0);
            let (y, _, _) = advance_exact(&mut b, 1, Some(&mut rand), 0);
            assert_eq!(x, y);
            steps += x;
            assert_eq!(a.hash().unwrap(), b.hash().unwrap());
        }
        let raw = b.to_json().unwrap();
        let expected = b.hash().unwrap();
        let mut rejects = 0;
        let mut equivalent = 0;
        for _ in 0..64 {
            let mut corrupted = raw.clone();
            let i = (rng(&mut rand) % corrupted.len() as u64) as usize;
            let bit = 1u8 << (rng(&mut rand) % 8) as u8;
            corrupted[i] ^= bit;
            match WorldV3::from_json(&corrupted) {
                Err(_) => rejects += 1,
                Ok(v) => {
                    // A changed encoding can be semantically equivalent
                    // (e.g. whitespace); accepting an altered state is failure.
                    assert_eq!(v.hash().unwrap(), expected, "corrupt state accepted");
                    equivalent += 1;
                }
            }
        }
        for frac in [1usize, 2, 3, 4, 5, 6, 7] {
            assert!(WorldV3::from_json(&raw[..raw.len() * frac / 8]).is_err());
        }
        results.push(
            json!({"seed":seed,"population":100,"days":b.completed_day(),
            "actor_updates":steps,"lod_config_changes":transitions,"accepted_routes":routes,
            "bit_mutations_rejected":rejects,"semantically_equivalent_encodings":equivalent,
            "truncated_snapshots_rejected":7,"living":b.get_living_entities(),"hash":expected}),
        );
    }
    json!(results)
}
fn long_duration() -> serde_json::Value {
    let mut results = Vec::new();
    for seed in [7, 41, 12345] {
        let mut w = WorldV3::canonical(seed);
        let mut steps = 0u64;
        let mut canonical_boundary_blocked = false;
        while w.completed_day() < originai::ASCENSION_DAY && !w.game_over() {
            let d = (originai::ASCENSION_DAY - w.completed_day()).min(365);
            // Drain requested work. Unresolved early founder canon must not be
            // silently bypassed; label it and retain last completed state.
            let mut p = w.advance(d, 0).unwrap();
            while p.pending_days > 0 {
                match w.advance(0, 1024) {
                    Ok(next) => {
                        steps += u64::from(next.actor_steps);
                        p = next;
                    }
                    Err(V3Error::UnresolvedCanon) => {
                        canonical_boundary_blocked = true;
                        break;
                    }
                    Err(e) => panic!("unexpected failure: {e:?}"),
                }
            }
            verify(&w);
            if canonical_boundary_blocked {
                break;
            }
        }
        results.push(json!({"seed":seed,"requested_horizon_days":originai::ASCENSION_DAY,
            "completed_days":w.completed_day(),"actor_updates":steps,"living_humans":w.get_living_humans(),
            "game_over":w.game_over(),"unresolved_ascension_boundary":canonical_boundary_blocked,
            "hash":w.hash().unwrap(),"save_bytes":verify(&w)}));
    }
    json!(results)
}
fn main() {
    let start = Instant::now();
    let connected = connected_budget_stress();
    let spatial = randomized();
    let long = long_duration();
    let report = json!({"status":"passed","physical_android":false,
        "connected_budget_stress":connected,"randomized_spatial_lod_save_stress":spatial,
        "long_duration_survival":long,"peak_rss_kib":rss("VmHWM:"),
        "elapsed_seconds":start.elapsed().as_secs_f64()});
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}
