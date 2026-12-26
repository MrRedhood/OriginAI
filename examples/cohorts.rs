//! Linux benchmark for independent five-person simulation regions. No inter-world edges.
use originai::{mind::MEMORY_LIMIT, Scenario, World};
use std::{fs, time::Instant};

fn kib(key: &str) -> usize {
    let status = fs::read_to_string("/proc/self/status").expect("Linux procfs");
    status
        .lines()
        .find_map(|line| line.strip_prefix(key))
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap()
}
fn main() {
    let population: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let days: u32 = std::env::args().nth(2).unwrap().parse().unwrap();
    assert!(matches!(population, 5 | 100 | 1000 | 10000) && (1..=1000).contains(&days));
    let mut worlds: Vec<_> = (0..population / 5)
        .map(|i| World::autonomous(i as u64, Scenario::FiveFounders))
        .collect();
    for w in &mut worlds {
        w.advance(120).unwrap();
    }
    let warm = kib("VmRSS:");
    let start = Instant::now();
    for _ in 0..days {
        for w in &mut worlds {
            w.step().unwrap();
        }
    }
    let elapsed = start.elapsed().as_nanos();
    let end = kib("VmRSS:");
    let peak = kib("VmHWM:");
    let mut memories = 0;
    for w in &worlds {
        assert_eq!((w.living(), w.day()), (5, 120 + days));
        for m in &w.society().unwrap().minds {
            assert!(m.history.entries.len() <= MEMORY_LIMIT && m.links.len() <= 4);
            memories += m.history.entries.len();
        }
    }
    println!(
        "{}",
        serde_json::json!({"npcs":population,"independent_worlds":worlds.len(),
        "days":days,"elapsed_ns":elapsed,"peak_rss_kib":peak,"warm_rss_kib":warm,"end_rss_kib":end,"memories":memories})
    );
}
