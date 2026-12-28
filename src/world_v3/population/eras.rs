//! Long-horizon, steady-state projection of a census. A slot is a place in a
//! cohort, never a permanent person. The model assumes balanced births/deaths,
//! staggered age classes and constant annual yields. It stops at a shortage.
//! It does not advance the source archive or carry personal memories forward.
use super::{Population, MAX_BYTES, MAX_DAY, MAX_PEOPLE, MAX_RUNS};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub mod district;
pub const MAX_ASSETS: u64 = 10_000_000_000_000_000_000;
pub const MAX_YEARS: u128 = 1_000_000_000_000_000_000_000;
pub const LAST_DAY: u128 = MAX_YEARS * 365;
/// Exact person-day demand. Product of elapsed days and population can exceed u128.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Demand {
    pub high: u128,
    pub low: u64,
}
impl Demand {
    const BASE: u128 = 1_000_000_000_000_000_000;
    fn new(people: u64, days: u128) -> Self {
        let n = u128::from(people);
        let tail = n * (days % Self::BASE);
        Self {
            high: n * (days / Self::BASE) + tail / Self::BASE,
            low: (tail % Self::BASE) as u64,
        }
    }
    pub fn as_u128(self) -> Option<u128> {
        self.high
            .checked_mul(Self::BASE)?
            .checked_add(self.low.into())
    }
}
impl std::fmt::Display for Demand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.high == 0 {
            write!(f, "{}", self.low)
        } else {
            write!(f, "{}{:018}", self.high, self.low)
        }
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Assets {
    pub farms: u64,
    pub wells: u64,
    pub workshops: u64,
    pub trees: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Resident,
    Farm,
    Well,
    Workshop,
    Tree,
}
const ASSETS: [Kind; 4] = [Kind::Farm, Kind::Well, Kind::Workshop, Kind::Tree];
impl Kind {
    fn life(self) -> u64 {
        match self {
            Self::Resident => 80,
            Self::Farm => 40,
            Self::Well => 50,
            Self::Workshop => 30,
            Self::Tree => 120,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Incarnation {
    pub region: u32,
    pub kind: Kind,
    pub slot: u64,
    pub generation: u128,
    pub age_years: u64,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Stop {
    Invalid,
    Limit,
    Food(u32),
    Water(u32),
    Maintenance(u32),
    Corrupt,
}
#[derive(Default, Debug, PartialEq, Eq)]
pub struct Totals {
    pub people: u64,
    pub assets: u64,
    pub births: u128,
    pub deaths: u128,
    pub replacements: u128,
    pub food_used: Demand,
    pub water_used: Demand,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Region {
    id: u32,
    people: u64,
    assets: Assets,
    food: u64,
    water: u64,
}
impl Region {
    fn count(&self, k: Kind) -> u64 {
        match k {
            Kind::Resident => self.people,
            Kind::Farm => self.assets.farms,
            Kind::Well => self.assets.wells,
            Kind::Workshop => self.assets.workshops,
            Kind::Tree => self.assets.trees,
        }
    }
    // Slot i starts aged i mod lifespan. Count all renewals, including the
    // incomplete tail of an age distribution, without enumerating individual slots.
    fn renewals(&self, k: Kind, years: u128) -> u128 {
        let n = self.count(k);
        let life = k.life();
        let r = (years % u128::from(life)) as u64;
        // Even the shortest asset life (30 years) keeps all renewals below u128::MAX.
        u128::from(n) * (years / u128::from(life))
            + u128::from(n / life) * u128::from(r)
            + u128::from((n % life + r).saturating_sub(life))
    }
    fn support(&self, years: u128) -> Result<(), Stop> {
        if years == 0 {
            return Ok(());
        }
        let a = self.assets;
        // Compare reserve duration to avoid overflowing demand on failing regions.
        let exhausted = |capacity: u128, stock: u64| {
            let deficit = u128::from(self.people).saturating_sub(capacity);
            deficit != 0 && years > u128::from(stock) / (365 * deficit)
        };
        if exhausted(u128::from(a.farms) * 4, self.food) {
            return Err(Stop::Food(self.id));
        }
        if exhausted(u128::from(a.wells) * 8, self.water) {
            return Err(Stop::Water(self.id));
        }
        // Trees reseed naturally. Only constructed assets consume workshop labour.
        let demand: u64 = [Kind::Farm, Kind::Well, Kind::Workshop]
            .into_iter()
            .map(|k| self.count(k).div_ceil(k.life()))
            .sum();
        if demand
            > a.workshops
                .saturating_mul(16)
                .min(self.people)
                .min(a.trees / 4)
        {
            return Err(Stop::Maintenance(self.id));
        }
        Ok(())
    }
}
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Projection {
    seed: u64,
    start_day: u64,
    years: u128,
    regions: Vec<Region>,
}
impl Projection {
    pub fn from_population(
        w: &Population,
        mut assets: BTreeMap<u32, Assets>,
    ) -> Result<Self, Stop> {
        let mut regions = Vec::new();
        for (id, people) in w.census().regions {
            let stock = w.stock(id);
            regions.push(Region {
                id,
                people,
                assets: assets.remove(&id).ok_or(Stop::Invalid)?,
                food: stock.food,
                water: stock.water,
            });
        }
        if !assets.is_empty() {
            return Err(Stop::Invalid);
        }
        let p = Self {
            start_day: w.day(),
            seed: w.seed,
            years: 0,
            regions,
        };
        p.validate()?;
        Ok(p)
    }
    fn validate(&self) -> Result<(), Stop> {
        if self.start_day > MAX_DAY
            || self.years > (LAST_DAY - u128::from(self.start_day)) / 365
            || self.regions.is_empty()
            || self.regions.len() > MAX_RUNS
            || self.regions.windows(2).any(|p| p[0].id >= p[1].id)
        {
            return Err(Stop::Invalid);
        }
        let mut people = 0u128;
        let mut assets = 0u128;
        for r in &self.regions {
            if r.people == 0 {
                return Err(Stop::Invalid);
            }
            people += u128::from(r.people);
            for k in ASSETS {
                assets += u128::from(r.count(k))
            }
            if people > u128::from(MAX_PEOPLE) || assets > u128::from(MAX_ASSETS) {
                return Err(Stop::Limit);
            }
            r.support(self.years)?;
        }
        Ok(())
    }
    pub fn day(&self) -> u128 {
        u128::from(self.start_day) + self.years * 365
    }
    pub fn advance(&mut self, years: u64) -> Result<(), Stop> {
        self.advance_years(years.into())
    }
    pub fn advance_years(&mut self, years: u128) -> Result<(), Stop> {
        if years > (LAST_DAY - self.day()) / 365 {
            return Err(Stop::Limit);
        }
        let next = self.years + years;
        for r in &self.regions {
            r.support(next)?;
        }
        self.years = next;
        Ok(())
    }
    pub fn lookup(&self, region: u32, kind: Kind, slot: u64) -> Option<Incarnation> {
        let r = &self.regions[self.regions.binary_search_by_key(&region, |r| r.id).ok()?];
        if slot == 0 || slot > r.count(kind) {
            return None;
        }
        let age = u128::from((slot - 1) % kind.life()) + self.years;
        Some(Incarnation {
            region,
            kind,
            slot,
            generation: age / u128::from(kind.life()),
            age_years: (age % u128::from(kind.life())) as u64,
        })
    }
    pub fn totals(&self) -> Totals {
        let mut t = Totals::default();
        for r in &self.regions {
            t.people += r.people;
            t.births += r.renewals(Kind::Resident, self.years);
            for k in ASSETS {
                t.assets += r.count(k);
                t.replacements += r.renewals(k, self.years);
            }
        }
        t.deaths = t.births;
        t.food_used = Demand::new(t.people, 365 * self.years);
        t.water_used = t.food_used;
        t
    }
    pub fn save(&self) -> Result<Vec<u8>, Stop> {
        let mut bytes = b"OEP2".to_vec();
        bytes.extend(serde_json::to_vec(self).map_err(|_| Stop::Corrupt)?);
        let digest = Sha256::digest(&bytes);
        bytes.extend(digest);
        if bytes.len() > MAX_BYTES {
            return Err(Stop::Limit);
        }
        Ok(bytes)
    }
    pub fn load(bytes: &[u8]) -> Result<Self, Stop> {
        if bytes.len() < 36
            || bytes.len() > MAX_BYTES
            || !(bytes.starts_with(b"OEP1") || bytes.starts_with(b"OEP2"))
        {
            return Err(Stop::Corrupt);
        }
        let (body, sum) = bytes.split_at(bytes.len() - 32);
        if &Sha256::digest(body)[..] != sum {
            return Err(Stop::Corrupt);
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Saved {
            #[serde(default)]
            seed: u64,
            start_day: u64,
            years: u128,
            regions: Vec<Region>,
        }
        let Saved {
            seed,
            start_day,
            years,
            regions,
        } = serde_json::from_slice(&body[4..]).map_err(|_| Stop::Corrupt)?;
        let p = Self {
            seed,
            start_day,
            years,
            regions,
        };
        p.validate()?;
        Ok(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world_v3::population::Stock;
    fn fixture() -> (Population, Assets) {
        (
            Population::synthetic(5, 800, 1).unwrap(),
            Assets {
                farms: 200,
                wells: 100,
                workshops: 100,
                trees: 400,
            },
        )
    }
    #[test]
    fn resource_failures_are_atomic() {
        let (mut w, mut a) = fixture();
        w.supply(
            1,
            Stock {
                food: 1460,
                water: 0,
            },
        )
        .unwrap();
        a.farms -= 1;
        let mut p = Projection::from_population(&w, BTreeMap::from([(1, a)])).unwrap();
        p.advance(1).unwrap();
        let snapshot = p.save().unwrap();
        assert_eq!(p.advance(1), Err(Stop::Food(1)));
        assert_eq!(p.save().unwrap(), snapshot);
        a.farms += 1;
        a.wells -= 1;
        let mut p = Projection::from_population(&w, BTreeMap::from([(1, a)])).unwrap();
        assert_eq!(p.advance(1), Err(Stop::Water(1)));
        a.wells += 1;
        a.workshops = 0;
        let mut p = Projection::from_population(&w, BTreeMap::from([(1, a)])).unwrap();
        assert_eq!(p.advance(1), Err(Stop::Maintenance(1)));
        a.trees = u64::MAX;
        assert_eq!(
            Projection::from_population(&w, BTreeMap::from([(1, a)])),
            Err(Stop::Limit)
        );
    }
    #[test]
    fn closed_form_matches_individual_turnover() {
        let (w, a) = fixture();
        let mut p = Projection::from_population(&w, BTreeMap::from([(1, a)])).unwrap();
        for years in [1, 39, 40, 41, 79, 80, 81, 121, 369] {
            p.advance_years(years - p.years).unwrap();
            for k in ASSETS.into_iter().chain([Kind::Resident]) {
                let r = &p.regions[0];
                let count: u128 = (1..=r.count(k))
                    .map(|i| p.lookup(1, k, i).unwrap().generation)
                    .sum();
                assert_eq!(count, r.renewals(k, years));
            }
        }
    }
    #[test]
    fn billion_year_resume() {
        let (w, a) = fixture();
        let mut p = Projection::from_population(&w, BTreeMap::from([(1, a)])).unwrap();
        p.advance(5_000_000_000).unwrap();
        let mut data = p.save().unwrap();
        let mut b = Projection::load(&data).unwrap();
        data[6] ^= 1;
        assert_eq!(Projection::load(&data), Err(Stop::Corrupt));
        b.advance(5_000_000_000).unwrap();
        assert_eq!(b.day(), 3_650_000_000_000);
        assert_eq!(
            b.lookup(1, Kind::Resident, 1).unwrap().generation,
            125_000_000
        );
        assert_eq!(b.advance_years(u128::MAX), Err(Stop::Limit));
    }
}

#[cfg(test)]
mod extremes {
    use super::*;
    #[test]
    fn horizon_and_asset_ceiling() {
        let w = Population::synthetic(8, MAX_PEOPLE, 0).unwrap();
        let mut a = Assets {
            farms: MAX_PEOPLE,
            wells: MAX_PEOPLE,
            workshops: MAX_PEOPLE,
            trees: MAX_ASSETS - 3 * MAX_PEOPLE,
        };
        let mut p = Projection::from_population(&w, BTreeMap::from([(0, a)])).unwrap();
        a.trees += 1;
        assert_eq!(
            Projection::from_population(&w, BTreeMap::from([(0, a)])),
            Err(Stop::Limit)
        );
        p.advance_years(MAX_YEARS).unwrap();
        let totals = p.totals();
        assert_eq!(totals.assets, MAX_ASSETS);
        assert_eq!(
            totals.food_used.to_string(),
            format!("584{}", "0".repeat(37))
        );
        assert!(totals.food_used.as_u128().is_none());
        assert_eq!(p.day(), LAST_DAY);
        let bytes = p.save().unwrap();
        assert_eq!(p.advance_years(1), Err(Stop::Limit));
        assert_eq!(p, Projection::load(&bytes).unwrap());
    }
}
