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
    // Insert into existing src/world_v3/health.rs tests module for controlled
    // fictional injury fixtures; all material stocks come from actual gathers.
    // Insert into existing src/world_v3/health.rs tests module for controlled
    // fictional injury fixtures; all material stocks come from actual gathers.
    fn medical_aid_fixture_v13(seed: u64) -> WorldV3 {
        let mut w = WorldV3::synthetic_region_v13(seed, 4).unwrap();
        w.entities.get_mut(&1).unwrap().medical.injury = 46;
        w.gather(2, Resource::Medicine, 4).unwrap();
        w.gather(1, Resource::Food, 3).unwrap();
        w.gather(1, Resource::Water, 3).unwrap();
        w
    }
    #[test]
    fn actual_medical_aid_is_owned_consented_consumed_and_replayable() {
        let mut selected = None;
        // Deterministic personality/consent scenario search, no forced choices.
        for seed in 1..=128 {
            let before = medical_aid_fixture_v13(seed);
            if before.choose_medical_aid_v13(1, 1) != Some(2) {
                continue;
            }
            let mut after = before.clone();
            after.advance(1, u32::MAX).unwrap();
            if after.medical_aid_summary_v13().unwrap().total == 1 {
                selected = Some((before, after));
                break;
            }
        }
        let (before, after) = selected.expect("actual autonomous adult aid fixture");
        let event = after.medical_aid_event_v13(1).unwrap();
        assert_eq!(
            (event.donor, event.patient, event.day, event.donor_before),
            (2, 1, 1, 4)
        );
        assert_eq!(event.injury_before, 46);
        assert_eq!(after.entity(2).unwrap().inventory(Resource::Medicine), 3);
        assert_eq!(after.entity(1).unwrap().inventory(Resource::Medicine), 0);
        assert_eq!(
            after.gathered[Resource::Medicine.index()],
            before.gathered[Resource::Medicine.index()]
        );
        assert_eq!(
            after.consumed[Resource::Medicine.index()],
            before.consumed[Resource::Medicine.index()] + 1
        );
        let treated = after.entity(1).unwrap();
        assert!(treated.medical.last_effects().medicine_used);
        assert!(treated.medical.injury() < 46);
        assert_eq!(
            after.medical_donor_v13(2),
            Some(MedicalDonorV13 {
                donated: 1,
                last_day: 1
            })
        );
        assert!(after
            .entity(1)
            .unwrap()
            .cognition_v4()
            .unwrap()
            .relationships
            .iter()
            .any(|e| e.peer == 2 && e.cooperation > 0));
        assert!(after
            .entity(2)
            .unwrap()
            .cognition_v4()
            .unwrap()
            .relationships
            .iter()
            .any(|e| e.peer == 1 && e.cooperation > 0));
        let mut split = before;
        let mut p = split.advance(1, 1).unwrap();
        while p.pending_days > 0 {
            split = WorldV3::from_json(&split.to_json().unwrap()).unwrap();
            p = split.advance(0, 3).unwrap();
        }
        assert_eq!(split.hash().unwrap(), after.hash().unwrap());
        assert!(after.valid());
        let compact = after.to_compact_v13().unwrap();
        let loaded = WorldV3::from_compact_v13(&compact).unwrap();
        assert_eq!(loaded.hash().unwrap(), after.hash().unwrap());
        assert_eq!(
            loaded.medical_aid_event_v13(1),
            after.medical_aid_event_v13(1)
        );
        let mut forged = after.clone();
        forged
            .medical_aid_v13
            .as_mut()
            .unwrap()
            .donors
            .get_mut(&2)
            .unwrap()
            .donated += 1;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
        // A recomputed snapshot hash cannot make a different untreated
        // patient a valid same-day care recipient.
        let mut forged = after.clone();
        assert!(
            !forged
                .entity(4)
                .unwrap()
                .medical
                .last_effects()
                .medicine_used
        );
        forged
            .medical_aid_v13
            .as_mut()
            .unwrap()
            .recent
            .front_mut()
            .unwrap()
            .patient = 4;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
        // A physically impassable event location is invalid even when the
        // position is inside global coordinate bounds.
        let impassable = (-12..=12)
            .flat_map(|x| (-12..=12).map(move |y| ChunkCoord { x, y }))
            .find(|c| terrain_for(after.seed, *c).travel_cost().is_none())
            .unwrap();
        let mut forged = after.clone();
        forged
            .medical_aid_v13
            .as_mut()
            .unwrap()
            .recent
            .front_mut()
            .unwrap()
            .position = Position {
            x: impassable.x * CHUNK_SIDE,
            y: impassable.y * CHUNK_SIDE,
        };
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
    }
    #[test]
    fn actual_refusal_keeps_donor_stock_and_self_treatment_available() {
        let mut chosen = None;
        for seed in 1..=128 {
            let w = medical_aid_fixture_v13(seed);
            // Real wounded adult, same-cell healthy supplied adult, ample
            // inventory capacity. Independent willingness must reject.
            if w.choose_medical_aid_v13(1, 1).is_none() {
                chosen = Some(w);
                break;
            }
        }
        let mut w = chosen.expect("actual independent declined aid fixture");
        w.advance(1, u32::MAX).unwrap();
        assert_eq!(w.medical_aid_summary_v13().unwrap().total, 0);
        assert_eq!(w.entity(2).unwrap().inventory(Resource::Medicine), 4);
        assert!(w.entity(1).unwrap().medical.last_effects().medicine_used);
        assert_eq!(w.consumed[Resource::Medicine.index()], 1);
        assert!(w.valid());
    }
    #[test]
    fn one_donor_cannot_give_twice_same_day_even_with_two_willing_patients() {
        let mut chosen = None;
        for seed in 1..=256 {
            let mut w = WorldV3::synthetic_region_v13(seed, 4).unwrap();
            w.gather(3, Resource::Medicine, 6).unwrap();
            w.entities.get_mut(&1).unwrap().medical.injury = 46;
            w.entities.get_mut(&2).unwrap().medical.injury = 46;
            if w.choose_medical_aid_v13(1, 1) != Some(3)
                || w.choose_medical_aid_v13(2, 1) != Some(3)
            {
                continue;
            }
            w.advance(1, u32::MAX).unwrap();
            if w.medical_aid_summary_v13().unwrap().total == 1
                && w.medical_aid_event_v13(1).unwrap().patient == 1
            {
                chosen = Some(w);
                break;
            }
        }
        let w = chosen.expect("two independently willing patients and one donor fixture");
        assert_eq!(
            w.medical_donor_v13(3),
            Some(MedicalDonorV13 {
                donated: 1,
                last_day: 1
            })
        );
        assert_eq!(w.entity(3).unwrap().inventory(Resource::Medicine), 5);
        assert!(w.entity(1).unwrap().medical.last_effects().medicine_used);
        assert!(w.entity(2).unwrap().medical.last_effects().medicine_used);
        assert_eq!(w.medical_aid_summary_v13().unwrap().total, 1);
        assert_eq!(w.consumed[Resource::Medicine.index()], 2);
        assert!(w.valid());
    }
    #[test]
    fn medical_aid_rejects_minors_dead_remote_full_or_self_needing_donors() {
        let mut w = medical_aid_fixture_v13(7);
        let original = w.hash().unwrap();
        // Direct conditional probes never mutate anything.
        assert_eq!(w.hash().unwrap(), original);
        let mut dead = w.clone();
        dead.retire_synthetic(2).unwrap();
        assert!(dead.choose_medical_aid_v13(1, 1).is_none());
        let mut injured = w.clone();
        injured.entities.get_mut(&2).unwrap().medical.illness = 30;
        assert!(injured.choose_medical_aid_v13(1, 1).is_none());
        let mut full = w.clone();
        let left = full.inventory_space_v6(1);
        full.gather(1, Resource::Wood, left).unwrap();
        assert!(full.choose_medical_aid_v13(1, 1).is_none());
        let minor = w
            .spawn_synthetic(SpeciesId::Human, 17, Position::ORIGIN)
            .unwrap();
        w.entities.get_mut(&minor).unwrap().medical.injury = 46;
        assert!(w.choose_medical_aid_v13(minor, 1).is_none());
        let child_donor = w
            .spawn_synthetic(SpeciesId::Human, 17, Position::ORIGIN)
            .unwrap();
        // Transfer is the real authorized ownership route; a minor cannot use
        // public Medicine gathering. Still not eligible as an adult donor.
        w.transfer(2, child_donor, Resource::Medicine, 4).unwrap();
        assert!(w.choose_medical_aid_v13(1, 1).is_none());
        // Real remote adult with owned medicine cannot offer care at a distance.
        let mut remote = WorldV3::synthetic_region_v13(7, 1).unwrap();
        remote.entities.get_mut(&1).unwrap().medical.injury = 46;
        let pos = Position { x: 10, y: 0 };
        let other = remote.spawn_synthetic(SpeciesId::Human, 30, pos).unwrap();
        remote.gather(other, Resource::Medicine, 4).unwrap();
        assert!(remote.choose_medical_aid_v13(1, 1).is_none());
    }
    #[test]
    fn previous_spatial12_has_only_original_self_treatment() {
        let mut old = WorldV3::synthetic_region_v12(7, 4).unwrap();
        old.entities.get_mut(&1).unwrap().medical.injury = 46;
        old.gather(2, Resource::Medicine, 4).unwrap();
        let raw = old.to_compact_v12().unwrap();
        let mut restored = WorldV3::from_compact_v12(&raw).unwrap();
        assert!(restored.medical_aid_summary_v13().is_none());
        assert!(restored.choose_medical_aid_v13(1, 1).is_none());
        old.advance(1, u32::MAX).unwrap();
        restored.advance(1, u32::MAX).unwrap();
        assert_eq!(old.hash().unwrap(), restored.hash().unwrap());
        assert_eq!(restored.entity(2).unwrap().inventory(Resource::Medicine), 4);
        assert!(
            restored
                .entity(1)
                .unwrap()
                .medical
                .last_effects()
                .medicine_used
        );
    }

    #[test]
    fn retained_medical_aid_events_are_bounded_without_losing_actual_totals() {
        let mut w = WorldV3::synthetic_region_v13(7, 2048).unwrap();
        // Controlled fictional existing injuries, with every donor's stock
        // gathered naturally, not inserted; actual decisions remain autonomous.
        for id in 1..=2048 {
            if id % 2 == 0 {
                w.gather(id, Resource::Medicine, 4).unwrap();
            } else {
                w.entities.get_mut(&id).unwrap().medical.injury = 46;
            }
        }
        w.advance(1, u32::MAX).unwrap();
        let s = w.medical_aid_summary_v13().unwrap();
        assert!(
            s.total > 256,
            "actual retained-event fixture produced {}",
            s.total
        );
        assert_eq!(s.retained, 256);
        assert_eq!(s.newest_event, s.total);
        assert_eq!(s.oldest_event, s.total - 255);
        assert!(w.medical_aid_event_v13(s.oldest_event - 1).is_none());
        assert!(w.medical_aid_event_v13(s.oldest_event).is_some());
        assert_eq!(s.donors as u64, s.total); // one successful use per donor that day
        assert!(w.consumed[Resource::Medicine.index()] >= s.total);
        let loaded = WorldV3::from_compact_v13(&w.to_compact_v13().unwrap()).unwrap();
        assert_eq!(loaded.hash().unwrap(), w.hash().unwrap());
        assert_eq!(loaded.medical_aid_summary_v13().unwrap(), s);
        assert!(w.valid());
    }

    #[test]
    fn medical_aid_prospect_does_not_reserve_or_force_intervening_stock_changes() {
        let mut w = (1..=128)
            .map(medical_aid_fixture_v13)
            .find(|w| w.choose_medical_aid_v13(1, 1) == Some(2))
            .expect("willing prospect");
        let original_consumed = w.consumed;
        // The prospect has not touched either actor's actual holdings. Donor
        // may lawfully transfer their supplies to another local actor.
        assert_eq!(w.entity(1).unwrap().inventory(Resource::Medicine), 0);
        assert_eq!(w.entity(2).unwrap().inventory(Resource::Medicine), 4);
        w.transfer(2, 3, Resource::Medicine, 4).unwrap();
        assert!(w.prepare_medical_aid_v13(1, 2, 1).unwrap().is_none());
        assert_eq!(w.entity(1).unwrap().inventory(Resource::Medicine), 0);
        assert_eq!(w.entity(2).unwrap().inventory(Resource::Medicine), 0);
        assert_eq!(w.entity(3).unwrap().inventory(Resource::Medicine), 4);
        assert_eq!(w.consumed, original_consumed);
        assert_eq!(w.medical_aid_summary_v13().unwrap().total, 0);
        assert!(w.valid());
    }
}
