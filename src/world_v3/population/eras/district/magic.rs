//! District research and spell resolution. Staff count comes from completed, open
//! sites after commuting. New knowledge and mana become available next day.
use super::*;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
pub struct Spell {
    pub id: u16,
    pub name: &'static str,
    pub role: u16,
    pub effect: &'static str,
    pub research: u16,
    pub technology: u16,
    pub cost: u16,
    pub power: u16,
    pub interval: u8,
}
pub fn spells() -> &'static [Spell] {
    static TABLE: OnceLock<Vec<Spell>> = OnceLock::new();
    TABLE.get_or_init(|| {
        include_str!("spells.psv")
            .lines()
            .map(|line| {
                let f: Vec<_> = line.split('|').collect();
                let n = |i: usize| f[i].parse::<u16>().unwrap();
                Spell {
                    id: n(0),
                    name: f[1],
                    role: n(2),
                    effect: f[3],
                    research: n(4),
                    technology: n(5),
                    cost: n(6),
                    power: n(7),
                    interval: f[8].parse().unwrap(),
                }
            })
            .collect()
    })
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Legacy {
    Realistic,
    LowFantasy,
    HighFantasy,
}
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Magic {
    #[serde(rename = "mode", skip_serializing)]
    pub(super) old: Option<Legacy>,
    pub research: u16,
    pub technology: u16,
    pub mana: u16,
    pub strain: u16,
    pub ward_days: u16,
    pub spirits: u16,
    pub elixirs: u16,
    pub rift: u16,
    pub cooldown: [[u8; 27]; 2],
}
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Effects {
    pub healing: u64,
    pub food: u64,
    pub water: u64,
    pub tools: u64,
    pub timber: u64,
    pub brewed: u64,
    pub spent: u16,
    pub surge: bool,
    pub summoned: u16,
    pub wards: u16,
    pub damage: u16,
    pub casts: [[u16; 27]; 2],
}
#[derive(Default)]
pub(super) struct Shifts {
    pub casters: [[u32; 27]; 2],
    pub scientists: u32,
}
impl Magic {
    pub fn allows(self, id: u16) -> bool {
        if id < 664 {
            return true;
        }
        spells()
            .get(usize::from(id - 664) * 4)
            .is_some_and(|s| self.unlocked(s))
    }
    pub fn unlocked(&self, s: &Spell) -> bool {
        self.research >= s.research && self.technology >= s.technology
    }
    // Validate the old schema before widening its limits or discarding its mode.
    pub(super) fn valid_legacy(self, mode: Legacy) -> bool {
        let (threshold, cap) = if mode == Legacy::HighFantasy {
            (4, 240)
        } else {
            (16, 60)
        };
        self.research <= threshold
            && self.mana <= cap
            && self.strain < 60
            && self.ward_days <= 7
            && self.spirits <= 8
            && self.elixirs <= 32
            && self.technology == 0
            && self.rift == 0
            && self.cooldown.iter().flatten().all(|&c| c == 0)
            && (mode != Legacy::Realistic || self.research == 0)
            && ((mode != Legacy::Realistic && self.research >= threshold)
                || (self.mana == 0
                    && self.strain == 0
                    && self.ward_days == 0
                    && self.spirits == 0
                    && self.elixirs == 0))
    }
    pub(super) fn valid(self) -> bool {
        self.research <= 224
            && self.technology <= 80
            && self.mana <= 240
            && self.strain < 60
            && self.ward_days <= 8
            && self.spirits <= 8
            && self.elixirs <= 32
            && self.rift <= 120
            && self.cooldown.iter().flatten().all(|&c| c <= 5)
    }
    pub(super) fn advance(
        &mut self,
        day: u128,
        staff: Shifts,
        workers: [u64; 4],
        spare_water: u64,
        patients: u64,
    ) -> Effects {
        let mut e = Effects::default();
        let mut study = 0u16;
        let mut charge = 0u16;
        let mut tech = staff.scientists.min(80) as u16;
        let mut tended = false;
        let mut protected = false;
        self.strain = self.strain.saturating_sub(3);
        // One coordinated cast per profession. Rotate priority when supplies are scarce.
        for k in 0..54 {
            let i = ((day % 54) as usize + k) % 54;
            let count = staff.casters[i / 27][i % 27].min(8) as u16;
            let cd = &mut self.cooldown[i / 27][i % 27];
            if count > 0 {
                match spells()[4 * i].effect {
                    "spirit" => tended = true,
                    "ward" => protected = true,
                    _ => (),
                }
            }
            if *cd > 0 {
                *cd -= 1;
                continue;
            }
            if count == 0 {
                continue;
            }
            for s in spells()[4 * i..4 * i + 4].iter().rev() {
                if !self.unlocked(s) {
                    continue;
                }
                let power = s.power + count - 1;
                let p = u64::from(power);
                let dose = s.effect == "heal" && self.elixirs > 0;
                let cost = if dose { 0 } else { s.cost };
                if cost > self.mana {
                    continue;
                }
                match s.effect {
                    "study" if self.research < 224 => study += power,
                    "study" if self.mana + charge < 240 => charge += power,
                    "mana" if self.mana + charge < 240 => charge += power * 3,
                    "tech" if self.technology < 80 => tech += power,
                    "tech" if self.mana + charge < 240 => charge += power,
                    "food" if workers[0] > 0 => e.food += p.min(workers[0] * 4),
                    "water" => e.water += p * 2,
                    "tools" if workers[2] > 0 => e.tools += p.min(workers[2] * 2),
                    "wood" if workers[3] > 0 => e.timber += p.min(workers[3] * 2),
                    "brew" if e.brewed < spare_water && self.elixirs < 32 => {
                        let n = p
                            .min(spare_water - e.brewed)
                            .min((32 - self.elixirs).into());
                        self.elixirs += n as u16;
                        e.brewed += n;
                    }
                    "heal" if e.healing < patients => {
                        e.healing += p.min(patients - e.healing);
                        if dose {
                            self.elixirs -= 1
                        }
                    }
                    "ward" if self.ward_days == 0 && (self.strain >= 12 || self.rift > 0) => {
                        self.ward_days = power.min(8);
                        e.wards += 1
                    }
                    "cleanse" if self.strain > 0 => {
                        self.strain = self.strain.saturating_sub(power * 2)
                    }
                    "spirit" if workers[3] > 0 && self.spirits < 8 => {
                        let n = power.min(8 - self.spirits);
                        self.spirits += n;
                        e.summoned += n
                    }
                    "strike" if self.rift > 0 => {
                        let hit = self.rift.min(power * 3);
                        self.rift -= hit;
                        e.damage += hit
                    }
                    _ => continue,
                }
                self.mana -= cost;
                e.spent += cost;
                self.cooldown[i / 27][i % 27] = s.interval - 1;
                e.casts[i / 27][i % 27] = s.id;
                break;
            }
        }
        if !protected {
            self.ward_days = 0
        }
        if !tended || workers[3] == 0 {
            self.spirits = self.spirits.saturating_sub(1)
        } else if self.rift > 0 {
            let hit = self.rift.min(self.spirits);
            self.rift -= hit;
            e.damage += hit
        } else {
            e.food += workers[3].min(self.spirits.into())
        }
        self.strain += if self.ward_days > 0 {
            e.spent / 4
        } else {
            e.spent
        };
        self.ward_days = self.ward_days.saturating_sub(1);
        self.research = (self.research + study).min(224);
        self.technology = (self.technology + tech).min(80);
        self.mana = (self.mana + charge).min(240);
        if self.strain >= 60 {
            e.surge = true;
            self.mana /= 2;
            self.spirits = 0;
            self.strain = 0;
            self.rift = (self.rift + 30).min(120);
        }
        if self.rift > 0 {
            self.mana = self.mana.saturating_sub(self.rift.div_ceil(10));
            self.rift -= 1
        }
        e
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_spell_can_cast() {
        let mut names = std::collections::BTreeSet::new();
        assert_eq!(spells().len(), 216);
        for (i, s) in spells().iter().enumerate() {
            assert!(names.insert(s.name));
            assert_eq!(usize::from(s.id), i + 1);
            assert_eq!(usize::from(s.role), 664 + i / 4);
            let mut m = Magic {
                research: s.research,
                technology: s.technology,
                mana: 80,
                strain: 18,
                rift: 20,
                ..Magic::default()
            };

            let mut shifts = Shifts::default();
            shifts.casters[i / 4 / 27][i / 4 % 27] = 1;
            let e = m.advance(1, shifts, [8; 4], 8, 8);
            assert_eq!(e.casts[i / 4 / 27][i / 4 % 27], s.id, "{}", s.name);
            assert!(m.valid());
        }
    }
    #[test]
    fn no_free_casts() {
        let mut m = Magic::default();
        assert!(m.allows(664) && !m.allows(668));
        let mut shifts = Shifts::default();
        shifts.casters[0][4] = 4;
        assert_eq!(m.advance(1, shifts, [5; 4], 8, 8), Effects::default());
        assert_eq!(
            m.advance(2, Shifts::default(), [5; 4], 8, 8),
            Effects::default()
        );
    }
}
