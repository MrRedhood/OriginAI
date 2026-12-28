//! cargo run --locked --example independent_scale
//! Compare detailed local planning with the arithmetic limits of the era model.
use originai::world_v3::population::{
    eras::{district::Stores, Assets, Kind, Projection, Stop, LAST_DAY, MAX_ASSETS, MAX_YEARS},
    Population, MAX_PEOPLE,
};
use std::collections::BTreeMap;

fn main() {
    let pop = Population::synthetic(42, MAX_PEOPLE, 7).unwrap();
    let a = Assets {
        farms: MAX_PEOPLE,
        wells: MAX_PEOPLE,
        workshops: MAX_PEOPLE,
        trees: MAX_ASSETS - 3 * MAX_PEOPLE,
    };
    let mut p = Projection::from_population(&pop, BTreeMap::from([(7, a)])).unwrap();
    p.advance_years(MAX_YEARS - 1).unwrap();
    let mut p = Projection::load(&p.save().unwrap()).unwrap();
    let facilities = Assets {
        farms: 40000,
        wells: 24000,
        workshops: 20000,
        trees: 16000,
    };
    let provisions = Stores {
        food: 150000,
        water: 250000,
        timber: 30000,
        tools: 25000,
    };
    let mut active = p
        .district(7, MAX_PEOPLE - 99999, 100000, facilities, provisions)
        .unwrap();
    let mut jobs = [0u64; 4];
    let mut days_together = 0;
    let mut meals = 0;
    let mut drinks = 0;
    for _ in 0..365 {
        let r = active.tick_with_threads(4).unwrap();
        if r.workers.iter().all(|&n| n > 0) {
            days_together += 1;
        }
        for (sum, x) in jobs.iter_mut().zip(r.workers) {
            *sum += x;
        }
        meals += r.meals;
        drinks += r.drinks;
    }
    assert!(days_together > 0);
    assert_eq!(active.day(), LAST_DAY);
    assert_eq!(active.tick(), Err(Stop::Limit));
    println!("Detailed: 100000 residents, 365 ticks, all jobs active on {days_together} days; work counts {jobs:?}; meals {meals}, drinks {drinks}");
    p.advance_years(1).unwrap();
    assert_eq!(p.day(), LAST_DAY);
    assert_eq!(p.advance_years(1), Err(Stop::Limit));
    assert_eq!(p.lookup(7, Kind::Tree, a.trees).unwrap().slot, a.trees);
    let mut direct = Projection::from_population(&pop, BTreeMap::from([(7, a)])).unwrap();
    direct.advance_years(MAX_YEARS).unwrap();
    assert_eq!(direct, p);
    let t = p.totals();
    println!(
        "Projection: years={MAX_YEARS} days={} assets={} people={} renewals={} food={} water={}",
        p.day(),
        t.assets,
        t.people,
        t.replacements,
        t.food_used,
        t.water_used
    );
}
