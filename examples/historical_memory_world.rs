//! Host-only paired memory evidence. Same real spatial11 synthetic habitat
//! fixture as earlier resilience benchmark, with optional explicit record reserve.
//! Rust allocator requested bytes and OS RSS are reported separately.
use originai::world_v3::{InterestV4, Position, Resource, WorldV3};
use serde_json::{json, Value};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    collections::BTreeMap,
    env, fs,
    sync::atomic::{AtomicU64, Ordering},
    time::Instant,
};
struct Metered;
static LIVE: AtomicU64 = AtomicU64::new(0);
static PEAK: AtomicU64 = AtomicU64::new(0);
static ALLOCS: AtomicU64 = AtomicU64::new(0);
static REALLOCS: AtomicU64 = AtomicU64::new(0);
static DEALLOCS: AtomicU64 = AtomicU64::new(0);
static ACCOUNT_ERRORS: AtomicU64 = AtomicU64::new(0);
fn add(n: usize) {
    let n = n as u64;
    let old = LIVE.fetch_add(n, Ordering::Relaxed);
    if let Some(now) = old.checked_add(n) {
        PEAK.fetch_max(now, Ordering::Relaxed);
    } else {
        ACCOUNT_ERRORS.fetch_add(1, Ordering::Relaxed);
    }
}
#[allow(deprecated)] // fetch_update remains compatible with earlier supported Rust toolchains.
fn sub(n: usize) {
    if LIVE
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |old| {
            old.checked_sub(n as u64)
        })
        .is_err()
    {
        ACCOUNT_ERRORS.fetch_add(1, Ordering::Relaxed);
    }
}
// No allocation, locks, logging or panicking operations inside these hooks.
// Requested live Rust allocation sizes, not allocator metadata or native C
// allocations; realloc tracks net requested size, not potential transient copy.
unsafe impl GlobalAlloc for Metered {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
            add(layout.size());
        }
        p
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc_zeroed(layout) };
        if !p.is_null() {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
            add(layout.size());
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        unsafe { System.dealloc(p, layout) };
        DEALLOCS.fetch_add(1, Ordering::Relaxed);
        sub(layout.size());
    }
    unsafe fn realloc(&self, p: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let q = unsafe { System.realloc(p, layout, new_size) };
        if !q.is_null() {
            REALLOCS.fetch_add(1, Ordering::Relaxed);
            if new_size >= layout.size() {
                add(new_size - layout.size());
            } else {
                sub(layout.size() - new_size);
            }
        }
        q
    }
}
#[global_allocator]
static ALLOC: Metered = Metered;
#[derive(Clone, Copy, serde::Serialize)]
struct MemorySample {
    rust_live_requested_bytes: u64,
    rust_peak_requested_bytes: u64,
    rust_alloc_calls: u64,
    rust_realloc_calls: u64,
    rust_dealloc_calls: u64,
    rss_kib: Option<u64>,
    hwm_kib: Option<u64>,
}
fn rss() -> (Option<u64>, Option<u64>) {
    let Ok(s) = fs::read_to_string("/proc/self/status") else {
        return (None, None);
    };
    let get = |key: &str| {
        s.lines()
            .find(|line| line.starts_with(key))
            .and_then(|line| line.split_whitespace().nth(1))
            .and_then(|n| n.parse().ok())
    };
    (get("VmRSS:"), get("VmHWM:"))
}
// Linux process CPU ticks, independent of wall time; field numbers are
// defined by /proc stat (14=user,15=system) after the parenthesized command.
fn cpu_ticks() -> Option<u64> {
    let s = fs::read_to_string("/proc/self/stat").ok()?;
    let rest = s.rsplit_once(')')?.1;
    let mut values = rest.split_whitespace();
    let user: u64 = values.nth(11)?.parse().ok()?;
    let system: u64 = values.next()?.parse().ok()?;
    user.checked_add(system)
}
fn tick_hz() -> Option<u64> {
    let out = std::process::Command::new("getconf")
        .arg("CLK_TCK")
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let hz = std::str::from_utf8(&out.stdout).ok()?.trim().parse().ok()?;
    if hz == 0 {
        None
    } else {
        Some(hz)
    }
}
fn cpu_delta(start: Option<u64>, end: Option<u64>) -> Option<u64> {
    end?.checked_sub(start?)
}
fn cpu_ms(ticks: Option<u64>, hz: Option<u64>) -> Option<f64> {
    Some(ticks? as f64 * 1000. / hz? as f64)
}
fn sample() -> MemorySample {
    let (rss_kib, hwm_kib) = rss();
    MemorySample {
        rust_live_requested_bytes: LIVE.load(Ordering::Relaxed),
        rust_peak_requested_bytes: PEAK.load(Ordering::Relaxed),
        rust_alloc_calls: ALLOCS.load(Ordering::Relaxed),
        rust_realloc_calls: REALLOCS.load(Ordering::Relaxed),
        rust_dealloc_calls: DEALLOCS.load(Ordering::Relaxed),
        rss_kib,
        hwm_kib,
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    if args.len() < 4
        || args[4..]
            .iter()
            .any(|a| !matches!(a.as_str(), "--reserve" | "--save" | "--manual-reclaim"))
    {
        return Err("usage historical_memory_world POPULATION DAYS SEED [--reserve] [--save] [--manual-reclaim]".into());
    }
    let n: usize = args[1].parse()?;
    let days: u32 = args[2].parse()?;
    let seed: u64 = args[3].parse()?;
    let flag = |name: &str| args[4..].iter().any(|v| v == name);
    let reserve = flag("--reserve");
    let do_save = flag("--save");
    let manual = flag("--manual-reclaim");
    let hz = tick_hz();
    let init = Instant::now();
    let mut w = if n == 5 {
        if reserve {
            return Err("canonical cannot opt into synthetic reserve".into());
        }
        WorldV3::canonical_v11(seed)
    } else if reserve {
        WorldV3::synthetic_region_with_record_limit_v11(seed, n, 110_000)
            .map_err(|e| format!("create {e:?}"))?
    } else {
        WorldV3::synthetic_region_v11(seed, n).map_err(|e| format!("create {e:?}"))?
    };
    let mut camps = 0;
    if n != 5 {
        // Same actual grouped local camps and lawful gather/deposit as
        // resilience_dictionary_v11, no automatic founding enabled.
        let mut groups: BTreeMap<Position, Vec<u64>> = BTreeMap::new();
        for e in w.entities() {
            groups.entry(e.position()).or_default().push(e.id());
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
    assert_eq!(w.settlement_autonomy_v11(), Some(false));
    let init_ms = init.elapsed().as_secs_f64() * 1000.;
    let init_memory = sample();
    let simulation_cpu_start = cpu_ticks();
    let started = Instant::now();
    let (mut work, mut actor_steps, mut calls) = (0u64, 0u64, 0u64);
    let mut queued = days;
    let mut error = None;
    loop {
        let p = match w.advance(queued, 4096) {
            Ok(p) => p,
            Err(e) => {
                error = Some(format!("day {} {e:?}", w.completed_day()));
                break;
            }
        };
        queued = 0;
        work += u64::from(p.work_used);
        actor_steps += u64::from(p.actor_steps);
        calls += 1;
        if p.pending_days == 0 {
            break;
        }
        if p.work_used == 0 {
            return Err("stalled".into());
        }
    }
    let simulation_ms = started.elapsed().as_secs_f64() * 1000.;
    let sim_cpu = cpu_delta(simulation_cpu_start, cpu_ticks());
    let sim_memory = sample();
    let hash = w.hash().map_err(|e| format!("hash {e:?}"))?;
    let historical = w.historical_buffer_usage();
    let total = historical.total();
    let mut report = json!({"scenario":"synthetic-shared-habitat-health-spatial11","population_initial":n,"seed":seed,"days_requested":days,
        "completed_day":w.completed_day(),"living":w.get_living_humans(),"total_records":w.population_size(),"camps":camps,
        "reserve_opt_in":reserve,"lifetime_limit":w.record_capacity_v10().lifetime_limit,"ready_births":w.record_capacity_v10().ready_births,
        "settlement_autonomy_enabled":false,"initialization_ms":init_ms,"simulation_ms":simulation_ms,"simulation_cpu_ticks":sim_cpu,"simulation_cpu_ms":cpu_ms(sim_cpu,hz),"cpu_ticks_per_second":hz,
        "initial_memory":init_memory,"simulation_memory":sim_memory,"historical_buffers":historical,"historical_total":total,
        "historical_spare_bytes":total.spare_bytes(),"state_hash":hash,"work":work,"actor_steps":actor_steps,"calls":calls,
        "budget":4096,"workers":1,"physical_device":false,"allocator":"Rust System requested bytes only; native allocations excluded"});
    if let Some(e) = error {
        report["status"] = json!("advance_failed");
        report["error"] = json!(e);
    } else {
        report["status"] = json!("completed");
    }
    if manual {
        let before = sample();
        let cpu_start = cpu_ticks();
        let start = Instant::now();
        let reclaimed = w.reclaim_historical_buffers();
        let reclaim_ms = start.elapsed().as_secs_f64() * 1000.;
        let cpu = cpu_delta(cpu_start, cpu_ticks());
        let after = sample();
        assert_eq!(
            reclaimed.before.total().used_bytes,
            reclaimed.after.total().used_bytes
        );
        assert_eq!(w.hash().unwrap(), hash);
        report["manual_reclaim"] = json!({"before":reclaimed.before,"after":reclaimed.after,
            "before_total":reclaimed.before.total(),"after_total":reclaimed.after.total(),
            "memory_before":before,"memory_after":after,"elapsed_ms":reclaim_ms,"cpu_ticks":cpu,"cpu_ms":cpu_ms(cpu,hz),"hash_unchanged":true});
    }
    if do_save {
        let dir =
            env::temp_dir().join(format!("originai-historical-memory-{}", std::process::id()));
        fs::create_dir(&dir)?;
        struct Cleanup(std::path::PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        let _cleanup = Cleanup(dir.clone());
        let path = dir.join("world.oai12d");
        let save_cpu_start = cpu_ticks();
        let start = Instant::now();
        match w.save_compact_atomic_v11(&path) {
            Ok(m) => {
                report["save_ms"] = json!(start.elapsed().as_secs_f64() * 1000.);
                report["save_cpu_ms"] = json!(cpu_ms(cpu_delta(save_cpu_start, cpu_ticks()), hz));
                report["raw_wire_bytes"] = json!(m.raw_bytes);
                report["compact_bytes"] = json!(m.container_bytes);
                report["after_save_memory"] = json!(sample());
                let load_cpu_start = cpu_ticks();
                let start = Instant::now();
                let restored = WorldV3::load_compact_file_v11(&path)?;
                report["load_ms"] = json!(start.elapsed().as_secs_f64() * 1000.);
                report["load_cpu_ms"] = json!(cpu_ms(cpu_delta(load_cpu_start, cpu_ticks()), hz));
                report["both_worlds_memory"] = json!(sample());
                assert_eq!(restored.hash().unwrap(), hash);
                report["restored_historical_buffers"] = json!(restored.historical_buffer_usage());
                report["save_load_hash_equal"] = json!(true);
                drop(restored);
                report["after_drop_restored_memory"] = json!(sample());
            }
            Err(e) => {
                report["save_load_hash_equal"] = json!(false);
                report["save_error"] = json!(e.to_string());
            }
        }
    } else {
        report["save_load_hash_equal"] = Value::Null;
    }
    report["allocator_account_errors"] = json!(ACCOUNT_ERRORS.load(Ordering::Relaxed));
    assert_eq!(ACCOUNT_ERRORS.load(Ordering::Relaxed), 0);
    println!("{}", report);
    Ok(())
}
