//! Run with cargo run --locked --release --example population_scale
//! Each run represents one synthetic population, with aggregate daily demand.
//! No spatial AI updates. Peak RSS, if available, is for the entire process.
use originai::world_v3::population::{Archive, Population, PopulationError, Stock, MAX_PEOPLE};
use std::{
    fs,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

const DAYS: u32 = 3650;
const SAMPLES: u64 = 1_000_000;
const REGIONS: u32 = 1024;
const BIRTHS: u64 = 1_000_000;
const DEATHS: u64 = 250_000;

fn file_bytes(path: &std::path::Path) -> u64 {
    if path.is_file() {
        return path.metadata().unwrap().len();
    }
    fs::read_dir(path)
        .unwrap()
        .map(|e| file_bytes(&e.unwrap().path()))
        .sum()
}

fn fragmentation() {
    let mut w = Population::synthetic(23, 125_000_000_000_000, 0).unwrap();
    for i in 1..65536 {
        w.births(i, 1).unwrap();
    }
    let before = w.save().unwrap();
    assert_eq!(w.births(65536, 1), Err(PopulationError::Capacity));
    assert_eq!(w.migrate(10, 20, 3), Err(PopulationError::Capacity));
    assert_eq!(w.save().unwrap(), before);
    let mut restored = Population::load(&before).unwrap();
    assert_eq!(restored.advance(1).unwrap().len(), 65536);
    assert_eq!(restored.census().living, 125_000_000_065_535);
    println!(
        "fragmentation: {} runs, {} bytes; excess splits rejected atomically",
        restored.run_count(),
        before.len()
    );
}
fn simulate(n: u64) {
    let started = Instant::now();
    let dir = std::env::temp_dir().join(format!(
        "originai-scale-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    let mut a = Archive::new(Population::synthetic(n ^ 17, n, 0).unwrap(), &dir).unwrap();
    let mut counts = Vec::new();
    for region in 0..REGIONS {
        let start = n * u64::from(region) / u64::from(REGIONS);
        let end = n * u64::from(region + 1) / u64::from(REGIONS);
        if region > 0 {
            a.migrate(start + 1, end, region).unwrap();
        }
        let count = end - start;
        counts.push(count);
        a.supply(
            region,
            Stock {
                food: count * u64::from(DAYS),
                water: count * u64::from(DAYS - 1),
            },
        )
        .unwrap();
    }
    let ids: Vec<_> = (0..128).map(|i| 1 + (n - 1) * i / 127).collect();
    for &id in &ids {
        let mut record = a.profile(id).unwrap().record;
        record.name = format!("Resident {id}");
        record.occupation = "Orchard keeper".into();
        record.memories.push("Planted a tree".into());
        a.edit(id, record).unwrap();
    }
    let initial = a.checkpoint().unwrap();
    let tick = Instant::now();
    for _ in 1..DAYS {
        assert!(a.advance(1).unwrap().is_empty());
    }
    let deficits = a.advance(1).unwrap();
    let elapsed = tick.elapsed();
    assert_eq!(deficits.len(), REGIONS as usize);
    for (i, &count) in counts.iter().enumerate() {
        assert_eq!(deficits[&(i as u32)], [0, u128::from(count)]);
        assert_eq!(a.world().stock(i as u32), Stock::default());
    }
    let mut replay = Archive::restore(&initial, &dir).unwrap();
    assert_eq!(replay.advance(DAYS).unwrap(), deficits);
    assert_eq!(a.checkpoint().unwrap(), replay.checkpoint().unwrap());
    let lookup = Instant::now();
    let mut seed = n;
    for _ in 0..SAMPLES {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let id = 1 + seed % n;
        let profile = a.world().profile(id).unwrap();
        assert_eq!(profile.id, id);
        assert_eq!(u64::from(profile.region), (id * u64::from(REGIONS) - 1) / n);
        assert_eq!(
            profile.age_days,
            (i64::from(DAYS) - profile.born_day) as u64
        );
        std::hint::black_box(profile);
    }
    let reads = lookup.elapsed();
    a.deaths(1, DEATHS).unwrap();
    let births = BIRTHS.min(MAX_PEOPLE - n);
    if births > 0 {
        assert_eq!(a.births(0, births).unwrap(), n + 1);
    }
    let bytes = a.checkpoint().unwrap();
    fs::write(dir.join("world.opa"), &bytes).unwrap();
    drop(a);
    let restored = Archive::restore(&fs::read(dir.join("world.opa")).unwrap(), &dir).unwrap();
    assert_eq!(restored.world().census().living, n + births - DEATHS);
    assert_eq!(restored.world().census().deceased, DEATHS);
    assert_eq!(restored.world().issued(), n + births);
    assert_eq!(restored.profile(1).unwrap().died_day, Some(u64::from(DAYS)));
    if births > 0 {
        assert_eq!(restored.profile(n + births).unwrap().age_days, 0);
    }
    for id in ids {
        let p = restored.profile(id).unwrap();
        assert_eq!(p.record.name, format!("Resident {id}"));
        assert_eq!(p.record.occupation, "Orchard keeper");
        assert_eq!(p.record.memories, ["Planted a tree"]);
    }
    let disk = file_bytes(&dir);
    println!("initial={n} living={} runs={} daily_ms={} profile_ms={} checkpoint_bytes={} archive_bytes={disk} total_ms={}",restored.world().census().living,restored.world().run_count(),elapsed.as_millis(),reads.as_millis(),bytes.len(),started.elapsed().as_millis());
    fs::remove_dir_all(dir).unwrap();
}
fn main() {
    fragmentation();
    assert!(Population::synthetic(1, MAX_PEOPLE + 1, 0).is_err());
    let mut edge = Population::synthetic(1, MAX_PEOPLE - 1, 0).unwrap();
    assert_eq!(edge.births(0, 1), Ok(MAX_PEOPLE));
    assert_eq!(edge.births(0, 1), Err(PopulationError::Capacity));
    for n in [
        100_000_000_000_001,
        125_000_000_000_000,
        250_000_000_000_000,
        10_000_000_000_000_001,
        MAX_PEOPLE,
    ] {
        simulate(n)
    }
    if let Ok(status) = fs::read_to_string("/proc/self/status") {
        if let Some(line) = status.lines().find(|l| l.starts_with("VmHWM:")) {
            println!("{line}");
        }
    }
}
