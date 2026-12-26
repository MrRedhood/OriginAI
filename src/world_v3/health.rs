//! Simple game-state health, injury, illness and treatment rules.
//! Fictional balancing values, not clinical or medical advice.
use super::*;
use crate::environment_v3::Weather;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HealthEffects {
    pub day: u32,
    pub hunger_damage: u8,
    pub thirst_damage: u8,
    pub exposure_damage: u8,
    pub injury_damage: u8,
    pub illness_damage: u8,
    pub new_injury: u8,
    pub new_illness: u8,
    pub injury_recovered: u8,
    pub illness_recovered: u8,
    pub health_recovered: u8,
    pub medicine_used: bool,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HealthState {
    injury: u8,
    illness: u8,
    effects: HealthEffects,
}
impl HealthState {
    pub(super) fn new(day: u32) -> Self {
        Self {
            effects: HealthEffects {
                day,
                ..Default::default()
            },
            ..Default::default()
        }
    }
    pub fn injury(&self) -> u8 {
        self.injury
    }
    pub fn illness(&self) -> u8 {
        self.illness
    }
    pub fn last_effects(&self) -> HealthEffects {
        self.effects
    }
    pub(super) fn needs_treatment(&self) -> bool {
        self.injury >= 24 || self.illness >= 24
    }
    pub(super) fn valid(&self, last_update: u32) -> bool {
        self.injury <= 100
            && self.illness <= 100
            && self.effects.day == last_update
            && self.effects.new_injury <= 24
            && self.effects.new_illness <= 20
            && self.effects.health_recovered <= 3
    }
}

#[derive(Clone, Copy)]
pub(super) struct HealthInputs {
    pub seed: u64,
    pub actor: u64,
    pub day: u32,
    pub health: u8,
    pub hunger: u8,
    pub thirst: u8,
    pub fatigue: u8,
    pub skill: u8,
    pub terrain: Terrain,
    pub weather: Weather,
    pub sheltered: bool,
    pub has_medicine: bool,
    pub water_risk: u8,
    pub disease_illness: u8,
    pub inundation: u8,
}
impl HealthState {
    /// One deterministic health transition per actor/day. Returns new general
    /// health and whether a single unit of the actor's medicine was consumed.
    pub(super) fn update(&mut self, i: HealthInputs) -> (u8, bool) {
        let randomness =
            mix(i.seed ^ i.actor.rotate_left(27) ^ u64::from(i.day) ^ 0x5c9e_83af_316b_47c2);
        let unsafe_ground = matches!(i.terrain, Terrain::Mountains | Terrain::Wetlands);
        let injury_risk = if i.sheltered {
            0
        } else {
            u64::from(unsafe_ground) * 2
                + u64::from(i.weather.storm) * 4
                + u64::from(i.fatigue >= 70)
        };
        let illness_risk = if i.sheltered {
            0
        } else {
            u64::from(i.weather.cold_exposure >= 20 || i.weather.heat_exposure >= 25)
                + u64::from(i.weather.rainfall_mm >= 30)
                + u64::from(i.terrain == Terrain::Wetlands)
                + u64::from(i.hunger > 0 || i.thirst > 0)
        };
        let illness_risk = illness_risk + u64::from(i.water_risk);
        let new_injury = if randomness % 100 < injury_risk {
            6 + ((randomness >> 16) % 17) as u8
        } else {
            0
        };
        let new_illness = if (randomness >> 7) % 100 < illness_risk {
            4 + ((randomness >> 33) % 15) as u8
        } else {
            0
        };
        let new_illness = new_illness.saturating_add(i.disease_illness).min(20);
        let extra_injury = i.inundation.min(3) * if i.sheltered { 1 } else { 3 };
        let new_injury = new_injury.saturating_add(extra_injury).min(24);
        self.injury = self.injury.saturating_add(new_injury).min(100);
        self.illness = self.illness.saturating_add(new_illness).min(100);
        let treated = i.has_medicine && self.needs_treatment() && i.health > 0;
        let fed = i.hunger == 0 && i.thirst == 0;
        let rest = i.fatigue <= 35;
        let natural_recovery = u8::from(fed && rest) + u8::from(fed && i.sheltered);
        let treatment_recovery = if treated { 10 + i.skill / 20 } else { 0 };
        let injury_recovered = self
            .injury
            .min(natural_recovery.saturating_add(treatment_recovery));
        let illness_recovered = self
            .illness
            .min(natural_recovery.saturating_add(treatment_recovery));
        self.injury -= injury_recovered;
        self.illness -= illness_recovered;
        let hunger_damage = 3u8.saturating_mul(i.hunger);
        let thirst_damage = 8u8.saturating_mul(i.thirst);
        let exposure_damage = i.weather.exposure_damage(i.sheltered);
        let injury_damage = self.injury / 32;
        let illness_damage = self.illness / 24;
        let total = u16::from(hunger_damage)
            + u16::from(thirst_damage)
            + u16::from(exposure_damage)
            + u16::from(injury_damage)
            + u16::from(illness_damage);
        let after_damage = i.health.saturating_sub(total.min(100) as u8);
        // A lethal state is not revived by a same-day recovery event.
        let heal_cap = if after_damage > 0 && fed && self.injury < 40 && self.illness < 40 {
            2 + u8::from(i.sheltered)
        } else {
            0
        };
        let health_recovered = heal_cap.min(100 - after_damage);
        self.effects = HealthEffects {
            day: i.day,
            hunger_damage,
            thirst_damage,
            exposure_damage,
            injury_damage,
            illness_damage,
            new_injury,
            new_illness,
            injury_recovered,
            illness_recovered,
            health_recovered,
            medicine_used: treated,
        };
        (after_damage + health_recovered, treated)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn treatment_uses_owned_medicine_and_updates_cause_record() {
        let mut w = WorldV3::canonical(7);
        let e = w.entities.get_mut(&1).unwrap();
        e.medical.injury = 45;
        e.medical.illness = 28;
        w.gather(1, Resource::Medicine, 1).unwrap();
        let before = w.entity(1).unwrap().medical.injury();
        w.advance(1, 1).unwrap();
        let e = w.entity(1).unwrap();
        assert!(e.medical.injury() < before);
        assert_eq!(e.inventory(Resource::Medicine), 0);
        assert_eq!(w.consumed[Resource::Medicine.index()], 1);
        assert!(e.medical.last_effects().medicine_used);
        assert_eq!(e.medical.last_effects().day, 1);
        let resumed = WorldV3::from_json(&w.to_json().unwrap()).unwrap();
        assert_eq!(resumed.hash().unwrap(), w.hash().unwrap());
    }
    #[test]
    fn severe_hunger_cannot_be_healed_after_lethal_damage() {
        let mut s = HealthState::default();
        let weather = weather_for(7, Position::ORIGIN.chunk(), 1);
        let (hp, _) = s.update(HealthInputs {
            seed: 7,
            actor: 1,
            day: 1,
            health: 8,
            hunger: 4,
            thirst: 2,
            fatigue: 0,
            skill: 100,
            terrain: Terrain::Plains,
            weather,
            sheltered: true,
            has_medicine: true,
            water_risk: 0,
            disease_illness: 0,
            inundation: 0,
        });
        assert_eq!(hp, 0);
        assert_eq!(s.last_effects().health_recovered, 0);
        assert_eq!(s.last_effects().hunger_damage, 12);
        assert_eq!(s.last_effects().thirst_damage, 16);
    }
    #[test]
    fn local_inundation_actually_injures_and_shelter_reduces_extra_damage() {
        let i = HealthInputs {
            seed: 7,
            actor: 1,
            day: 1,
            health: 100,
            hunger: 0,
            thirst: 0,
            fatigue: 0,
            skill: 0,
            terrain: Terrain::Coast,
            weather: weather_for(7, Position::ORIGIN.chunk(), 1),
            sheltered: true,
            has_medicine: false,
            water_risk: 0,
            disease_illness: 0,
            inundation: 0,
        };
        let mut a = HealthState::default();
        let mut b = a.clone();
        a.update(i);
        b.update(HealthInputs { inundation: 3, ..i });
        assert_eq!(a.last_effects().new_injury, 0);
        assert_eq!(b.last_effects().new_injury, 3);
        let mut open = HealthState::default();
        let mut flood = open.clone();
        open.update(HealthInputs {
            sheltered: false,
            ..i
        });
        flood.update(HealthInputs {
            sheltered: false,
            inundation: 3,
            ..i
        });
        assert!(flood.last_effects().new_injury > open.last_effects().new_injury);
    }
}
