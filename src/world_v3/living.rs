//! Local encounters for a host-selected habitat. The host supplies proximity,
//! edible species pairs and climate. Actions are game events, not animation clips.
//! All rates are synthetic tuning. One tick represents one observation interval.
pub mod catalog;
use super::mix;
use serde::{Deserialize, Serialize};
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Feeding {
    Browse,
    Hunt,
    Pollinate,
    Filter,
    Scavenge,
    Mixed,
    Special,
}
use Feeding::*;
pub fn feeding(species: u16) -> Option<Feeding> {
    Some(match species {
        1
        | 2
        | 10
        | 11
        | 14..=24
        | 27
        | 28
        | 30..=33
        | 41
        | 45
        | 63
        | 67
        | 69
        | 80
        | 101
        | 117
        | 124
        | 126
        | 127
        | 130
        | 132
        | 149
        | 154
        | 158
        | 178
        | 180..=183
        | 186..=189
        | 193..=205
        | 209..=212
        | 214
        | 254
        | 261
        | 263
        | 268
        | 280
        | 281
        | 309
        | 325
        | 328
        | 333
        | 339
        | 342
        | 345
        | 346
        | 351
        | 354
        | 370
        | 377
        | 380
        | 384
        | 390
        | 395 => Browse,
        51 | 54 | 65 | 139 | 258..=260 | 264 | 269 | 270 | 349 | 365 | 366 | 373 => Pollinate,
        70
        | 83
        | 84
        | 89
        | 90
        | 115
        | 119..=121
        | 140
        | 148
        | 160
        | 274
        | 279
        | 290..=292
        | 332
        | 336
        | 358
        | 361
        | 374 => Filter,
        56 | 57 | 165 | 376 => Scavenge,
        3..=6
        | 9
        | 25
        | 26
        | 34..=40
        | 42
        | 43
        | 46
        | 55
        | 58..=60
        | 71
        | 73
        | 74
        | 81
        | 82
        | 85..=88
        | 91..=94
        | 98
        | 99
        | 102..=107
        | 109..=111
        | 116
        | 122
        | 123
        | 125
        | 128
        | 131
        | 136
        | 138
        | 143..=147
        | 151
        | 153
        | 155..=156
        | 162..=164
        | 166
        | 167
        | 171
        | 185
        | 190..=192
        | 221..=229
        | 232..=239
        | 242
        | 243
        | 247..=249
        | 266
        | 267
        | 276..=278
        | 282..=289
        | 293..=295
        | 300
        | 301
        | 304..=308
        | 311
        | 312
        | 314..=321
        | 323
        | 324
        | 326
        | 327
        | 334
        | 337
        | 338
        | 341
        | 343
        | 344
        | 348
        | 350
        | 352
        | 353
        | 357
        | 359
        | 360
        | 362
        | 364
        | 368
        | 375
        | 378
        | 379
        | 383
        | 392
        | 394
        | 397 => Hunt,
        53 | 118 | 161 | 176 | 179 | 215 | 216 | 262 | 265 | 272 | 273 | 335 => Special,
        _ if (1..=400).contains(&species) => Mixed,
        _ => return None,
    })
}
fn immobile(s: u16) -> bool {
    matches!(s, 118 | 119 | 121 | 335 | 336)
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    Rest,
    Watch,
    Seek,
    Drink,
    Feed,
    VisitFlower,
    HuntPrey,
    Flee,
    Hide,
    Defend,
    Follow,
    Dead,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stimulus {
    Quiet,
    Care,
    Threat,
    CareBy(std::num::NonZeroU64),
    ThreatBy(std::num::NonZeroU64),
}
impl Stimulus {
    fn threat(self) -> bool {
        matches!(self, Self::Threat | Self::ThreatBy(_))
    }
    fn care(self) -> bool {
        matches!(self, Self::Care | Self::CareBy(_))
    }
    fn citizen(self) -> Option<u64> {
        match self {
            Self::CareBy(id) | Self::ThreatBy(id) => Some(id.get()),
            _ => None,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlantResponse {
    Grow,
    Dormant,
    Sway,
    Damaged,
    Fallen,
    Glow,
}
#[derive(Debug, Clone, Copy)]
pub struct Climate {
    pub moist: bool,
    pub warm_enough: bool,
    pub daylight: bool,
    pub wind: u8,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plant {
    id: u64,
    species: u16,
    biomass: u8,
    nectar: u8,
    pollinated: bool,
    fallen: bool,
}
impl Plant {
    pub fn new(id: u64, species: u16, biomass: u8) -> Option<Self> {
        (id > 0 && biomass > 0 && catalog::PLANTS.iter().any(|(id, _)| *id == species)).then_some(
            Self {
                id,
                species,
                biomass,
                nectar: 0,
                pollinated: false,
                fallen: false,
            },
        )
    }
    pub fn biomass(&self) -> u8 {
        self.biomass
    }
    pub fn pollinated(&self) -> bool {
        self.pollinated
    }
    pub fn cut(&mut self) -> u8 {
        self.fallen = true;
        self.nectar = 0;
        self.pollinated = false;
        std::mem::take(&mut self.biomass)
    }
    pub fn react(&mut self, climate: Climate, flowering: bool) -> PlantResponse {
        if self.fallen {
            return PlantResponse::Fallen;
        }
        // Fictional Stormbark cedar tolerates higher winds. Glowfern emits at night.
        let limit = if self.species == 287 { 96 } else { 82 };
        if climate.wind > limit {
            self.biomass = self.biomass.saturating_sub(8);
            if self.biomass == 0 {
                self.cut();
                return PlantResponse::Fallen;
            }
            return PlantResponse::Damaged;
        }
        if !climate.moist || !climate.warm_enough {
            self.nectar = 0;
            return PlantResponse::Dormant;
        }
        if !climate.daylight {
            return if self.species == 286 {
                PlantResponse::Glow
            } else {
                PlantResponse::Dormant
            };
        }
        self.biomass = self.biomass.saturating_add(1);
        self.nectar = if flowering {
            self.nectar.saturating_add(1).min(5)
        } else {
            0
        };
        if climate.wind >= 25 {
            PlantResponse::Sway
        } else {
            PlantResponse::Grow
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocalStock {
    pub water: u32,
    pub plankton: u32,
    pub carrion: u32,
    pub feed: u32,
    /// Host-selected specialist food (e.g. appropriate insect stock).
    pub specialist_food: u32,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Animal {
    id: u64,
    species: u16,
    temperament: u64,
    health: u8,
    hunger: u8,
    thirst: u8,
    fatigue: u8,
    fear: u8,
    trust: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    handlers: Option<Box<[(u64, u8); 4]>>,
    action: Action,
    focus: u8,
    turn: u64,
    pollen: Option<Box<(u16, u64, u64)>>,
    // Stable place ID and personal observation turn, oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    dangers: Vec<(u64, u64)>,
    // Peer, familiarity, last observation. Old saves start without acquaintances.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    bonds: Vec<(u64, u8, u64)>,
}
/// The caller selects nearby, diet-compatible objects. Never search the world
/// for prey or mutate stock on a different tile. Feed must come from the host.
pub struct Encounter<'a> {
    pub stock: &'a mut LocalStock,
    pub plant: Option<&'a mut Plant>,
    pub prey: Option<&'a mut Animal>,
    pub stimulus: Stimulus,
    pub nearby_group: bool,
    pub predator_near: bool,
    pub cornered: bool,
    pub drinks_fresh_water: bool,
}
impl Animal {
    pub fn new(seed: u64, id: u64, species: u16) -> Option<Self> {
        feeding(species)?;
        if id == 0 {
            return None;
        }
        let temperament = mix(seed ^ mix(id));
        Some(Self {
            id,
            species,
            temperament,
            health: 100,
            hunger: (temperament % 32) as u8,
            thirst: 0,
            fatigue: 0,
            fear: 0,
            trust: 0,
            handlers: None,
            action: Action::Watch,
            focus: 0,
            turn: 0,
            pollen: None,
            dangers: Vec::new(),
            bonds: Vec::new(),
        })
    }
    /// A personal, decaying travel cost. No global knowledge or permanent ban.
    pub fn remembered_risk(&self, place: u64) -> u32 {
        self.dangers
            .iter()
            .find(|(id, _)| *id == place)
            .map_or(0, |(_, seen)| {
                let remaining = 30u64.saturating_sub(self.turn.saturating_sub(*seen));
                let caution = 4 - (self.temperament % 3) as u32;
                remaining as u32 * caution
            })
    }
    fn remember_threat(&mut self, place: u64) {
        self.dangers.retain(|(id, _)| *id != place);
        if self.dangers.len() >= 4 {
            self.dangers.remove(0);
        }
        self.dangers.push((place, self.turn));
    }
    /// Familiarity is individual, including while separated. Absence costs one
    /// point per four personal turns, and no unseen peer location is retained.
    pub fn familiarity(&self, peer: u64) -> u8 {
        self.bonds.iter().find(|b| b.0 == peer).map_or(0, |b| {
            b.1.saturating_sub((self.turn.saturating_sub(b.2) / 4).min(100) as u8)
        })
    }

    fn observe_companion(&mut self, id: u64) {
        let strength = (self.familiarity(id) + 5).min(100);
        if let Some(b) = self.bonds.iter_mut().find(|b| b.0 == id) {
            *b = (id, strength, self.turn);
            return;
        }
        if self.bonds.len() == 6 {
            let (i, weakest) = self
                .bonds
                .iter()
                .enumerate()
                .map(|(i, b)| (i, self.familiarity(b.0)))
                .min_by_key(|p| p.1)
                .unwrap();
            if weakest >= strength {
                return;
            }
            self.bonds.swap_remove(i);
        }
        self.bonds.push((id, strength, self.turn));
    }

    fn memory_valid(&self) -> bool {
        self.bonds.len() <= 6
            && self.bonds.iter().enumerate().all(|(i, b)| {
                b.0 != 0
                    && b.0 != self.id
                    && (1..=100).contains(&b.1)
                    && b.2 <= self.turn
                    && !self.bonds[..i].iter().any(|p| p.0 == b.0)
            })
            && self.dangers.len() <= 4
            && self.dangers.iter().enumerate().all(|(i, (id, seen))| {
                *seen <= self.turn
                    && !self.dangers[..i]
                        .iter()
                        .any(|(other, t)| other == id || t > seen)
            })
    }
    pub fn action(&self) -> Action {
        self.action
    }
    pub fn health(&self) -> u8 {
        self.health
    }
    /// Named caregivers do not inherit trust earned by another person.
    pub fn trust_in(&self, citizen: u64) -> u8 {
        self.handlers
            .as_ref()
            .and_then(|h| h.iter().find(|r| r.0 == citizen))
            .map_or(0, |r| r.1)
    }
    fn respond_to_human(&mut self, stimulus: Stimulus) {
        let update = |n: u8| {
            if stimulus.threat() {
                n.saturating_sub(35)
            } else {
                n.saturating_add(6).min(100)
            }
        };
        let Some(id) = stimulus.citizen() else {
            self.trust = update(self.trust);
            return;
        };
        let score = update(self.trust_in(id));
        if score == 0 && self.trust_in(id) == 0 {
            return;
        }
        let handlers = self.handlers.get_or_insert_with(|| Box::new([(0, 0); 4]));
        let index = handlers.iter().position(|e| e.0 == id).unwrap_or_else(|| {
            handlers
                .iter()
                .enumerate()
                .min_by_key(|(_, r)| r.1)
                .unwrap()
                .0
        });
        if handlers[index].0 == id || handlers[index].1 <= score {
            handlers[index] = if score == 0 { (0, 0) } else { (id, score) };
        }
    }
    pub fn trust(&self) -> u8 {
        self.trust
    }
    pub fn fear(&self) -> u8 {
        self.fear
    }
    fn choose(&mut self, a: Action, focus: u8) -> Action {
        self.action = a;
        self.focus = focus;
        a
    }
    fn eat(&mut self, a: Action) -> Action {
        self.hunger = self.hunger.saturating_sub(40);
        self.choose(a, 0)
    }
    pub fn step(&mut self, ctx: Encounter<'_>) -> Option<Action> {
        let diet = feeding(self.species)?;
        if self.id == 0
            || ctx
                .prey
                .as_ref()
                .is_some_and(|p| p.id == self.id || feeding(p.species).is_none())
        {
            return None;
        }
        if self.health == 0 {
            return Some(Action::Dead);
        }
        self.turn = self.turn.checked_add(1)?;
        self.dangers
            .retain(|(_, seen)| self.turn.saturating_sub(*seen) < 30);
        let variation = mix(self.temperament ^ self.turn);
        let bold = (self.temperament % 70) as u8;
        let fixed = immobile(self.species);
        self.hunger = self.hunger.saturating_add(5).min(100);
        if ctx.drinks_fresh_water && !fixed {
            self.thirst = self.thirst.saturating_add(6).min(100)
        }
        self.fatigue = self.fatigue.saturating_add(3).min(100);
        if self.hunger == 100 || self.thirst == 100 {
            self.health = self.health.saturating_sub(4);
            if self.health == 0 {
                return Some(self.choose(Action::Dead, 0));
            }
        }
        self.fear = self.fear.saturating_sub(9);
        if ctx.stimulus.threat() || ctx.predator_near {
            self.fear = 100;
            if ctx.stimulus.threat() {
                self.respond_to_human(ctx.stimulus)
            }
        }
        // Familiar care can calm an animal, never override an immediate threat.
        if ctx.stimulus.care() && !ctx.predator_near {
            let trust = ctx
                .stimulus
                .citizen()
                .map_or(self.trust, |id| self.trust_in(id));
            self.fear = self.fear.saturating_sub(trust / 5);
        }
        if self.fear > bold + 10 {
            return Some(self.choose(
                if fixed {
                    Action::Hide
                } else if ctx.cornered && bold > 35 {
                    Action::Defend
                } else {
                    Action::Flee
                },
                0,
            ));
        }
        if self.thirst >= 45 && ctx.drinks_fresh_water && ctx.stock.water > 0 {
            ctx.stock.water -= 1;
            self.thirst = 0;
            return Some(self.choose(Action::Drink, 0));
        }
        if self.hunger >= 35 {
            if ctx.stimulus.care() && ctx.stock.feed > 0 && !fixed {
                ctx.stock.feed -= 1;
                self.respond_to_human(ctx.stimulus);
                return Some(self.eat(Action::Feed));
            }
            if diet == Special && ctx.stock.specialist_food > 0 {
                ctx.stock.specialist_food -= 1;
                return Some(self.eat(Action::Feed));
            }
            if let Some(p) = ctx.plant.filter(|p| !p.fallen) {
                if diet == Pollinate && p.nectar > 0 {
                    p.nectar -= 1;
                    if self
                        .pollen
                        .as_deref()
                        .copied()
                        .is_some_and(|(species, source, turn)| {
                            species == p.species
                                && source != p.id
                                && self.turn.saturating_sub(turn) <= 16
                        })
                    {
                        p.pollinated = true
                    }
                    **self.pollen.get_or_insert_default() = (p.species, p.id, self.turn);
                    return Some(self.eat(Action::VisitFlower));
                }
                if matches!(diet, Browse | Mixed) && p.biomass > 0 {
                    p.biomass -= 1;
                    if p.biomass == 0 {
                        p.cut();
                    }
                    return Some(self.eat(Action::Feed));
                }
            }
            if diet == Filter && ctx.stock.plankton > 0 {
                ctx.stock.plankton -= 1;
                return Some(self.eat(Action::Feed));
            }
            if matches!(diet, Scavenge | Mixed) && ctx.stock.carrion > 0 {
                ctx.stock.carrion -= 1;
                return Some(self.eat(Action::Feed));
            }
            if matches!(diet, Hunt | Mixed) && !fixed {
                if let Some(prey) = ctx.prey.filter(|p| p.health > 0) {
                    let escaping = prey.action == Action::Flee;
                    prey.fear = 100;
                    prey.choose(
                        if immobile(prey.species) {
                            Action::Hide
                        } else {
                            Action::Flee
                        },
                        0,
                    );
                    self.fatigue = self.fatigue.saturating_add(12).min(100);
                    if variation % 100 < if escaping { 20 } else { 50 } {
                        prey.health = prey.health.saturating_sub(40);
                        if prey.health == 0 {
                            prey.choose(Action::Dead, 0);
                            ctx.stock.carrion = ctx.stock.carrion.saturating_add(1);
                            return Some(self.eat(Action::Feed));
                        }
                    }
                    return Some(self.choose(Action::HuntPrey, 0));
                }
            }
        }
        if fixed {
            return Some(self.choose(Action::Watch, 0));
        }
        if self.fatigue >= 80 || (self.action == Action::Rest && self.fatigue > 20) {
            self.fatigue = self.fatigue.saturating_sub(25);
            return Some(self.choose(Action::Rest, 0));
        }
        if self.hunger >= 50 || self.thirst >= 50 {
            return Some(self.choose(Action::Seek, 0));
        }
        if self.focus > 0 && (self.action != Action::Follow || ctx.nearby_group) {
            self.focus -= 1;
            return Some(self.action);
        }
        let intent = if ctx.nearby_group && variation % 100 < 65 {
            Action::Follow
        } else if variation.is_multiple_of(3) {
            Action::Seek
        } else {
            Action::Watch
        };
        Some(self.choose(intent, 1 + (variation % 4) as u8))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quiet(stock: &mut LocalStock) -> Encounter<'_> {
        Encounter {
            stock,
            plant: None,
            prey: None,
            stimulus: Stimulus::Quiet,
            nearby_group: false,
            predator_near: false,
            cornered: false,
            drinks_fresh_water: false,
        }
    }
    const SUMMER: Climate = Climate {
        moist: true,
        warm_enough: true,
        wind: 10,
        daylight: true,
    };
    #[test]
    fn catalog_replay_and_id_validation() {
        let mut ids = std::collections::BTreeSet::new();
        for &(id, name) in &catalog::PLANTS {
            assert!(ids.insert(id) && !name.is_empty());
            let mut p = Plant::new(12, id, 10).unwrap();
            assert_eq!(p.react(SUMMER, false), PlantResponse::Grow);
            assert_eq!(p.cut(), 11);
            assert_eq!(p.cut(), 0);
            assert_eq!(p.react(SUMMER, false), PlantResponse::Fallen);
        }
        assert_eq!(ids.len(), 271);
        for id in 1..=400 {
            assert!(!catalog::FAUNA[id as usize - 1].is_empty());
            let mut a = Animal::new(9, 10, id).unwrap();
            let mut b: Animal = serde_json::from_slice(&serde_json::to_vec(&a).unwrap()).unwrap();
            for _ in 0..16 {
                assert_eq!(
                    a.step(quiet(&mut LocalStock::default())),
                    b.step(quiet(&mut LocalStock::default()))
                );
            }
            assert_eq!(a, b);
        }
        assert!(Animal::new(1, 1, 401).is_none());
        assert!(Plant::new(1, 0, 1).is_none());
    }
    #[test]
    fn pollination_needs_two_distinct_flowers_and_live_nectar() {
        let mut bee = Animal::new(1, 5, 51).unwrap();
        let mut first = Plant::new(10, 1, 10).unwrap();
        let mut other = Plant::new(11, 1, 10).unwrap();
        let mut stock = LocalStock::default();
        for i in 0..3 {
            let flower = if i < 2 { &mut first } else { &mut other };
            flower.react(SUMMER, true);
            bee.hunger = 50;
            let mut scene = quiet(&mut stock);
            scene.plant = Some(flower);
            assert_eq!(bee.step(scene), Some(Action::VisitFlower));
            assert_eq!(flower.pollinated(), i == 2);
            assert_eq!(flower.nectar, 0);
        }
    }
    #[test]
    fn wolf_interrupts_grazing_and_fear_survives_encounter() {
        let mut wolf = Animal::new(4, 2, 6).unwrap();
        let mut deer = Animal::new(4, 1, 30).unwrap();
        let mut grass = Plant::new(1, 250, 10).unwrap();
        let mut stock = LocalStock::default();
        deer.hunger = 50;
        let mut scene = quiet(&mut stock);
        scene.plant = Some(&mut grass);
        assert_eq!(deer.step(scene), Some(Action::Feed));
        assert_eq!(grass.biomass(), 9);
        wolf.hunger = 50;
        let mut hunt = quiet(&mut stock);
        hunt.prey = Some(&mut deer);
        assert_eq!(wolf.step(hunt), Some(Action::HuntPrey));
        assert_eq!(deer.step(quiet(&mut stock)), Some(Action::Flee));
        assert_eq!(grass.biomass(), 9);
    }
    #[test]
    fn trust_follows_the_caregiver_across_reload() {
        let mut a = Animal::new(5, 3, 78).unwrap();
        let mut stock = LocalStock {
            feed: 2,
            ..Default::default()
        };
        for id in [1, 2, 3] {
            a.hunger = 50;
            let mut scene = quiet(&mut stock);
            scene.stimulus = Stimulus::CareBy(std::num::NonZeroU64::new(id).unwrap());
            a.step(scene).unwrap();
        }
        let mut b: Animal = serde_json::from_slice(&serde_json::to_vec(&a).unwrap()).unwrap();
        assert_eq!(b.trust_in(1), 6);
        assert_eq!(b.trust_in(3), 0);
        let mut danger = quiet(&mut stock);
        danger.stimulus = Stimulus::ThreatBy(std::num::NonZeroU64::new(1).unwrap());
        assert_eq!(b.step(danger), Some(Action::Flee));
        assert_eq!(b.trust_in(1), 0);
        assert_eq!(b.trust_in(2), 6);
    }
    #[test]
    fn trust_needs_actual_food_and_threat_overrides_it() {
        let mut hen = Animal::new(1, 3, 78).unwrap();
        let mut stock = LocalStock {
            feed: 1,
            ..Default::default()
        };
        hen.hunger = 60;
        let mut scene = quiet(&mut stock);
        scene.stimulus = Stimulus::Care;
        assert_eq!(hen.step(scene), Some(Action::Feed));
        assert_eq!(stock.feed, 0);
        assert_eq!(hen.trust(), 6);
        let mut danger = quiet(&mut stock);
        danger.stimulus = Stimulus::Threat;
        assert_eq!(hen.step(danger), Some(Action::Flee));
        assert_eq!(hen.trust(), 0);
    }
    #[test]
    fn stormbark_resists_wind_and_glowfern_lights_at_night() {
        let storm = Climate { wind: 90, ..SUMMER };
        assert_eq!(
            Plant::new(1, 1, 20).unwrap().react(storm, false),
            PlantResponse::Damaged
        );
        assert_eq!(
            Plant::new(2, 287, 20).unwrap().react(storm, false),
            PlantResponse::Sway
        );
        assert_eq!(
            Plant::new(3, 286, 20).unwrap().react(
                Climate {
                    daylight: false,
                    ..SUMMER
                },
                false
            ),
            PlantResponse::Glow
        );
    }
}

/// One small, mutually perceptible habitat. For connected sites, call
/// step_neighborhood instead of ticking each site separately. The host supplies
/// vetted diet links, crossings and locality. Asset IDs do not imply proximity.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Habitat {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    place: Option<u64>,
    animals: Vec<Animal>,
    plants: Vec<Plant>,
    tick: u64,
    pub stock: LocalStock,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sociality {
    Herd,
    Territorial,
    Solitary,
}

#[derive(Default, Debug)]
pub struct Conditions {
    /// Predator FAU -> edible prey FAU, consumer FAU -> edible or visitable PLT.
    pub prey: std::collections::BTreeSet<(u16, u16)>,
    pub forage: std::collections::BTreeSet<(u16, u16)>,
    pub drinks: std::collections::BTreeSet<u16>,
    /// Habitat suitability supplied by the seasonal climate layer, clamped to 20.
    /// An absent entry makes no seasonal contribution.
    pub seasonal: std::collections::BTreeMap<u16, u8>,
    /// Explicit species policies. Unlisted species keep legacy group behavior.
    pub social: std::collections::BTreeMap<u16, Sociality>,
    /// IDs of individual plants in bloom and animals experiencing local events.
    pub blooms: std::collections::BTreeSet<u64>,
    pub events: std::collections::BTreeMap<u64, Stimulus>,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Reactions {
    pub animals: Vec<(u64, Action)>,
    pub plants: Vec<(u64, PlantResponse)>,
}
impl Habitat {
    /// Use a stable map key across streaming and reload. Anonymous legacy
    /// habitats retain their old behavior and never record a slot as a place.
    pub fn at(place: u64) -> Self {
        Self {
            place: Some(place),
            ..Self::default()
        }
    }
    pub fn place(&self) -> Option<u64> {
        self.place
    }
    pub fn add_animal(&mut self, a: Animal) -> Result<(), Animal> {
        if self.animals.len() >= 64 || self.animals.iter().any(|v| v.id == a.id) {
            return Err(a);
        }
        self.animals.push(a);
        self.animals.sort_by_key(|v| v.id);
        Ok(())
    }
    pub fn add_plant(&mut self, p: Plant) -> Result<(), Plant> {
        if self.plants.len() >= 128 || self.plants.iter().any(|v| v.id == p.id) {
            return Err(p);
        }
        self.plants.push(p);
        self.plants.sort_by_key(|v| v.id);
        Ok(())
    }
    pub fn take_animal(&mut self, id: u64) -> Option<Animal> {
        let i = self.animals.iter().position(|a| a.id == id)?;
        Some(self.animals.remove(i))
    }
    pub fn animal(&self, id: u64) -> Option<&Animal> {
        self.animals.iter().find(|a| a.id == id)
    }
    pub fn plant(&self, id: u64) -> Option<&Plant> {
        self.plants.iter().find(|a| a.id == id)
    }
    pub fn cut(&mut self, id: u64) -> Option<u8> {
        self.plants.iter_mut().find(|p| p.id == id).map(Plant::cut)
    }
    pub fn step(&mut self, climate: Climate, c: &Conditions) -> Option<Reactions> {
        if self.animals.len() > 64
            || self.plants.len() > 128
            || self.animals.windows(2).any(|v| v[0].id >= v[1].id)
            || self.plants.windows(2).any(|v| v[0].id >= v[1].id)
            || self.animals.iter().any(|a| {
                a.turn == u64::MAX || !a.memory_valid() || a.id == 0 || feeding(a.species).is_none()
            })
            || self
                .plants
                .iter()
                .any(|p| p.id == 0 || !catalog::PLANTS.iter().any(|v| v.0 == p.species))
        {
            return None;
        }
        self.tick = self.tick.checked_add(1)?;
        let plants = self
            .plants
            .iter_mut()
            .map(|p| (p.id, p.react(climate, c.blooms.contains(&p.id))))
            .collect();
        // Rotating initiative prevents a permanent advantage for low IDs. Actions
        // draw from the same stock immediately, so two actors cannot take the last unit.
        let n = self.animals.len();
        for k in 0..n {
            let i = (k + (self.tick % n as u64) as usize) % n;
            let a = &self.animals[i];
            if a.health == 0 {
                continue;
            }
            let species = a.species;
            let stimulus = c.events.get(&a.id).copied().unwrap_or(Stimulus::Quiet);
            let role = c.social.get(&species);
            let mut nearby_group = false;
            let mut predator_near = false;
            let mut prey = None;
            let priority = |id| mix(a.temperament ^ self.tick.rotate_left(17) ^ id);
            for (j, b) in self.animals.iter().enumerate() {
                if j == i || b.health == 0 {
                    continue;
                }
                nearby_group |= b.species == species
                    && !matches!(role, Some(Sociality::Solitary | Sociality::Territorial));
                predator_near |= c.prey.contains(&(b.species, species));
                if c.prey.contains(&(species, b.species))
                    && prey.is_none_or(|(score, _)| priority(b.id) < score)
                {
                    prey = Some((priority(b.id), j))
                }
            }
            let plant = self
                .plants
                .iter_mut()
                .filter(|p| {
                    !p.fallen
                        && c.forage.contains(&(species, p.species))
                        && (feeding(species) != Some(Pollinate) || p.nectar > 0)
                })
                .min_by_key(|p| priority(p.id));
            let (before, tail) = self.animals.split_at_mut(i);
            let (actor, after) = tail.split_first_mut()?;
            let target = prey.map(|(_, j)| {
                if j < i {
                    &mut before[j]
                } else {
                    &mut after[j - i - 1]
                }
            });
            actor.step(Encounter {
                stock: &mut self.stock,
                plant,
                prey: target,
                stimulus,
                nearby_group,
                predator_near,
                cornered: false,
                drinks_fresh_water: c.drinks.contains(&species),
            })?;
            if role == Some(&Sociality::Herd) && actor.health > 0 && !immobile(species) {
                for peer in before
                    .iter()
                    .chain(after.iter())
                    .filter(|b| b.health > 0 && b.species == species)
                {
                    actor.observe_companion(peer.id);
                }
            }
            if predator_near || stimulus.threat() {
                if let Some(place) = self.place {
                    actor.remember_threat(place);
                }
            }
        }
        Some(Reactions {
            plants,
            animals: self.animals.iter().map(|a| (a.id, a.action)).collect(),
        })
    }
}
#[cfg(test)]
mod habitat_tests {
    use super::*;
    #[test]
    fn shared_water_competition_predator_and_reload() {
        let mut h = Habitat::default();
        let mut c = Conditions::default();
        c.drinks.insert(30);
        for id in [2, 1] {
            let mut deer = Animal::new(1, id, 30).unwrap();
            deer.thirst = 50;
            h.add_animal(deer).unwrap();
        }
        h.stock.water = 1;
        let weather = Climate {
            moist: true,
            warm_enough: true,
            daylight: true,
            wind: 0,
        };
        let r = h.step(weather, &c).unwrap();
        assert_eq!(r.animals.iter().filter(|a| a.1 == Action::Drink).count(), 1);
        assert_eq!(h.stock.water, 0);
        let mut wolf = Animal::new(4, 3, 6).unwrap();
        wolf.hunger = 60;
        h.add_animal(wolf).unwrap();
        c.prey.insert((6, 30));
        let mut copy: Habitat = serde_json::from_slice(&serde_json::to_vec(&h).unwrap()).unwrap();
        let result = h.step(weather, &c).unwrap();
        assert_eq!(result, copy.step(weather, &c).unwrap());
        assert_eq!(h, copy);
        assert_eq!(h.animal(1).unwrap().action(), Action::Flee);
        assert_eq!(h.animal(2).unwrap().action(), Action::Flee);
        assert_eq!(h.animal(3).unwrap().action(), Action::HuntPrey);
        let moved = h.take_animal(3).unwrap();
        assert!(h.animal(3).is_none());
        assert_eq!(moved.action(), Action::HuntPrey);
    }
}

/// A directed, perceptible one-interval crossing. The host admits only
/// species able to traverse it and live at the destination.
pub struct Crossing {
    pub from: usize,
    pub to: usize,
    pub species: std::collections::BTreeSet<u16>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Movement {
    pub animal: u64,
    pub from: usize,
    pub to: usize,
    pub reason: Action,
}

#[derive(Debug, PartialEq, Eq)]
pub struct NeighborhoodStep {
    pub local: Vec<Reactions>,
    pub movements: Vec<Movement>,
}

impl Habitat {
    /// A visible healthy herd member earns influence through repeated contact.
    /// No assigned alpha, global pack lookup or following a dead animal.
    pub fn herd_leader(&self, species: u16) -> Option<u64> {
        self.animals
            .iter()
            .filter(|a| a.species == species && a.health >= 50 && !immobile(species))
            .filter_map(|a| {
                let support: u32 = self
                    .animals
                    .iter()
                    .filter(|b| b.health > 0 && b.species == species)
                    .map(|b| u32::from(b.familiarity(a.id)))
                    .sum();
                (support >= 10).then_some((support, a.health, a.temperament, a.id))
            })
            .max()
            .map(|v| v.3)
    }

    fn dangerous_for(&self, a: &Animal, c: &Conditions) -> bool {
        c.events.get(&a.id).is_some_and(|s| s.threat())
            || self
                .animals
                .iter()
                .any(|b| b.id != a.id && b.health > 0 && c.prey.contains(&(b.species, a.species)))
    }

    fn attraction(&self, a: &Animal, c: &Conditions) -> u32 {
        let herd = self
            .animals
            .iter()
            .filter(|b| b.health > 0 && b.id != a.id && b.species == a.species)
            .count()
            .min(6) as u32;
        let herd = match c.social.get(&a.species) {
            Some(Sociality::Solitary | Sociality::Territorial) => 0,
            Some(Sociality::Herd) => {
                let closest = self
                    .animals
                    .iter()
                    .filter(|b| b.health > 0 && b.species == a.species)
                    .map(|b| a.familiarity(b.id))
                    .max()
                    .unwrap_or(0);
                herd + u32::from(closest) / 2
            }
            None => herd,
        };
        let water = a.thirst >= 45 && c.drinks.contains(&a.species) && self.stock.water > 0;
        let diet = feeding(a.species);
        let plant = || {
            self.plants.iter().any(|p| {
                !p.fallen
                    && p.biomass > 0
                    && c.forage.contains(&(a.species, p.species))
                    && (diet != Some(Pollinate) || p.nectar > 0)
            })
        };
        let prey = || {
            self.animals
                .iter()
                .any(|b| b.id != a.id && b.health > 0 && c.prey.contains(&(a.species, b.species)))
        };
        let food = a.hunger >= 35
            && match diet {
                Some(Filter) => self.stock.plankton > 0,
                Some(Special) => self.stock.specialist_food > 0,
                Some(Scavenge) => self.stock.carrion > 0,
                Some(Browse | Pollinate) => plant(),
                Some(Hunt) => prey(),
                Some(Mixed) => plant() || prey() || self.stock.carrion > 0,
                None => false,
            };
        herd + u32::from(water) * u32::from(a.thirst) + u32::from(food) * u32::from(a.hunger)
    }
}

/// Run a bounded neighborhood in stable slot order. All local encounters
/// finish before moves are chosen. Arrivals cannot act or consume twice.
/// Returns None without mutating any cell on invalid input.
pub fn step_neighborhood(
    cells: &mut [Habitat],
    environment: &[(Climate, Conditions)],
    crossings: &[Crossing],
) -> Option<NeighborhoodStep> {
    if cells.is_empty()
        || cells.len() > 64
        || cells.len() != environment.len()
        || crossings.len() > 512
    {
        return None;
    }
    let mut places = std::collections::BTreeSet::new();
    let mut ids = std::collections::BTreeSet::new();
    let mut plants = std::collections::BTreeSet::new();
    for h in cells.iter() {
        if h.place.is_some_and(|id| !places.insert(id))
            || h.animals.len() > 64
            || h.plants.len() > 128
            || h.animals.iter().any(|a| !ids.insert(a.id))
            || h.plants.iter().any(|p| !plants.insert(p.id))
        {
            return None;
        }
    }
    let mut neighbors = vec![Vec::new(); cells.len()];
    for e in crossings {
        if e.from >= cells.len()
            || e.to >= cells.len()
            || e.from == e.to
            || e.species.len() > 400
            || e.species.iter().any(|s| feeding(*s).is_none())
        {
            return None;
        }
        neighbors[e.from].push(e);
    }
    let mut next = cells.to_vec();
    let mut local: Vec<Reactions> = next
        .iter_mut()
        .zip(environment)
        .map(|(h, (weather, c))| h.step(*weather, c))
        .collect::<Option<Vec<_>>>()?;
    let mut proposals = Vec::new();
    for (i, h) in next.iter().enumerate() {
        for a in &h.animals {
            if a.health == 0
                || immobile(a.species)
                || !matches!(a.action, Action::Flee | Action::Follow | Action::Seek)
            {
                continue;
            }
            let here = &environment[i].1;
            let fleeing = a.action == Action::Flee;
            // Fear persists after escape, but do not bounce back across a safe border.
            if fleeing && !h.dangerous_for(a, here) {
                continue;
            }
            let utility = |site: &Habitat, c: &Conditions| {
                let risk = site.place.map_or(0, |place| a.remembered_risk(place));
                // Severe need outweighs old memories but never an observed predator.
                let cost = if a.thirst.max(a.hunger) >= 85 {
                    risk / 4
                } else {
                    risk
                };
                let competitors = if here.social.get(&a.species) == Some(&Sociality::Territorial) {
                    site.animals
                        .iter()
                        .filter(|b| b.health > 0 && b.id != a.id && b.species == a.species)
                        .count()
                        .min(3) as i32
                } else {
                    0
                };
                let seasonal = c.seasonal.get(&a.species).copied().unwrap_or(0).min(20);
                site.attraction(a, c) as i32 + i32::from(seasonal) - cost as i32 - 12 * competitors
            };
            let current = utility(h, here);
            let mut best = None;
            for edge in &neighbors[i] {
                let to = edge.to;
                let dest = &next[to];
                let c = &environment[to].1;
                if !edge.species.contains(&a.species)
                    || dest.animals.len() >= 64
                    || dest.dangerous_for(a, c)
                {
                    continue;
                }
                let score = utility(dest, c);
                if !fleeing && score <= current {
                    continue;
                }
                let rank = (
                    score,
                    mix(a.temperament ^ dest.place.unwrap_or(to as u64).rotate_left(13) ^ a.turn),
                    to,
                );
                best = Some(best.map_or(rank, |old| std::cmp::max(old, rank)));
            }
            if let Some((_, _, to)) = best {
                let m = Movement {
                    animal: a.id,
                    from: i,
                    to,
                    reason: a.action,
                };
                proposals.push((!fleeing, mix(a.id ^ h.tick), m));
            }
        }
    }
    // Only a leader's own independently chosen route can recruit followers.
    // No chained moves, no overriding rest, urgent needs, or personal danger.
    let mut followers = Vec::new();
    let mut leaders = std::collections::BTreeMap::new();
    let independent: std::collections::BTreeSet<_> =
        proposals.iter().map(|(_, _, m)| m.animal).collect();
    for (_, _, m) in &proposals {
        let home = &next[m.from];
        let leader = home.animal(m.animal)?;
        let here = &environment[m.from].1;
        if here.social.get(&leader.species) != Some(&Sociality::Herd)
            || *leaders
                .entry((m.from, leader.species))
                .or_insert_with(|| home.herd_leader(leader.species))
                != Some(leader.id)
        {
            continue;
        }
        for b in &home.animals {
            if b.id == leader.id
                || b.health == 0
                || b.species != leader.species
                || !matches!(b.action, Action::Follow | Action::Watch)
                || b.familiarity(leader.id) < 10
                || b.hunger.max(b.thirst) >= 45
                || b.fatigue >= 80
                || b.fear > 0
                || next[m.to].dangerous_for(b, &environment[m.to].1)
                || next[m.to]
                    .place
                    .is_some_and(|place| b.remembered_risk(place) > 0)
                || independent.contains(&b.id)
            {
                continue;
            }
            followers.push((
                Some(leader.id),
                mix(b.id ^ home.tick),
                Movement {
                    from: m.from,
                    to: m.to,
                    animal: b.id,
                    reason: Action::Follow,
                },
            ));
        }
    }
    followers.sort_unstable_by_key(|(_, order, m)| (*order, m.animal));
    proposals.sort_unstable_by_key(|(routine, order, m)| (*routine, *order, m.animal));
    let mut movements = Vec::new();
    // Reserve room for independent moves first. A blocked leader cannot
    // recruit anyone into a different habitat.
    for (leader, _, m) in proposals
        .into_iter()
        .map(|(_, order, m)| (None, order, m))
        .chain(followers)
    {
        if leader.is_some_and(|id| next[m.to].animal(id).is_none()) {
            continue;
        }
        if next[m.to].animals.len() >= 64 {
            continue;
        }
        let mut a = next[m.from].take_animal(m.animal)?;
        if m.reason == Action::Follow {
            a.choose(Action::Follow, 0);
        }
        if let Some(event) = local[m.from].animals.iter_mut().find(|v| v.0 == m.animal) {
            event.1 = a.action;
        }
        next[m.to].add_animal(a).ok()?;
        movements.push(m);
    }
    cells.clone_from_slice(&next);
    Some(NeighborhoodStep { local, movements })
}

#[cfg(test)]
mod neighborhood_tests {
    use super::*;
    fn env() -> (Climate, Conditions) {
        let mut c = Conditions::default();
        c.prey.insert((6, 30));
        c.drinks.insert(30);
        (
            Climate {
                moist: true,
                warm_enough: true,
                daylight: true,
                wind: 0,
            },
            c,
        )
    }
    fn trail(from: usize, to: usize) -> Crossing {
        Crossing {
            from,
            to,
            species: [30].into(),
        }
    }
    #[test]
    fn escape_preserves_identity_and_does_not_repeat_on_a_safe_tile() {
        let mut h = [Habitat::default(), Habitat::default(), Habitat::default()];
        h[0].add_animal(Animal::new(2, 1, 30).unwrap()).unwrap();
        h[0].add_animal(Animal::new(2, 2, 6).unwrap()).unwrap();
        h[2].add_animal(Animal::new(2, 3, 6).unwrap()).unwrap();
        let e = [env(), env(), env()];
        let r = step_neighborhood(&mut h, &e, &[trail(0, 2), trail(0, 1)]).unwrap();
        assert_eq!(
            r.movements,
            vec![Movement {
                animal: 1,
                from: 0,
                to: 1,
                reason: Action::Flee
            }]
        );
        assert_eq!(h[1].animal(1).unwrap().turn, 1);
        assert!(h[0].animal(1).is_none());
        let mut copy: [Habitat; 3] =
            serde_json::from_slice(&serde_json::to_vec(&h).unwrap()).unwrap();
        for world in [&mut h, &mut copy] {
            let r = step_neighborhood(world, &e, &[trail(1, 0), trail(1, 2)]).unwrap();
            assert!(r.movements.is_empty());
        }
        assert_eq!(h, copy);
    }
    #[test]
    fn thirsty_deer_finds_water_and_drinks_only_after_arriving() {
        let mut h = [Habitat::default(), Habitat::default()];
        let mut deer = Animal::new(2, 1, 30).unwrap();
        deer.thirst = 55;
        h[0].add_animal(deer).unwrap();
        h[1].stock.water = 1;
        let e = [env(), env()];
        let closed = Crossing {
            from: 0,
            to: 1,
            species: [6].into(),
        };
        assert!(step_neighborhood(&mut h, &e, &[closed])
            .unwrap()
            .movements
            .is_empty());
        let r = step_neighborhood(&mut h, &e, &[trail(0, 1)]).unwrap();
        assert_eq!(r.movements[0].to, 1);
        assert_eq!(h[1].stock.water, 1);
        step_neighborhood(&mut h, &e, &[]).unwrap();
        assert_eq!(h[1].stock.water, 0);
        assert_eq!(h[1].animal(1).unwrap().action(), Action::Drink);
    }
    #[test]
    fn evacuation_wins_last_space_without_losing_the_other_animal() {
        let mut h = [Habitat::default(), Habitat::default(), Habitat::default()];
        for id in 10..73 {
            h[2].add_animal(Animal::new(5, id, 30).unwrap()).unwrap();
        }
        let mut thirsty = Animal::new(2, 1, 30).unwrap();
        thirsty.thirst = 60;
        h[0].add_animal(thirsty).unwrap();
        h[1].add_animal(Animal::new(2, 2, 30).unwrap()).unwrap();
        h[1].add_animal(Animal::new(2, 3, 6).unwrap()).unwrap();
        h[2].stock.water = 10;
        let e = [env(), env(), env()];
        let mut reversed = h.clone();
        let result = step_neighborhood(&mut h, &e, &[trail(0, 2), trail(1, 2)]).unwrap();
        let other = step_neighborhood(&mut reversed, &e, &[trail(1, 2), trail(0, 2)]).unwrap();
        assert_eq!(result, other);
        assert_eq!(h, reversed);
        assert_eq!(result.movements.len(), 1);
        assert_eq!(result.movements[0].animal, 2);
        assert_eq!(h[2].animals.len(), 64);
        assert_eq!(h[0].animal(1).unwrap().turn, 1);
        assert_eq!(h[2].animal(2).unwrap().turn, 1);
    }
    #[test]
    fn fear_is_personal_and_follows_place_across_reload_and_reordering() {
        let mut h = [Habitat::at(41), Habitat::at(7), Habitat::at(99)];
        h[0].add_animal(Animal::new(5, 1, 30).unwrap()).unwrap();
        h[0].add_animal(Animal::new(5, 2, 6).unwrap()).unwrap();
        let e = [env(), env(), env()];
        step_neighborhood(&mut h, &e, &[trail(0, 1)]).unwrap();
        let initial = h[1].animal(1).unwrap().remembered_risk(41);
        assert!(initial > 0);
        h[0].take_animal(2).unwrap();
        assert_eq!(Animal::new(5, 3, 30).unwrap().remembered_risk(41), 0);
        h.swap(0, 2);
        let mut h: [Habitat; 3] = serde_json::from_slice(&serde_json::to_vec(&h).unwrap()).unwrap();
        let a = &mut h[1].animals[0];
        a.fear = 0;
        a.thirst = 55;
        h[0].stock.water = 1;
        h[2].stock.water = 1;
        let r = step_neighborhood(&mut h, &e, &[trail(1, 2), trail(1, 0)]).unwrap();
        assert_eq!(r.movements[0].to, 0);
        assert!(h[0].animal(1).unwrap().remembered_risk(41) < initial);
        for _ in 0..30 {
            step_neighborhood(&mut h, &e, &[]).unwrap();
        }
        assert_eq!(h[0].animal(1).unwrap().remembered_risk(41), 0);
    }
    #[test]
    fn bounded_danger_history_refreshes_and_invalid_places_do_not_advance() {
        let mut a = Animal::new(2, 7, 30).unwrap();
        for id in [1, 2, 3, 4, 1, 5] {
            a.remember_threat(id);
        }
        assert_eq!(a.dangers.len(), 4);
        assert_eq!(a.remembered_risk(2), 0);
        assert!(a.remembered_risk(1) > 0);
        let mut h = [Habitat::at(0), Habitat::at(0)];
        h[0].add_animal(a).unwrap();
        let before = h.clone();
        assert!(step_neighborhood(&mut h, &[env(), env()], &[]).is_none());
        assert_eq!(h, before);
    }
    #[test]
    fn severe_thirst_overrides_memory_but_not_visible_danger() {
        let mut h = [Habitat::at(4), Habitat::at(8)];
        let mut deer = Animal::new(1, 1, 30).unwrap();
        deer.remember_threat(8);
        deer.thirst = 50;
        h[0].add_animal(deer).unwrap();
        h[1].stock.water = 1;
        let e = [env(), env()];
        assert!(step_neighborhood(&mut h, &e, &[trail(0, 1)])
            .unwrap()
            .movements
            .is_empty());
        h[0].animals[0].thirst = 85;
        h[1].add_animal(Animal::new(2, 9, 6).unwrap()).unwrap();
        assert!(step_neighborhood(&mut h, &e, &[trail(0, 1)])
            .unwrap()
            .movements
            .is_empty());
        h[1].take_animal(9).unwrap();
        let result = step_neighborhood(&mut h, &e, &[trail(0, 1)]).unwrap();
        assert_eq!(result.movements[0].to, 1);
        assert_eq!(h[1].stock.water, 1);
    }

    #[test]
    fn familiar_leader_guides_herd_but_never_overrides_hazard() {
        let mut h = [Habitat::at(1), Habitat::at(2)];
        let mut e = [env(), env()];
        for (_, c) in &mut e {
            c.social.insert(30, Sociality::Herd);
        }
        for id in 1..=3 {
            h[0].add_animal(Animal::new(1, id, 30).unwrap()).unwrap();
        }
        assert_eq!(h[0].herd_leader(30), None);
        for _ in 0..3 {
            step_neighborhood(&mut h, &e, &[]).unwrap();
        }
        let leader = h[0].herd_leader(30).unwrap();
        let follower = if leader == 1 { 2 } else { 1 };
        let other = 6 - leader - follower;
        for a in &mut h[0].animals {
            a.hunger = 0;
            a.thirst = if a.id == leader { 55 } else { 0 };
            a.choose(Action::Watch, 2);
            if a.id == other {
                a.remember_threat(2);
            }
        }
        h[1].stock.water = 1;
        let mut crowded = h.clone();
        for id in 100..163 {
            crowded[1]
                .add_animal(Animal::new(6, id, 31).unwrap())
                .unwrap();
        }
        let arrivals = step_neighborhood(&mut crowded, &e, &[trail(0, 1)]).unwrap();
        assert_eq!(arrivals.movements.len(), 1);
        assert_eq!(arrivals.movements[0].animal, leader);
        assert!(crowded[0].animal(follower).is_some());
        let mut copy: [Habitat; 2] =
            serde_json::from_slice(&serde_json::to_vec(&h).unwrap()).unwrap();
        let r = step_neighborhood(&mut h, &e, &[trail(0, 1)]).unwrap();
        assert_eq!(r, step_neighborhood(&mut copy, &e, &[trail(0, 1)]).unwrap());
        assert_eq!(h, copy);
        assert_eq!(h[1].animal(follower).unwrap().action(), Action::Follow);
        assert!(h[0].animal(other).is_some());
        assert!(h[1].animal(follower).unwrap().familiarity(leader) >= 10);
        h[1].take_animal(leader).unwrap();
        assert!(h[1].herd_leader(30).is_none());
        h[1].stock.water = 100;
        h[1].add_plant(Plant::new(1, 250, 100).unwrap()).unwrap();
        e[1].1.forage.insert((30, 250));
        for _ in 0..84 {
            step_neighborhood(&mut h, &e, &[]).unwrap();
        }
        assert!(h[1].animal(follower).unwrap().health() > 0);
        assert_eq!(h[1].animal(follower).unwrap().familiarity(leader), 0);
    }
    #[test]
    fn territorial_and_seasonal_pressure_change_destinations() {
        let mut h = [Habitat::at(1), Habitat::at(2), Habitat::at(3)];
        let mut e = [env(), env(), env()];
        for (_, c) in &mut e {
            c.social.insert(30, Sociality::Territorial);
        }
        let mut a = Animal::new(7, 1, 30).unwrap();
        a.choose(Action::Seek, 2);
        h[0].add_animal(a).unwrap();
        h[1].add_animal(Animal::new(7, 2, 30).unwrap()).unwrap();
        e[1].1.seasonal.insert(30, 10);
        e[2].1.seasonal.insert(30, 5);
        let r = step_neighborhood(&mut h, &e, &[trail(0, 1), trail(0, 2)]).unwrap();
        assert_eq!(r.movements[0].to, 2);
        assert_eq!(h[2].animal(1).unwrap().familiarity(2), 0);
    }
    #[test]
    fn invalid_or_duplicate_neighborhood_is_atomic() {
        let mut h = [Habitat::default(), Habitat::default()];
        let a = Animal::new(1, 4, 30).unwrap();
        h[0].add_animal(a.clone()).unwrap();
        h[1].add_animal(a).unwrap();
        let before = h.clone();
        assert!(step_neighborhood(&mut h, &[env(), env()], &[]).is_none());
        assert_eq!(h, before);
        h[1].take_animal(4);
        h[1].tick = u64::MAX;
        let before = h.clone();
        assert!(step_neighborhood(&mut h, &[env(), env()], &[trail(0, 1)]).is_none());
        assert_eq!(h, before);
    }
}
