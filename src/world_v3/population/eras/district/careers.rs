//! A site is an OriginFall BUILD instance. Distances follow a supplied walking
//! route from the district hub to its entrance. Site definitions are never slots.
use super::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::OnceLock,
};
pub const CATALOG: &str = include_str!("professions.psv");
#[derive(Debug, Serialize)]
pub struct Profession {
    pub id: u16,
    pub name: &'static str,
    pub sector: &'static str,
    pub workplaces: Vec<&'static str>,
}
pub fn professions() -> &'static [Profession] {
    static ALL: OnceLock<Vec<Profession>> = OnceLock::new();
    ALL.get_or_init(|| {
        CATALOG
            .lines()
            .map(|line| {
                let mut f = line.split('|');
                Profession {
                    id: f.next().unwrap().parse().unwrap(),
                    name: f.next().unwrap(),
                    sector: f.next().unwrap(),
                    workplaces: f.next().unwrap().split(',').collect(),
                }
            })
            .collect()
    })
}
pub fn profession(id: u16) -> Option<&'static Profession> {
    professions().get(usize::from(id.checked_sub(1)?))
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Post {
    pub building: u32,
    pub definition: String,
    pub profession: u16,
    pub places: u16,
    pub meters: u16,
    pub open: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Outbound,
    Working,
    Returning,
    Home,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Contract {
    pub post: u16,
    pub progress: u16,
    pub shifts: u16,
    pub phase: Phase,
    pub tenure: u16,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Workforce {
    #[serde(default = "legacy", skip_serializing_if = "is_legacy")]
    pub(super) magic: magic::Magic,
    pub(super) posts: Vec<Post>,
    pub(super) contracts: BTreeMap<usize, Contract>,
}
fn legacy() -> magic::Magic {
    magic::Magic::default()
}
fn is_legacy(m: &magic::Magic) -> bool {
    *m == legacy()
}
impl Workforce {
    pub(super) fn migrate(&mut self) -> Result<(), Stop> {
        let Some(old) = self.magic.old else {
            return Ok(());
        };
        if !self.magic.valid_legacy(old) {
            return Err(Stop::Corrupt);
        }
        // Pre-campus jobs cannot stay in ordinary buildings. Preserve other post indices via remapping.
        if self.posts.len() > 4096 {
            return Err(Stop::Corrupt);
        }
        let mut map = Vec::new();
        let mut n = 0;
        for p in &self.posts {
            if (664..=672).contains(&p.profession) {
                map.push(None)
            } else {
                map.push(Some(n));
                n += 1u16;
            }
        }
        if self
            .contracts
            .values()
            .any(|c| usize::from(c.post) >= map.len())
        {
            return Err(Stop::Corrupt);
        }
        self.magic.old = None;
        if old == magic::Legacy::HighFantasy && self.magic.research == 4 {
            self.magic.research = 16;
        }
        self.contracts.retain(|_, c| {
            if let Some(j) = map[usize::from(c.post)] {
                c.post = j;
                true
            } else {
                false
            }
        });
        self.posts.retain(|p| !(664..=672).contains(&p.profession));
        Ok(())
    }

    pub(super) fn legacy_save() -> Self {
        Self {
            magic: legacy(),
            ..Self::default()
        }
    }
    pub(super) fn empty(&self) -> bool {
        is_legacy(&self.magic) && self.posts.is_empty() && self.contracts.is_empty()
    }
    fn validate_posts(posts: &[Post]) -> bool {
        if posts.len() > 4096 {
            return false;
        }
        let mut sites = BTreeMap::new();
        let mut pairs = BTreeSet::new();
        posts.iter().all(|p| {
            let meta = (&p.definition, p.meters, p.open);
            (1..=99_999_999).contains(&p.building)
                && (1..=2000).contains(&p.meters)
                && p.places > 0
                && profession(p.profession)
                    .is_some_and(|r| r.workplaces.contains(&p.definition.as_str()))
                && pairs.insert((p.building, p.profession))
                && sites.insert(p.building, meta).is_none_or(|old| old == meta)
        })
    }
    pub(super) fn valid(&self, residents: &[Citizen]) -> bool {
        if !self.magic.valid()
            || self.posts.iter().any(|p| !self.magic.allows(p.profession))
            || !Self::validate_posts(&self.posts)
        {
            return false;
        }
        let mut staff = vec![0usize; self.posts.len()];
        for (&i, c) in &self.contracts {
            let Some(p) = self.posts.get(c.post as usize) else {
                return false;
            };
            staff[c.post as usize] += 1;
            if residents.get(i).is_none_or(|e| e.identity.age_years < 18)
                || c.progress > p.meters
                || c.shifts > c.tenure
                || c.tenure > 80 * 365
                || staff[c.post as usize] > usize::from(p.places)
                || (c.phase == Phase::Working && c.progress != p.meters)
                || (c.phase == Phase::Home && c.progress != 0)
            {
                return false;
            }
        }
        true
    }
    pub(super) fn plan(
        &mut self,
        people: &[Citizen],
        day: u128,
        plans: &mut [Action],
    ) -> (u64, u64) {
        let mut care = 0;
        let mut shifts = 0;
        if self.posts.is_empty() {
            return (0, 0);
        }
        let mut left: Vec<_> = self
            .posts
            .iter()
            .map(|p| if p.open { p.places } else { 0 })
            .collect();
        self.contracts.retain(|_, c| {
            let j = c.post as usize;
            if !self.posts[j].open && c.progress == 0 {
                return false;
            }
            left[j] = left[j].saturating_sub(1);
            true
        });
        let mut openings: Vec<_> = (0..left.len()).filter(|&i| left[i] > 0).collect();
        let offset = (day % people.len() as u128) as usize;
        for k in 0..people.len() {
            let i = (k + offset) % people.len();
            let citizen = &people[i];
            if citizen.identity.age_years < 18 {
                continue;
            }
            let tired = citizen.fatigue >= 65 || citizen.thirst >= 2 || citizen.hunger >= 3;
            if !tired && !openings.is_empty() && !self.contracts.contains_key(&i) {
                let start = mix(citizen.key ^ day as u64) as usize % openings.len();
                let mut best = None;
                for j in 0..openings.len().min(24) {
                    let pos = (start + j) % openings.len();
                    let p = &self.posts[openings[pos]];
                    let role = profession(p.profession).unwrap();
                    let t = &citizen.traits;
                    let aptitude = match role.sector {
                        "Care" | "Teach" => t.empathy,
                        "Grow" | "Food" => t.patience,
                        "Research" | "Digital" | "Arcane" => t.curiosity,
                        "Build" | "Power" => t.ambition,
                        "Trade" | "Culture" => t.sociability,
                        "Rescue" => t.courage,
                        "Nature" => t.independence,
                        "Logistics" => t.adaptability,
                        _ => t.cooperation,
                    };
                    let interest = mix(citizen.key ^ mix(u64::from(role.id))) % 90;
                    let score = i32::from(aptitude) + interest as i32 - i32::from(p.meters / 80);
                    if score >= 75 && best.is_none_or(|(s, _)| s < score) {
                        best = Some((score, pos))
                    }
                }
                if let Some((_, pos)) = best {
                    let post = openings[pos];
                    left[post] -= 1;
                    if left[post] == 0 {
                        openings.swap_remove(pos);
                    }
                    self.contracts.insert(
                        i,
                        Contract {
                            post: post as u16,
                            progress: 0,
                            shifts: 0,
                            phase: Phase::Home,
                            tenure: 0,
                        },
                    );
                }
            }
            let Some(c) = self.contracts.get_mut(&i) else {
                continue;
            };
            let p = &self.posts[c.post as usize];
            c.tenure += 1;
            // A return journey is finished even if a post reopens during travel.
            if !p.open
                || tired
                || c.phase == Phase::Returning
                || (day + citizen.identity.slot as u128) % 7 >= 5
            {
                c.progress = c.progress.saturating_sub(500);
                c.phase = if c.progress == 0 {
                    Phase::Home
                } else {
                    Phase::Returning
                };
            } else {
                c.progress = (c.progress + 500).min(p.meters);
                c.phase = if c.progress == p.meters {
                    Phase::Working
                } else {
                    Phase::Outbound
                };
                if c.phase == Phase::Working {
                    c.shifts += 1;
                    shifts += 1;
                    if p.profession < 664 && profession(p.profession).unwrap().sector == "Care" {
                        care += 1;
                    }
                }
            }
            if c.phase != Phase::Home || (!tired && p.open) {
                plans[i] = Action::Rest;
            }
        }
        (shifts, care)
    }
}
impl District {
    pub fn magic(&self) -> magic::Magic {
        self.workforce.magic
    }
    /// Post a vacancy, not a forced assignment. The same site can host multiple specialties.
    pub fn post(&mut self, post: Post) -> Result<(), Stop> {
        if !self.workforce.magic.allows(post.profession) {
            return Err(Stop::Invalid);
        }
        self.workforce.posts.push(post);
        if !Workforce::validate_posts(&self.workforce.posts) {
            self.workforce.posts.pop();
            return Err(Stop::Invalid);
        }
        Ok(())
    }
    pub fn set_workplace(&mut self, building: u32, open: bool) -> Result<(), Stop> {
        let mut found = false;
        for p in &mut self.workforce.posts {
            if p.building == building {
                p.open = open;
                found = true;
            }
        }
        if found {
            Ok(())
        } else {
            Err(Stop::Invalid)
        }
    }
    pub fn career(&self, offset: usize) -> Option<(&Post, &Contract)> {
        let c = self.workforce.contracts.get(&offset)?;
        Some((&self.workforce.posts[c.post as usize], c))
    }
    pub fn workplaces(&self) -> &[Post] {
        &self.workforce.posts
    }
}

#[cfg(test)]
mod tests {
    use super::super::linked::RegionalWorld;
    use super::*;
    use crate::world_v3::population::{Population, Stock};
    fn setup() -> RegionalWorld {
        let mut p = Population::synthetic(99, 801, 4).unwrap();
        p.migrate(801, 801, 5).unwrap();
        p.supply(5, Stock { food: 3, water: 2 }).unwrap();
        p.supply(
            4,
            Stock {
                food: 5000,
                water: 5000,
            },
        )
        .unwrap();
        RegionalWorld::activate(
            p,
            4,
            Assets {
                farms: 0,
                wells: 0,
                trees: 0,
                workshops: 0,
            },
            0,
            0,
        )
        .unwrap()
    }
    fn post() -> Post {
        Post {
            building: 1,
            definition: "PBL-000039".into(),
            profession: 1,
            places: 2,
            meters: 1000,
            open: true,
        }
    }
    #[test]
    fn old_magic_posts_retire_without_losing_ordinary_posts() {
        let mut w = Workforce::default();
        w.magic.old = Some(magic::Legacy::HighFantasy);
        w.magic.research = 4;
        w.posts.push(Post {
            profession: 664,
            definition: "PBL-000047".into(),
            ..post()
        });
        w.posts.push(post());
        w.contracts.insert(
            0,
            Contract {
                post: 0,
                progress: 0,
                phase: Phase::Home,
                shifts: 0,
                tenure: 0,
            },
        );
        w.contracts.insert(
            1,
            Contract {
                post: 1,
                progress: 0,
                phase: Phase::Home,
                shifts: 0,
                tenure: 0,
            },
        );
        w.migrate().unwrap();
        assert_eq!(w.magic.research, 16);
        assert_eq!(w.posts, vec![post()]);
        assert_eq!(w.contracts.len(), 1);
        assert_eq!(w.contracts[&1].post, 0);
    }
    #[test]
    fn migration_rejects_old_capacity_and_unlock_violations_without_mutation() {
        use magic::{Legacy, Magic};
        let cases = [
            Magic {
                old: Some(Legacy::Realistic),
                mana: 1,
                ..Magic::default()
            },
            Magic {
                old: Some(Legacy::Realistic),
                research: 1,
                ..Magic::default()
            },
            Magic {
                old: Some(Legacy::LowFantasy),
                research: 16,
                mana: 61,
                ..Magic::default()
            },
            Magic {
                old: Some(Legacy::HighFantasy),
                research: 3,
                spirits: 1,
                ..Magic::default()
            },
            Magic {
                old: Some(Legacy::HighFantasy),
                research: 4,
                technology: 1,
                ..Magic::default()
            },
        ];
        for magic in cases {
            let mut w = Workforce {
                magic,
                ..Workforce::default()
            };
            let before = w.clone();
            assert!(matches!(w.migrate(), Err(Stop::Corrupt)));
            assert_eq!(w, before);
        }
        let mut w = Workforce {
            magic: Magic {
                old: Some(Legacy::LowFantasy),
                research: 16,
                mana: 60,
                ..Magic::default()
            },
            ..Workforce::default()
        };
        w.migrate().unwrap();
        assert_eq!(w.magic.old, None);
        assert_eq!(w.magic.mana, 60);
        assert!(w.magic.valid());
    }
    #[test]
    fn roster() {
        let mut names = BTreeSet::new();
        assert!(professions().len() >= 500);
        for (i, p) in professions().iter().enumerate() {
            assert_eq!(p.id as usize, i + 1);
            assert!(names.insert(p.name.to_lowercase()));
            assert!(!p.workplaces.is_empty());
            assert!(Workforce::validate_posts(&[Post {
                definition: p.workplaces[0].to_string(),
                profession: p.id,
                ..post()
            }]));
        }
    }
    #[test]
    fn doctor_commutes_and_ledger_charges_once() {
        let mut w = setup();
        assert!(w
            .post(Post {
                definition: "PBL-000065".into(),
                ..post()
            })
            .is_err());
        w.post(post()).unwrap();
        assert_eq!(w.tick(1).unwrap().0.professional_shifts, 0);
        assert_eq!(w.population().stock(4).food, 4200);
        assert_eq!(w.population().stock(5).water, 1);
        assert_eq!(w.district().workforce.contracts.len(), 2);
        let mut copy = RegionalWorld::load(&w.save().unwrap()).unwrap();
        let mut shifts = 0;
        for _ in 0..4 {
            let result = w.tick(1).unwrap();
            assert_eq!(copy.tick(2).unwrap(), result);
            shifts += result.0.professional_shifts;
            assert!(result.0.professional_shifts <= 2);
        }
        assert!(shifts > 0);
        assert_eq!(w.save().unwrap(), copy.save().unwrap());
        w.set_workplace(1, false).unwrap();
        w.supply(
            4,
            Stock {
                food: 5000,
                water: 5000,
            },
        )
        .unwrap();
        for _ in 0..4 {
            assert_eq!(w.tick(1).unwrap().0.professional_shifts, 0);
        }
        assert!(w.district().workforce.contracts.is_empty());
    }
}
