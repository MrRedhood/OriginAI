//! cargo run --locked --example era_scale
//! Steady-state scenarios. Outputs represent analytical turnover, not spatial ticks.
use originai::world_v3::population::{
    eras::{Assets, Kind, Projection, Stop},
    Population, MAX_DAY, MAX_PEOPLE,
};
use std::collections::BTreeMap;
fn simulate(n: u64, years: u64) {
    let mut w = Population::synthetic(81, n, 0).unwrap();
    let mut assets = BTreeMap::new();
    let mut count = 0;
    for i in 0..1024u32 {
        let start = n * u64::from(i) / 1024;
        let end = n * (u64::from(i) + 1) / 1024;
        if i != 0 {
            w.migrate(start + 1, end, i).unwrap();
        }
        let people = end - start;
        let a = Assets {
            farms: people.div_ceil(4),
            wells: people.div_ceil(8),
            workshops: people.div_ceil(8),
            trees: people,
        };
        count += a.farms + a.wells + a.workshops + a.trees;
        assets.insert(i, a);
    }
    let mut direct = Projection::from_population(&w, assets.clone()).unwrap();
    let mut steps = Projection::from_population(&w, assets.clone()).unwrap();
    direct.advance(years).unwrap();
    for _ in 0..1000 {
        steps.advance(years / 1000).unwrap();
    }
    let bytes = steps.save().unwrap();
    assert_eq!(direct, Projection::load(&bytes).unwrap());
    assert_eq!(direct.day(), u128::from(years) * 365);
    let totals = direct.totals();
    assert_eq!(totals.people, n);
    assert_eq!(totals.assets, count);
    assert_eq!(totals.births, u128::from(n) * u128::from(years / 80));
    assert_eq!(totals.births, totals.deaths);
    assert_eq!(
        totals.food_used.as_u128().unwrap(),
        u128::from(n) * u128::from(years) * 365
    );
    for id in 0..1024 {
        let tree = direct.lookup(id, Kind::Tree, assets[&id].trees).unwrap();
        assert!(tree.age_years < 120 && tree.generation >= u128::from(years) / 120);
    }
    assets.get_mut(&1023).unwrap().wells = 0;
    let mut broken = Projection::from_population(&w, assets).unwrap();
    assert_eq!(broken.advance(years), Err(Stop::Water(1023)));
    assert_eq!(broken.day(), 0);
    let d = w.advance_days(years * 365).unwrap();
    assert_eq!(
        d.values().map(|s| s[0]).sum::<u128>(),
        totals.food_used.as_u128().unwrap()
    );
    let mut w = Population::load(&w.save().unwrap()).unwrap();
    w.deaths(n, n).unwrap();
    assert_eq!(w.profile(n).unwrap().died_day, Some(years * 365));
    w.advance_days(MAX_DAY - w.day()).unwrap();
    assert!(w.advance_days(1).is_err());
    println!(
        "years={years} regions=1024 checkpoint={} {totals:?}",
        bytes.len()
    );
}
fn main() {
    simulate(10_000_000_000_000_001, 2_000_000_000);
    simulate(12_000_000_000_000_000, 5_000_000_000);
    simulate(MAX_PEOPLE, 10_000_000_000);
}
