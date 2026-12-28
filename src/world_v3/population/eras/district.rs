//! A continuous district branched from an era census. Every resident plans from
//! the same opening stocks. Resolve scarce inputs before publishing any output.
//! This local scenario does not rewrite the steady-state projection.
pub mod careers;
pub mod linked;
pub mod magic;
use super::{Assets, Incarnation, Kind, Projection, Stop, LAST_DAY};
use crate::{mind::Personality, world_v3::mix};
use careers::{Phase, Workforce};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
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
    /// Lifetime days successfully spent in each job, in JOBS order.
    pub experience: [u16; 4],
    failures: [u8; 4],
    key: u64,
}
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stores {
    pub food: u64,
    pub water: u64,
    pub timber: u64,
    pub tools: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Report {
    pub spells: magic::Effects,
    pub day: u128,
    pub workers: [u64; 4],
    pub professional_shifts: u64,
    pub care_visits: u64,
    /// Residents who reached the model lifespan and were succeeded after work.
    pub successions: u32,
    /// Excess over local storage, available to transfer elsewhere.
    pub surplus: Stores,
    pub meals: u64,
    pub drinks: u64,
    pub stores: Stores,
}
#[derive(Debug, PartialEq, Eq)]
pub struct District {
    workforce: Workforce,
    start: u128,
    seed: u64,
    base_year: u128,
    elapsed: u128,
    residents: Vec<Citizen>,
    assets: Assets,
    online: Assets,
    stores: Stores,
}
fn counts(a: Assets) -> [u64; 4] {
    [a.farms, a.wells, a.workshops, a.trees]
}
fn within(a: Assets, limit: Assets) -> bool {
    counts(a)
        .into_iter()
        .zip(counts(limit))
        .all(|(n, m)| n <= m)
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
            residents.push(Citizen::new(self.seed, identity));
        }
        Ok(District {
            workforce: Workforce::default(),
            start: self.day(),
            seed: self.seed,
            base_year: self.years,
            elapsed: 0,
            residents,
            assets,
            online: assets,
            stores,
        })
    }
}
impl Citizen {
    fn new(seed: u64, identity: Incarnation) -> Self {
        let g = identity.generation;
        let key = mix(seed
            ^ mix(identity.slot)
            ^ mix(u64::from(identity.region).rotate_left(32))
            ^ mix(g as u64).rotate_left(31)
            ^ mix((g >> 64) as u64).rotate_left(11));
        let traits = Personality::seeded(key, (key % 5 + 1) as u32);
        Self {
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
            experience: [0; 4],
            failures: [0; 4],
        }
    }

    fn decide(&self, day: u128, stock: Stores, n: u64, capacity: [u64; 4]) -> Action {
        if self.identity.age_years < 18 || self.fatigue >= 70 {
            return Action::Rest;
        }
        // Avoid a permanent starvation lock after a service outage. Only urgent
        // survival work is available until the person recovers.
        if self.thirst >= 5 {
            return if capacity[1] > 0 {
                Action::Draw
            } else {
                Action::Rest
            };
        }
        if self.hunger >= 8 {
            return if capacity[0] > 0 {
                Action::Grow
            } else if capacity[1] > 0 {
                Action::Draw
            } else {
                Action::Rest
            };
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
            let jitter = (mix(self.key
                ^ mix(day as u64)
                ^ mix((day >> 64) as u64).rotate_left(29)
                ^ mix(i as u64))
                % 21) as i32;
            let persistence = if self.goal == job && self.commitment > 0 {
                35 + i32::from(t.independence) / 3
            } else {
                0
            };
            // Skill builds confidence. Urgency and failed attempts can override habit.
            let skill = i32::from(self.experience[i].min(480) / 16);
            let score = i32::from(preferences[i]) + skill + pressure[i] + persistence + jitter
                - 25 * i32::from(self.failures[i]);
            if score > best.0 {
                best = (score, job)
            }
        }
        best.1
    }
}
impl District {
    pub fn facilities(&self) -> (Assets, Assets) {
        (self.assets, self.online)
    }
    /// Adjust usable facilities without destroying installed capacity.
    pub fn set_online(&mut self, online: Assets) -> Result<(), Stop> {
        if !within(online, self.assets) {
            return Err(Stop::Invalid);
        }
        self.online = online;
        Ok(())
    }
    /// One delivery between distinct regions of the same seed and completed day.
    /// Both balances are checked before either changes.
    pub fn deliver(&mut self, to: &mut Self, amount: Stores) -> Result<(), Stop> {
        if self.seed != to.seed
            || self.day() != to.day()
            || self.residents[0].identity.region == to.residents[0].identity.region
            || amount == Stores::default()
        {
            return Err(Stop::Invalid);
        }
        let mut source = self.stores;
        let mut dest = to.stores;
        for (from, into, n) in [
            (&mut source.food, &mut dest.food, amount.food),
            (&mut source.water, &mut dest.water, amount.water),
            (&mut source.timber, &mut dest.timber, amount.timber),
            (&mut source.tools, &mut dest.tools, amount.tools),
        ] {
            *from = from.checked_sub(n).ok_or(Stop::Invalid)?;
            *into = into.checked_add(n).ok_or(Stop::Limit)?;
        }
        self.stores = source;
        to.stores = dest;
        Ok(())
    }
    pub fn residents(&self) -> &[Citizen] {
        &self.residents
    }
    pub fn stores(&self) -> Stores {
        self.stores
    }
    pub fn day(&self) -> u128 {
        self.start + self.elapsed
    }
    pub fn tick(&mut self) -> Result<Report, Stop> {
        self.tick_with_threads(1)
    }
    /// Parallel planning only. All claims settle in the same deterministic order.
    pub fn tick_with_threads(&mut self, threads: usize) -> Result<Report, Stop> {
        if !(1..=8).contains(&threads) {
            return Err(Stop::Invalid);
        }
        if self.day() >= LAST_DAY {
            return Err(Stop::Limit);
        }
        let day = self.day() + 1;
        let n = self.residents.len();
        let s = self.stores;
        let mut capacity = counts(self.online);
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
        let (professional_shifts, mut care) = self.workforce.plan(&self.residents, day, &mut plans);
        let mut care_visits = 0;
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
        let mut staff = magic::Shifts::default();
        for job in self.workforce.contracts.values() {
            let post = &self.workforce.posts[job.post as usize];
            if post.open && job.phase == Phase::Working {
                if (664..=717).contains(&post.profession) {
                    let index = usize::from(post.profession - 664);
                    staff.casters[index / 27][index % 27] += 1;
                } else if (567..=579).contains(&post.profession) {
                    staff.scientists += 1
                }
            }
        }
        let patients = self
            .residents
            .iter()
            .enumerate()
            .filter(|(i, c)| c.fatigue >= 46 && accepted[*i])
            .count() as u64;
        let technology = self.workforce.magic.technology;
        let spells = self.workforce.magic.advance(
            day,
            staff,
            workers,
            (s.water - farm).saturating_sub(n as u64),
            patients.saturating_sub(care),
        );
        care += spells.healing;
        // Consume before exporting overflow. No u64 wrapping even after very long runs.
        let settle = |stock: u64, gain: u64, wanted: u64| {
            let total = u128::from(stock) + u128::from(gain);
            let used = total.min(u128::from(wanted));
            let remaining = total - used;
            let exported = remaining.saturating_sub(u128::from(u64::MAX));
            ((remaining - exported) as u64, used as u64, exported as u64)
        };
        let (food, meals, extra_food) = settle(
            s.food,
            (4 + u64::from(technology >= 48)) * farm + bonus + spells.food,
            n as u64,
        );
        let (water, drinks, extra_water) = settle(
            s.water - farm - spells.brewed,
            (8 + u64::from(technology >= 24)) * well + spells.water,
            n as u64,
        );
        let (timber, _, extra_timber) = settle(s.timber - shop, 2 * tree + spells.timber, 0);
        let (tools, _, extra_tools) = settle(
            s.tools - bonus,
            (2 + u64::from(technology >= 80)) * shop + spells.tools,
            0,
        );
        let next = Stores {
            food,
            water,
            timber,
            tools,
        };
        let surplus = Stores {
            food: extra_food,
            water: extra_water,
            timber: extra_timber,
            tools: extra_tools,
        };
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
            let phase = self.workforce.contracts.get(&i).map(|job| job.phase);
            if matches!(phase, Some(Phase::Working)) {
                c.fatigue += 8;
            } else if matches!(phase, Some(Phase::Outbound | Phase::Returning)) {
                c.fatigue = (c.fatigue + 2).min(78);
            } else if accepted[i] {
                if c.goal != plans[i] || c.commitment == 0 {
                    c.goal = plans[i];
                    c.commitment = 5 + c.traits.patience / 5;
                }
                c.commitment -= 1;
                c.completions += 1;
                c.experience[j] += 1;
                c.fatigue += 9;
            } else {
                c.fatigue = c.fatigue.saturating_sub(24);
            }
            if care > 0 && c.fatigue >= 55 && phase != Some(Phase::Working) {
                c.fatigue -= 8;
                care -= 1;
                care_visits += 1;
            }
        }
        self.elapsed += 1;
        let mut successions = 0;
        if self.elapsed.is_multiple_of(365) {
            for (i, c) in self.residents.iter_mut().enumerate() {
                c.identity.age_years += 1;
                if c.identity.age_years == Kind::Resident.life() {
                    let mut identity = c.identity;
                    identity.age_years = 0;
                    identity.generation += 1;
                    *c = Citizen::new(self.seed, identity);
                    self.workforce.contracts.remove(&i);
                    successions += 1;
                }
            }
        }
        self.stores = next;
        Ok(Report {
            spells,
            professional_shifts,
            care_visits,
            day,
            successions,
            surplus,
            workers,
            meals,
            drinks,
            stores: next,
        })
    }
}

// Identity, personality and age are deterministic. Store only changing personal
// state, then regenerate identity from slot and full epoch on restore.
#[derive(Serialize, Deserialize)]
struct Personal(Action, u8, u8, u8, u8, Action, Action, [u16; 4], [u8; 4]);
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    #[serde(
        default = "Workforce::legacy_save",
        skip_serializing_if = "Workforce::empty"
    )]
    workforce: Workforce,
    seed: u64,
    region: u32,
    first: u64,
    start: u128,
    base_year: u128,
    elapsed: u128,
    assets: Assets,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    online: Option<Assets>,
    stores: Stores,
    people: Vec<Personal>,
}
impl District {
    pub fn save(&self) -> Result<Vec<u8>, Stop> {
        let first = self.residents[0].identity;
        let snapshot = Snapshot {
            workforce: self.workforce.clone(),
            seed: self.seed,
            region: first.region,
            first: first.slot,
            start: self.start,
            base_year: self.base_year,
            elapsed: self.elapsed,
            assets: self.assets,
            online: (self.online != self.assets).then_some(self.online),
            stores: self.stores,
            people: self
                .residents
                .iter()
                .map(|c| {
                    Personal(
                        c.goal,
                        c.commitment,
                        c.fatigue,
                        c.hunger,
                        c.thirst,
                        c.intended,
                        c.performed,
                        c.experience,
                        c.failures,
                    )
                })
                .collect(),
        };
        let mut bytes = b"ODC1".to_vec();
        serde_json::to_writer(&mut bytes, &snapshot).map_err(|_| Stop::Corrupt)?;
        bytes.extend(Sha256::digest(&bytes));
        if bytes.len() > super::MAX_BYTES {
            return Err(Stop::Limit);
        }
        Ok(bytes)
    }
    pub fn load(bytes: &[u8]) -> Result<Self, Stop> {
        if bytes.len() < 36 || bytes.len() > super::MAX_BYTES || !bytes.starts_with(b"ODC1") {
            return Err(Stop::Corrupt);
        }
        let (body, digest) = bytes.split_at(bytes.len() - 32);
        if &Sha256::digest(body)[..] != digest {
            return Err(Stop::Corrupt);
        }
        let mut s: Snapshot = serde_json::from_slice(&body[4..]).map_err(|_| Stop::Corrupt)?;
        if s.online.is_some_and(|o| !within(o, s.assets))
            || s.people.is_empty()
            || s.people.len() > 100_000
            || s.first == 0
            || s.first > super::MAX_PEOPLE
            || s.people.len() as u64 > super::MAX_PEOPLE - s.first + 1
            || s.start >= LAST_DAY
            || s.elapsed > LAST_DAY - s.start
            || s.base_year > s.start / 365
            || s.start - s.base_year * 365 > u128::from(super::MAX_DAY)
            || counts(s.assets).into_iter().map(u128::from).sum::<u128>()
                > u128::from(super::MAX_ASSETS)
        {
            return Err(Stop::Corrupt);
        }
        let mut residents = Vec::with_capacity(s.people.len());
        let life = u128::from(Kind::Resident.life());
        for (
            i,
            Personal(
                goal,
                commitment,
                fatigue,
                hunger,
                thirst,
                intended,
                performed,
                experience,
                failures,
            ),
        ) in s.people.into_iter().enumerate()
        {
            let slot = s.first + i as u64;
            let age = u128::from(slot - 1) % life + s.base_year + s.elapsed / 365;
            let identity = Incarnation {
                region: s.region,
                slot,
                kind: Kind::Resident,
                generation: age / life,
                age_years: (age % life) as u64,
            };
            let mut c = Citizen::new(s.seed, identity);
            let completions = experience.iter().copied().map(u32::from).sum::<u32>();
            let adult_days = if identity.age_years < 18 {
                0
            } else {
                u128::from(identity.age_years - 18) * 365 + s.elapsed % 365
            };
            if u128::from(completions) > adult_days.min(s.elapsed)
                || commitment > 5 + c.traits.patience / 5
                || fatigue > 78
                || failures.iter().any(|&f| f > 10)
                || (goal == Action::Rest && commitment != 0)
                || (performed != Action::Rest && performed != intended)
            {
                return Err(Stop::Corrupt);
            }
            c.goal = goal;
            c.commitment = commitment;
            c.fatigue = fatigue;
            c.hunger = hunger;
            c.thirst = thirst;
            c.intended = intended;
            c.performed = performed;
            c.experience = experience;
            c.completions = completions;
            c.failures = failures;
            residents.push(c)
        }
        s.workforce.migrate()?;
        if !s.workforce.valid(&residents) {
            return Err(Stop::Corrupt);
        }
        Ok(Self {
            workforce: s.workforce,
            start: s.start,
            base_year: s.base_year,
            seed: s.seed,
            elapsed: s.elapsed,
            residents,
            assets: s.assets,
            online: s.online.unwrap_or(s.assets),
            stores: s.stores,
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

#[cfg(test)]
mod continuity_tests {
    use super::*;
    use crate::world_v3::population::Population;
    use std::collections::BTreeMap;
    fn late() -> (Projection, District) {
        let w = Population::synthetic(142, 800, 0).unwrap();
        let a = Assets {
            farms: 400,
            wells: 200,
            workshops: 200,
            trees: 400,
        };
        let mut p = Projection::from_population(&w, BTreeMap::from([(0, a)])).unwrap();
        p.advance_years(100_000_000_000_000_000_000).unwrap();
        let d = p
            .district(
                0,
                1,
                80,
                a,
                Stores {
                    food: 100000,
                    water: 100000,
                    timber: 100000,
                    tools: 100000,
                },
            )
            .unwrap();
        (p, d)
    }
    #[test]
    fn adults_keep_experience_and_successors_have_fresh_minds() {
        let (mut p, mut x) = late();
        for _ in 0..364 {
            x.tick().unwrap();
        }
        let old = x.residents[79].clone();
        let adult = x.residents[30].clone();
        assert!(old.completions > 0 && adult.completions > 0);
        let mut bytes = x.save().unwrap();
        let mut y = District::load(&bytes).unwrap();
        assert_eq!(x, y);
        bytes[12] ^= 1;
        assert_eq!(District::load(&bytes), Err(Stop::Corrupt));
        let r = x.tick().unwrap();
        assert_eq!(r, y.tick_with_threads(4).unwrap());
        assert_eq!(r.successions, 1);
        assert_eq!(x.residents[79].identity.age_years, 0);
        assert_ne!(x.residents[79].key, old.key);
        assert_eq!(x.residents[79].completions, 0);
        assert!(x.residents[30].completions >= adult.completions);
        assert_eq!(x.residents[30].key, adult.key);
        for _ in 0..365 {
            x.tick().unwrap();
            y.tick().unwrap();
        }
        assert_eq!(x, y);
        p.advance(2).unwrap();
        for c in x.residents() {
            assert_eq!(
                Some(c.identity),
                p.lookup(0, Kind::Resident, c.identity.slot)
            );
        }
        assert_eq!(x, District::load(&x.save().unwrap()).unwrap());
    }
    #[test]
    fn storage_caps_report_exports_without_wrapping() {
        let (_, mut x) = late();
        x.stores = Stores {
            food: u64::MAX,
            water: u64::MAX,
            timber: u64::MAX,
            tools: u64::MAX,
        };
        let r = x.tick().unwrap();
        let [farm, well, shop, tree] = r.workers;
        let max = u128::from(u64::MAX);
        assert_eq!(
            u128::from(r.stores.food) + u128::from(r.surplus.food) + u128::from(r.meals),
            max + u128::from(5 * farm)
        );
        assert_eq!(
            u128::from(r.stores.water) + u128::from(r.surplus.water) + u128::from(r.drinks + farm),
            max + u128::from(8 * well)
        );
        assert_eq!(
            u128::from(r.stores.timber) + u128::from(r.surplus.timber) + u128::from(shop),
            max + u128::from(2 * tree)
        );
    }
}
