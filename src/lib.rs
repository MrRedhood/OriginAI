//! Deterministic, offline survival simulation. One owner per world.
pub mod abi;
mod decision;
pub mod mind;
mod persistence;
mod resources;
pub mod session;
use resources::Ledger;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const ASCENSION_DAY: u32 = 32 * 365;
pub const MAX_DIRECTIVES: usize = 512;
const FOUNDERS: [(&str, u32, &str, u32); 5] = [
    ("Om", 18, "Curious, inventive, adventurous", 82),
    ("Mira", 28, "Disciplined, caring, medical professional", 70),
    (
        "Ananya",
        23,
        "Cheerful, resourceful, botanical knowledge",
        78,
    ),
    (
        "Kavya",
        25,
        "Analytical, independent, engineering knowledge",
        65,
    ),
    (
        "Ishita",
        30,
        "Diplomatic, perceptive, educational knowledge",
        60,
    ),
];

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Invalid,
    Module,
    Persistence,
    ReplayMismatch,
    UnresolvedCanon,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Error {}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scenario {
    FiveFounders,
    Drought,
}
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Gather,
    Rest,
}
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Directive {
    pub day: u32,
    pub founder: u32,
    pub action: Action,
}
impl Directive {
    fn key(&self) -> (u32, u32) {
        (self.day, self.founder)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Founder {
    pub id: u32,
    pub name: String,
    pub age: u32,
    pub traits: String,
    pub alive: bool,
    pub guardian: bool,
    pub hunger_days: u32,
    pub thirst_days: u32,
}
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Counts {
    pub accepted: u32,
    pub refused: u32,
    pub gathered: u32,
    pub rested: u32,
    pub deaths: u32,
    pub ascensions: u32,
    pub renewals: u32,
    pub extinctions: u32,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Accepted(u32),
    Refused(u32),
    Gathered { founder: u32, food: u32, water: u32 },
    Rested(u32),
    Died(u32),
    Ascended(u32),
    Renewal,
    Extinction,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct State {
    scenario: Scenario,
    seed: u64,
    rng: u64,
    day: u32,
    founders: [Founder; 5],
    food: Ledger,
    water: Ledger,
    event_counts: Counts,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    society: Option<Box<mind::Society>>,
}
impl State {
    // SplitMix64 stream. Only this generator uses wrapping arithmetic.
    fn draw(&mut self) -> u32 {
        self.rng = self.rng.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((z ^ (z >> 31)) >> 32) as u32
    }
    fn emit(&mut self, events: &mut Vec<Event>, event: Event) {
        let counts = &mut self.event_counts;
        let counter = match event {
            Event::Accepted(_) => &mut counts.accepted,
            Event::Refused(_) => &mut counts.refused,
            Event::Gathered { .. } => &mut counts.gathered,
            Event::Rested(_) => &mut counts.rested,
            Event::Died(_) => &mut counts.deaths,
            Event::Ascended(_) => &mut counts.ascensions,
            Event::Renewal => &mut counts.renewals,
            Event::Extinction => &mut counts.extinctions,
        };
        *counter += 1;
        events.push(event);
    }
    fn tick(&mut self, orders: &[Directive]) -> Result<Vec<Event>, Error> {
        let mut events = Vec::with_capacity(22);
        self.day += 1;
        for f in &mut self.founders {
            if f.alive && self.day.is_multiple_of(365) {
                f.age += 1;
            }
        }
        if self.day == ASCENSION_DAY {
            if self.founders.iter().any(|f| !f.alive) {
                return Err(Error::UnresolvedCanon);
            }
            for f in &mut self.founders {
                f.alive = false;
                f.guardian = true;
            }
            for id in 1..=5 {
                self.emit(&mut events, Event::Died(id));
                self.emit(&mut events, Event::Ascended(id));
            }
            self.food.renew();
            self.water.renew();
            self.emit(&mut events, Event::Renewal);
        } else {
            if let Some(mut society) = self.society.take() {
                society.act(self, orders, &mut events)?;
                self.society = Some(society);
            } else {
                for (index, (_, _, _, initiative)) in FOUNDERS.iter().enumerate() {
                    let f = &self.founders[index];
                    if !f.alive {
                        continue;
                    }
                    let id = f.id;
                    let need = f.hunger_days.max(f.thirst_days);
                    let order = orders.iter().find(|d| d.founder == id).map(|d| d.action);
                    let reserve = self.food.stock.min(self.water.stock).min(10);
                    let action =
                        decision::choose(reserve, need, *initiative, self.draw() % 100, order)?;
                    if let Some(request) = order {
                        self.emit(
                            &mut events,
                            if request == action {
                                Event::Accepted(id)
                            } else {
                                Event::Refused(id)
                            },
                        );
                    }
                    match action {
                        Action::Gather => {
                            let food_yield = 1 + self.draw() % 3;
                            let water_yield = 1 + self.draw() % 3;
                            let food = self.food.transfer(food_yield);
                            let water = if self.scenario == Scenario::Drought {
                                0
                            } else {
                                self.water.transfer(water_yield)
                            };
                            self.emit(
                                &mut events,
                                Event::Gathered {
                                    founder: id,
                                    food,
                                    water,
                                },
                            );
                        }
                        Action::Rest => self.emit(&mut events, Event::Rested(id)),
                    }
                }
            }
            // Everyone contributes before anyone consumes.
            for index in 0..self.founders.len() {
                let f = &mut self.founders[index];
                if !f.alive {
                    continue;
                }
                f.hunger_days = if self.food.consume() {
                    0
                } else {
                    f.hunger_days + 1
                };
                f.thirst_days = if self.water.consume() {
                    0
                } else {
                    f.thirst_days + 1
                };
                if f.thirst_days >= 3 || f.hunger_days >= 7 {
                    f.alive = false;
                    let id = f.id;
                    if let Some(society) = &mut self.society {
                        society.loss(self.day, id);
                    }
                    self.emit(&mut events, Event::Died(id));
                }
            }
        }
        if self.founders.iter().all(|f| !f.alive) {
            self.emit(&mut events, Event::Extinction);
            if let Some(society) = &mut self.society {
                society.pending = 0;
            }
        }
        if !self.food.valid() || !self.water.valid() {
            return Err(Error::Module);
        }
        Ok(events)
    }
}

#[derive(Clone)]
pub struct World {
    state: State,
    directives: Vec<Directive>,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Progress {
    pub advanced: u32,
    pub pending: u32,
}
impl World {
    pub fn new(seed: u64, scenario: Scenario) -> Self {
        let founders = std::array::from_fn(|i| {
            let (name, age, traits, _) = FOUNDERS[i];
            Founder {
                id: i as u32 + 1,
                name: name.into(),
                age,
                traits: traits.into(),
                alive: true,
                guardian: false,
                hunger_days: 0,
                thirst_days: 0,
            }
        });
        Self {
            state: State {
                scenario,
                seed,
                rng: seed,
                day: 0,
                founders,
                food: Ledger::new(100_000),
                water: Ledger::new(100_000),
                event_counts: Counts::default(),
                society: None,
            },
            directives: Vec::new(),
        }
    }
    pub fn autonomous(seed: u64, scenario: Scenario) -> Self {
        let mut w = Self::new(seed, scenario);
        w.state.society = Some(Box::new(mind::Society::new(seed)));
        w
    }
    pub fn society(&self) -> Option<&mind::Society> {
        self.state.society.as_deref()
    }
    pub fn version(&self) -> u32 {
        if self.society().is_some() {
            2
        } else {
            1
        }
    }
    pub fn day(&self) -> u32 {
        self.state.day
    }
    pub fn founders(&self) -> &[Founder; 5] {
        &self.state.founders
    }
    pub fn counts(&self) -> &Counts {
        &self.state.event_counts
    }
    pub fn living(&self) -> u32 {
        self.founders().iter().filter(|f| f.alive).count() as u32
    }
    pub fn extinct(&self) -> bool {
        self.living() == 0
    }
    pub fn schedule(&mut self, d: Directive) -> Result<(), Error> {
        if self.directives.len() >= MAX_DIRECTIVES
            || d.day <= self.day()
            || d.day >= ASCENSION_DAY
            || !self.founders().iter().any(|f| f.id == d.founder && f.alive)
        {
            return Err(Error::Invalid);
        }
        let pos = self
            .directives
            .binary_search_by_key(&d.key(), Directive::key)
            .err()
            .ok_or(Error::Invalid)?;
        self.directives.insert(pos, d);
        Ok(())
    }
    pub fn step(&mut self) -> Result<Vec<Event>, Error> {
        if self.extinct() {
            return Err(Error::Invalid);
        }
        let mut next = self.state.clone();
        let start = self.directives.partition_point(|d| d.day <= self.day());
        let len = self.directives[start..].partition_point(|d| d.day == self.day() + 1);
        let events = next.tick(&self.directives[start..start + len])?;
        if let Some(s) = &mut next.society {
            s.pending = s.pending.saturating_sub(1);
        }
        self.state = next;
        Ok(events)
    }
    /// Queue additional days, then commit at most budget whole region-days.
    /// Pass zero additional days to drain the existing queue.
    pub fn advance_budgeted(&mut self, days: u32, budget: u32) -> Result<Progress, Error> {
        let before = self.day();
        let extinct = self.extinct();
        let society = self.state.society.as_mut().ok_or(Error::Invalid)?;
        let requested = society.pending.checked_add(days).ok_or(Error::Invalid)?;
        if requested > ASCENSION_DAY - before {
            return Err(Error::Invalid);
        }
        if !extinct {
            society.pending = requested;
        }
        for _ in 0..budget.min(requested) {
            if self.extinct() {
                break;
            }
            self.step()?;
        }
        Ok(Progress {
            advanced: self.day() - before,
            pending: self.society().ok_or(Error::Invalid)?.pending,
        })
    }
    pub fn advance(&mut self, days: u32) -> Result<(), Error> {
        if self.society().is_some() {
            self.advance_budgeted(days, u32::MAX)?;
            return Ok(());
        }
        if days > ASCENSION_DAY - self.day() {
            return Err(Error::Invalid);
        }
        for _ in 0..days {
            if self.extinct() {
                break;
            }
            self.step()?;
        }
        Ok(())
    }
    pub fn hash(&self) -> Result<[u8; 32], Error> {
        let bytes = serde_json::to_vec(&(self.version(), &self.state, &self.directives))
            .map_err(|_| Error::Persistence)?;
        Ok(Sha256::digest(bytes).into())
    }
    pub fn hash_hex(&self) -> Result<String, Error> {
        Ok(self
            .hash()?
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn partial_loss_is_not_game_over_or_an_invented_ascension() {
        let mut w = World::new(0, Scenario::FiveFounders);
        w.state.founders[0].alive = false;
        w.state.day = ASCENSION_DAY - 1;
        assert!(!w.extinct());
        let before = w.hash().unwrap();
        assert_eq!(w.step(), Err(Error::UnresolvedCanon));
        assert_eq!(w.hash().unwrap(), before);
    }
    #[test]
    fn last_living_human_matters() {
        let mut w = World::new(0, Scenario::Drought);
        for f in w.state.founders.iter_mut().take(4) {
            f.thirst_days = 2;
        }
        w.step().unwrap();
        assert_eq!(w.living(), 1);
        assert!(!w.extinct());
        w.advance(2).unwrap();
        assert!(w.extinct());
        assert_eq!(w.counts().extinctions, 1);
    }
}

pub mod world_v3;

pub mod environment_v3;

pub mod abi_v10;
pub mod abi_v11;
pub mod abi_v12;
pub mod abi_v13;
pub mod abi_v14;
pub mod abi_v15;
pub mod abi_v16;
pub mod abi_v17;
pub mod abi_v18;
pub mod abi_v19;
pub mod abi_v20;
pub mod abi_v3;
pub mod abi_v4;
pub mod abi_v5;
pub mod abi_v6;
pub mod abi_v7;
pub mod abi_v8;
pub mod abi_v9;
