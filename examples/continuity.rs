//! Run with cargo run --locked --example continuity.
//! The projection locates an epoch. Only the listed detailed days are ticked.
use originai::world_v3::population::{
    eras::{
        district::{District, Stores},
        Assets, Kind, Projection,
    },
    Population, MAX_PEOPLE,
};
use std::collections::BTreeMap;
const TARGET: u128 = 100_000_000_000_000_000_000;
fn scenario(count: u32, years: u64, threads: usize) {
    let w = Population::synthetic(42, MAX_PEOPLE, 7).unwrap();
    let mut p = Projection::from_population(
        &w,
        BTreeMap::from([(
            7,
            Assets {
                farms: MAX_PEOPLE,
                wells: MAX_PEOPLE,
                workshops: MAX_PEOPLE,
                trees: MAX_PEOPLE,
            },
        )]),
    )
    .unwrap();
    p.advance_years(TARGET - u128::from(years / 2)).unwrap();
    let n = u64::from(count);
    let mut d = p
        .district(
            7,
            MAX_PEOPLE - n + 1,
            count,
            Assets {
                farms: n / 2,
                wells: n / 3,
                workshops: n / 4,
                trees: n / 2,
            },
            Stores {
                food: 2 * n,
                water: 3 * n,
                timber: n,
                tools: n,
            },
        )
        .unwrap();
    let mut swaps = 0u64;
    let mut jobs = [0u64; 4];
    let mut missed = [0u64; 2];
    for day in 1..=365 * years {
        let r = d.tick_with_threads(threads).unwrap();
        for (a, b) in jobs.iter_mut().zip(r.workers) {
            *a += b;
        }
        missed[0] += n - r.meals;
        missed[1] += n - r.drinks;
        swaps += u64::from(r.successions);
        if day == years / 2 * 365 {
            assert_eq!(d.day(), TARGET * 365);
            let checkpoint = d.save().unwrap();
            let restored = District::load(&checkpoint).unwrap();
            assert_eq!(restored, d);
            d = restored;
            println!(
                "Year {TARGET}: {count} residents, {} checkpoint bytes",
                checkpoint.len()
            );
        }
    }
    p.advance(years).unwrap();
    assert_eq!(p.day(), d.day());
    for c in d.residents() {
        assert_eq!(
            p.lookup(7, Kind::Resident, c.identity.slot),
            Some(c.identity)
        );
    }
    assert_eq!(swaps, n / 80 * years);
    assert!(jobs.iter().all(|&n| n > 0));
    println!(
        "days={} resident-days={} successions={swaps} work={jobs:?} unmet food/water={missed:?}",
        years * 365,
        n * years * 365
    );
}
fn main() {
    scenario(80, 200, 1);
    scenario(100000, 2, 4);
}
