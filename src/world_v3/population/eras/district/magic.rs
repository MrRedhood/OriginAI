//! District magic. Only shifts at open, staffed sites count. Research and newly
//! charged reserves become usable the following day. No per-frame random rolls.
use super::*;
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Realistic,
    #[default]
    LowFantasy,
    HighFantasy,
}
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Magic {
    pub mode: Mode,
    pub research: u16,
    pub mana: u16,
    pub strain: u16,
    pub ward_days: u16,
    pub spirits: u16,
    pub elixirs: u16,
}
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Effects {
    pub healing: u64,
    pub food: u64,
    pub water: u64,
    pub tools: u64,
    pub brewed: u64,
    pub spent: u16,
    pub surge: bool,
    pub summoned: u16,
    pub wards: u16,
}
impl Magic {
    pub fn new(mode: Mode) -> Self {
        Self {
            mode,
            ..Self::default()
        }
    }
    pub fn threshold(self) -> u16 {
        if self.mode == Mode::HighFantasy {
            4
        } else {
            16
        }
    }
    pub fn allows(self, id: u16) -> bool {
        id < 664
            || (self.mode != Mode::Realistic && (id <= 665 || self.research >= self.threshold()))
    }
    fn cap(self) -> u16 {
        if self.mode == Mode::HighFantasy {
            240
        } else {
            60
        }
    }
    pub(super) fn valid(self) -> bool {
        self.research <= self.threshold()
            && self.mana <= self.cap()
            && self.strain < 60
            && self.ward_days <= 7
            && self.spirits <= 8
            && self.elixirs <= 32
            && (self.allows(666)
                || self
                    == Self {
                        research: self.research,
                        ..Self::new(self.mode)
                    }
                    && (self.mode != Mode::Realistic || self.research == 0))
    }
    fn spend(&mut self, cost: u16, e: &mut Effects) -> bool {
        if self.mana < cost {
            return false;
        }
        self.mana -= cost;
        e.spent += cost;
        true
    }
    pub(super) fn advance(
        &mut self,
        day: u128,
        staff: [u32; 9],
        workers: [u64; 4],
        spare_water: u64,
        patients: u64,
    ) -> Effects {
        let mut e = Effects::default();
        if self.mode == Mode::Realistic {
            return e;
        }
        let [scholar, observer, healer, druid, water, smith, guard, keeper, brewer] = staff;
        if !self.allows(666) {
            self.research =
                (u32::from(self.research) + scholar + observer).min(self.threshold().into()) as u16;
            return e;
        }
        self.strain = self.strain.saturating_sub(3);
        if guard == 0 {
            self.ward_days = 0
        }
        if guard > 0 && self.ward_days == 0 && self.strain >= 12 && self.spend(5, &mut e) {
            self.ward_days = 7;
            e.wards = 1;
        }
        for _ in 0..u64::from(healer).min(patients) {
            if self.elixirs > 0 {
                self.elixirs -= 1
            } else if !self.spend(3, &mut e) {
                break;
            }
            e.healing += 1;
        }
        // Rotate non-emergency priorities so scarce mana does not always go to crops.
        for k in 0..5 {
            match (day + k) % 5 {
                0 => {
                    while e.food / 3 < workers[0].min(druid.into()) && self.spend(3, &mut e) {
                        e.food += 3
                    }
                }
                1 => {
                    while e.water / 4 < u64::from(water) && self.spend(4, &mut e) {
                        e.water += 4
                    }
                }
                2 => {
                    while e.tools < workers[2].min(smith.into()) && self.spend(4, &mut e) {
                        e.tools += 1
                    }
                }
                3 => {
                    if keeper > 0 && workers[3] > 0 && self.spirits < 8 && self.spend(6, &mut e) {
                        self.spirits += 1;
                        e.summoned = 1
                    }
                }
                _ => {
                    while e.brewed < spare_water.min(brewer.into())
                        && self.elixirs < 32
                        && self.spend(2, &mut e)
                    {
                        self.elixirs += 1;
                        e.brewed += 1
                    }
                }
            }
        }
        if keeper == 0 || workers[3] == 0 {
            self.spirits = self.spirits.saturating_sub(1)
        } else {
            e.food += workers[3].min(self.spirits.into());
        }
        self.strain += if self.ward_days > 0 {
            e.spent / 4
        } else {
            e.spent
        };
        self.ward_days = self.ward_days.saturating_sub(1);
        let rate = if self.mode == Mode::HighFantasy {
            12
        } else {
            4
        };
        self.mana = (u32::from(self.mana) + observer * rate).min(self.cap().into()) as u16;
        if self.strain >= 60 {
            e.surge = true;
            self.mana /= 2;
            self.spirits = 0;
            self.strain = 0
        }
        e
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discovery_budget_and_all_spells() {
        let mut m = Magic::default();
        let mut staff = [2; 9];
        staff[0] = 16;
        assert_eq!(m.advance(1, staff, [2; 4], 2, 2), Effects::default());
        assert!(m.allows(672));
        for d in 2..10 {
            m.advance(d, [0, 2, 0, 0, 0, 0, 0, 0, 0], [0; 4], 0, 0);
        }
        assert_eq!(m.mana, 60);
        m.strain = 20;
        let e = m.advance(10, staff, [2; 4], 1, 2);
        assert_eq!(
            (e.healing, e.food, e.water, e.tools, e.brewed, e.summoned, e.wards),
            (2, 7, 8, 2, 1, 1, 1)
        );
        assert_eq!(m.mana, 60 - e.spent + 8);
        assert!(m.valid());
        assert_eq!(m.advance(11, [0; 9], [2; 4], 1, 2), Effects::default());
        assert_eq!(m.spirits, 0);
    }
    #[test]
    fn mode_and_overload() {
        let mut m = Magic::new(Mode::Realistic);
        assert!(!m.allows(664));
        assert_eq!(m.advance(1, [1; 9], [1; 4], 1, 1), Effects::default());
        let mut h = Magic::new(Mode::HighFantasy);
        h.advance(1, [4; 9], [0; 4], 0, 0);
        h.advance(2, [0, 20, 0, 0, 0, 0, 0, 0, 0], [0; 4], 0, 0);
        let e = h.advance(3, [0, 0, 0, 0, 20, 0, 0, 0, 0], [0; 4], 0, 0);
        assert!(e.surge && h.mana == 80 && h.valid());
    }
}
