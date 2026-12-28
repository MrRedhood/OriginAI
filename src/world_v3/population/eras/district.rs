//! One detailed year branched from an era census. Every resident plans from
//! the same opening stocks. Resolve scarce inputs before publishing any output.
//! This local scenario does not rewrite the steady-state projection.
use super::{Assets, Incarnation, Kind, Projection, Stop, LAST_DAY};
use crate::{mind::Personality, world_v3::mix};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Action {
    Grow,
    Draw,
    Build,
    Tend,
    Rest,
}
const JOBS: [Action; 4] = [Action::Grow, Action::Draw, Action::Build, Action::Tend];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Citizen {
    pub identity: Incarnation,
    pub traits: Personality,
    pub goal: Action,
    pub commitment: u8,
    pub fatigue: u8,
    pub hunger: u8,
    pub thirst: u8,
    pub intended: Action,
    pub performed: Action,
    pub completions: u32,
    failures: [u8; 4],
    key: u64,
}
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stores {
    pub food: u64,
    pub water: u64,
    pub timber: u64,
    pub tools: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Report {
    pub day: u128,
    pub workers: [u64; 4],
    pub meals: u64,
    pub drinks: u64,
    pub stores: Stores,
}
#[derive(Debug, PartialEq, Eq)]
pub struct District {
    start: u128,
    elapsed: u16,
    residents: Vec<Citizen>,
    assets: Assets,
    stores: Stores,
}
fn counts(a: Assets) -> [u64; 4] {
    [a.farms, a.wells, a.workshops, a.trees]
}
impl Projection {
    /// Select contiguous resident slots and a local subset of existing facilities.
    /// Starting provisions are caller-supplied scenario inputs.
    pub fn district(
        &self,
        region: u32,
        first: u64,
        count: u32,
        assets: Assets,
        stores: Stores,
    ) -> Result<District, Stop> {
        if count == 0 || count > 100_000 || first == 0 || self.day() >= LAST_DAY {
            return Err(Stop::Invalid);
        }
        let r = &self.regions[self
            .regions
            .binary_search_by_key(&region, |r| r.id)
            .map_err(|_| Stop::Invalid)?];
        if first > r.people
            || u64::from(count) > r.people - first + 1
            || counts(assets)
                .iter()
                .zip(counts(r.assets))
                .any(|(&n, limit)| n > limit)
        {
            return Err(Stop::Invalid);
        }
        let mut residents = Vec::with_capacity(count as usize);
        for slot in first..first + u64::from(count) {
            let identity = self
                .lookup(region, Kind::Resident, slot)
                .ok_or(Stop::Invalid)?;
            let g = identity.generation;
            let key = mix(self.seed
                ^ mix(slot)
                ^ mix(u64::from(region).rotate_left(32))
                ^ mix(g as u64)
                ^ mix((g >> 64) as u64).rotate_left(11));
            let traits = Personality::seeded(key, (key % 5 + 1) as u32);
            residents.push(Citizen {
                identity,
                traits,
                key,
                goal: Action::Rest,
                commitment: 0,
                fatigue: 0,
                hunger: 0,
                thirst: 0,
                intended: Action::Rest,
                performed: Action::Rest,
                completions: 0,
                failures: [0; 4],
            });
        }
        Ok(District {
            start: self.day(),
            elapsed: 0,
            residents,
            assets,
            stores,
        })
    }
}
impl Citizen {
    fn decide(&self, day: u128, stock: Stores, n: u64, capacity: [u64; 4]) -> Action {
        if self.identity.age_years < 18
            || self.fatigue >= 70
            || self.thirst >= 5
            || self.hunger >= 8
        {
            return Action::Rest;
        }
        let t = &self.traits;
        let preferences = [t.patience, t.cooperation, t.ambition, t.curiosity];
        let pressure = [
            if stock.food < n { 100 } else { 0 } + i32::from(self.hunger) * 20,
            if stock.water < n * 2 { 100 } else { 0 } + i32::from(self.thirst) * 28,
            if stock.tools < n / 4 { 40 } else { 0 },
            if stock.timber < n / 4 { 40 } else { 0 },
        ];
        let mut best = (0, Action::Rest);
        for (i, job) in JOBS.into_iter().enumerate() {
            if capacity[i] == 0 {
                continue;
            }
            let jitter = (mix(self.key ^ mix(day as u64) ^ mix(i as u64)) % 21) as i32;
            let persistence = if self.goal == job && self.commitment > 0 {
                35 + i32::from(t.independence) / 3
            } else {
                0
            };
            let score = i32::from(preferences[i]) + pressure[i] + persistence + jitter
                - 25 * i32::from(self.failures[i]);
            if score > best.0 {
                best = (score, job)
            }
        }
        best.1
    }
}
impl District {
    pub fn residents(&self) -> &[Citizen] {
        &self.residents
    }
    pub fn stores(&self) -> Stores {
        self.stores
    }
    pub fn day(&self) -> u128 {
        self.start + u128::from(self.elapsed)
    }
    pub fn tick(&mut self) -> Result<Report, Stop> {
        self.tick_with_threads(1)
    }
    /// Parallel planning only. All claims settle in the same deterministic order.
    pub fn tick_with_threads(&mut self, threads: usize) -> Result<Report, Stop> {
        if !(1..=8).contains(&threads) {
            return Err(Stop::Invalid);
        }
        if self.elapsed >= 365 || self.day() >= LAST_DAY {
            return Err(Stop::Limit);
        }
        let day = self.day() + 1;
        let n = self.residents.len();
        let s = self.stores;
        let mut capacity = counts(self.assets);
        // Irrigation and timber are reserved exclusively from opening stocks.
        capacity[0] = capacity[0].min(s.water.saturating_sub(n as u64));
        capacity[2] = capacity[2].min(s.timber);
        let mut plans = vec![Action::Rest; n];
        let decide = |src: &[Citizen], dest: &mut [Action]| {
            for (person, plan) in src.iter().zip(dest) {
                *plan = person.decide(day, s, n as u64, capacity)
            }
        };
        if threads == 1 {
            decide(&self.residents, &mut plans)
        } else {
            let size = n.div_ceil(threads);
            std::thread::scope(|scope| {
                for (part, out) in self.residents.chunks(size).zip(plans.chunks_mut(size)) {
                    std::thread::Builder::new()
                        .spawn_scoped(scope, move || decide(part, out))
                        .map_err(|_| Stop::Limit)?;
                }
                Ok::<(), Stop>(())
            })?;
        }
        let mut workers = [0; 4];
        let mut accepted = vec![false; n];
        // Rotate ties so a low slot cannot monopolise a facility.
        let offset = (day % n as u128) as usize;
        for k in 0..n {
            let i = (k + offset) % n;
            let j = plans[i] as usize;
            if j < 4 && workers[j] < capacity[j] {
                accepted[i] = true;
                workers[j] += 1;
            }
        }
        let [farm, well, shop, tree] = workers;
        let bonus = s.tools.min(farm);
        let mut next = Stores {
            food: s.food.checked_add(4 * farm + bonus).ok_or(Stop::Limit)?,
            water: (s.water - farm).checked_add(8 * well).ok_or(Stop::Limit)?,
            timber: (s.timber - shop).checked_add(2 * tree).ok_or(Stop::Limit)?,
            tools: (s.tools - bonus).checked_add(2 * shop).ok_or(Stop::Limit)?,
        };
        let meals = next.food.min(n as u64);
        let drinks = next.water.min(n as u64);
        next.food -= meals;
        next.water -= drinks;
        for k in 0..n {
            let i = (k + offset) % n;
            let c = &mut self.residents[i];
            c.intended = plans[i];
            c.performed = if accepted[i] { plans[i] } else { Action::Rest };
            c.hunger = if (k as u64) < meals {
                0
            } else {
                c.hunger.saturating_add(1)
            };
            c.thirst = if (k as u64) < drinks {
                0
            } else {
                c.thirst.saturating_add(1)
            };
            let j = plans[i] as usize;
            for (idx, penalty) in c.failures.iter_mut().enumerate() {
                if idx == j && !accepted[i] {
                    *penalty = penalty.saturating_add(2).min(10)
                } else {
                    *penalty = penalty.saturating_sub(1)
                }
            }
            if accepted[i] {
                if c.goal != plans[i] || c.commitment == 0 {
                    c.goal = plans[i];
                    c.commitment = 5 + c.traits.patience / 5;
                }
                c.commitment -= 1;
                c.completions += 1;
                c.fatigue += 9;
            } else {
                c.fatigue = c.fatigue.saturating_sub(24);
            }
        }
        self.elapsed += 1;
        self.stores = next;
        Ok(Report {
            day,
            workers,
            meals,
            drinks,
            stores: next,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world_v3::population::Population;
    use std::collections::BTreeMap;
    fn setup(a: Assets, s: Stores) -> District {
        let pop = Population::synthetic(17, 1600, 1).unwrap();
        Projection::from_population(&pop, BTreeMap::from([(1, a)]))
            .unwrap()
            .district(1, 1, 1600, a, s)
            .unwrap()
    }
    #[test]
    fn simultaneous_decisions_and_costs() {
        let a = Assets {
            farms: 800,
            wells: 800,
            workshops: 800,
            trees: 800,
        };
        let s = Stores {
            food: 2000,
            water: 4000,
            timber: 800,
            tools: 800,
        };
        let mut x = setup(a, s);
        let mut y = setup(a, s);
        for _ in 0..32 {
            let before = x.stores();
            let r = x.tick().unwrap();
            assert_eq!(r, y.tick_with_threads(4).unwrap());
            let [f, w, b, t] = r.workers;
            if r.day == 1 {
                assert!(r.workers.iter().all(|&n| n > 0));
            }
            assert_eq!(
                r.stores.food + r.meals,
                before.food + 4 * f + before.tools.min(f)
            );
            assert_eq!(r.stores.water + r.drinks + f, before.water + 8 * w);
            assert_eq!(r.stores.timber + b, before.timber + 2 * t);
            assert_eq!(r.stores.tools + before.tools.min(f), before.tools + 2 * b);
            assert!(x
                .residents
                .iter()
                .filter(|c| c.identity.age_years < 18)
                .all(|c| c.performed == Action::Rest));
        }
        assert_eq!(x, y);
        assert!(x.residents.iter().any(|c| c.completions > 10));
    }
    #[test]
    fn no_double_spending_and_no_same_day_reuse() {
        let a = Assets {
            farms: 1,
            wells: 1,
            workshops: 1,
            trees: 1,
        };
        let mut x = setup(
            a,
            Stores {
                water: 1601,
                ..Stores::default()
            },
        );
        let r = x.tick().unwrap();
        assert_eq!(r.workers[2], 0);
        assert!(r.workers.iter().all(|&n| n <= 1));
        assert_eq!(
            x.residents
                .iter()
                .filter(|c| c.performed != Action::Rest)
                .count() as u64,
            r.workers.iter().sum::<u64>()
        );
    }
}
