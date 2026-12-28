//! Opt-in local plots. One representative tree per plot. All rates are game units.
//! Profile order, costs and tree PLT subsets from OriginFall environment_profiles.json.
use super::*;

pub const MAX_PLOTS: usize = 8192;

pub struct Province {
    pub name: &'static str,
    pub soil: &'static str,
    /// Percent of ordinary travel cost.
    pub travel: u16,
    pub trees: &'static [u16],
    pub fictional: bool,
}
#[rustfmt::skip]
static PROFILES:[Province;54]=[
Province{name:"Rolling plains",soil:"loam",travel:100,trees:&[],fictional:false},
Province{name:"Tallgrass prairie",soil:"deep loam",travel:100,trees:&[],fictional:false},
Province{name:"Rocky steppe",soil:"thin mineral soil",travel:125,trees:&[],fictional:false},
Province{name:"Savanna woodland",soil:"seasonal loam",travel:105,trees:&[17,18,190],fictional:false},
Province{name:"Rainforest valleys",soil:"humid weathered soil",travel:145,trees:&[20,21,35],fictional:false},
Province{name:"Temperate woodland",soil:"forest loam",travel:120,trees:&[1,26,28,147,149],fictional:false},
Province{name:"Boreal taiga",soil:"acidic forest soil",travel:135,trees:&[155,156,157,159],fictional:false},
Province{name:"Sand dune sea",soil:"sand",travel:165,trees:&[],fictional:false},
Province{name:"Rock desert and mesas",soil:"stony arid soil",travel:170,trees:&[],fictional:false},
Province{name:"Salt flats",soil:"saline crust",travel:115,trees:&[],fictional:false},
Province{name:"Desert oasis",soil:"water-fed sandy soil",travel:105,trees:&[35],fictional:false},
Province{name:"Alpine ridges",soil:"thin alpine soil",travel:230,trees:&[],fictional:false},
Province{name:"Glacial trough valleys",soil:"glacial till",travel:190,trees:&[277,278],fictional:false},
Province{name:"Ice sheets and glaciers",soil:"permanent ice",travel:210,trees:&[],fictional:false},
Province{name:"Patterned tundra",soil:"permafrost",travel:155,trees:&[277,278],fictional:false},
Province{name:"Basalt lava fields",soil:"young volcanic soil",travel:190,trees:&[],fictional:false},
Province{name:"Volcanic caldera",soil:"volcanic rock",travel:200,trees:&[],fictional:false},
Province{name:"Geothermal springs",soil:"mineral-rich thermal soil",travel:160,trees:&[],fictional:false},
Province{name:"Limestone karst",soil:"carbonate soil",travel:175,trees:&[],fictional:false},
Province{name:"Canyon badlands",soil:"eroded sediment",travel:200,trees:&[],fictional:false},
Province{name:"River floodplain",soil:"alluvial soil",travel:110,trees:&[],fictional:false},
Province{name:"River delta",soil:"deltaic silt",travel:130,trees:&[],fictional:false},
Province{name:"Alluvial river valleys",soil:"alluvial loam",travel:100,trees:&[],fictional:false},
Province{name:"Freshwater marsh",soil:"saturated freshwater soil",travel:165,trees:&[],fictional:false},
Province{name:"Peat bog",soil:"peat",travel:190,trees:&[],fictional:false},
Province{name:"Sandy beaches",soil:"coastal sand",travel:110,trees:&[35],fictional:false},
Province{name:"Rocky sea cliffs",soil:"coastal bedrock",travel:240,trees:&[],fictional:false},
Province{name:"Tidal mudflats",soil:"saline intertidal mud",travel:170,trees:&[],fictional:false},
Province{name:"Mangrove estuary",soil:"brackish sediment",travel:165,trees:&[195,196],fictional:false},
Province{name:"Coral reef lagoons",soil:"carbonate reef",travel:200,trees:&[],fictional:false},
Province{name:"Continental shelf",soil:"marine sediment",travel:200,trees:&[],fictional:false},
Province{name:"Open ocean",soil:"marine sediment",travel:300,trees:&[],fictional:false},
Province{name:"Abyssal trenches",soil:"deep-ocean sediment",travel:300,trees:&[],fictional:false},
Province{name:"Mid-ocean ridges",soil:"oceanic basalt",travel:300,trees:&[],fictional:false},
Province{name:"Sea ice",soil:"sea ice",travel:250,trees:&[],fictional:false},
Province{name:"Lake shores",soil:"freshwater shoreline",travel:125,trees:&[],fictional:false},
Province{name:"Fjords and glacial coasts",soil:"glacial coastal rock",travel:225,trees:&[155,156],fictional:false},
Province{name:"High plateaus",soil:"rocky upland soil",travel:140,trees:&[],fictional:false},
Province{name:"Meandering river terraces",soil:"alluvial terraces",travel:115,trees:&[],fictional:false},
Province{name:"Freshwater lake basin",soil:"lake sediment",travel:200,trees:&[],fictional:false},
Province{name:"Saline lake basin",soil:"saline sediment",travel:200,trees:&[],fictional:false},
Province{name:"Ironroot forest",soil:"fictional ferric woodland soil",travel:135,trees:&[283,287],fictional:true},
Province{name:"Starglass dunes",soil:"fictional silicate sand",travel:165,trees:&[],fictional:true},
Province{name:"Glowfern mistwoods",soil:"humid fictional forest loam",travel:145,trees:&[283,287],fictional:true},
Province{name:"Stormbark highlands",soil:"fictional upland soil",travel:160,trees:&[287,283],fictional:true},
Province{name:"Frostsilk tundra",soil:"fictional permafrost",travel:150,trees:&[],fictional:true},
Province{name:"Ashflower volcanic plains",soil:"fictional volcanic ash",travel:185,trees:&[],fictional:true},
Province{name:"Mistcap reed marsh",soil:"fictional saturated soil",travel:170,trees:&[],fictional:true},
Province{name:"Moonleaf duskwood",soil:"fictional shaded forest soil",travel:125,trees:&[],fictional:true},
Province{name:"Ribbonweed shallows",soil:"fictional coastal sediment",travel:200,trees:&[],fictional:true},
Province{name:"Skyvine escarpments",soil:"fictional rocky cliffs",travel:220,trees:&[287],fictional:true},
Province{name:"Amberfruit glades",soil:"fictional fertile glade soil",travel:120,trees:&[283],fictional:true},
Province{name:"Gravemica karst",soil:"fictional layered rock",travel:180,trees:&[],fictional:true},
Province{name:"Luminous crystal barrens",soil:"fictional mineral-rich barren",travel:170,trees:&[],fictional:true},
];
pub fn province(id: u8) -> Option<&'static Province> {
    PROFILES.get(usize::from(id.checked_sub(1)?))
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Tree {
    pub plant: u16,
    pub health: u8,
    pub growth_days: u32,
}
impl Tree {
    pub fn canopy(self) -> u8 {
        (self.growth_days / 20).min(100) as u8
    }
    fn cover(self) -> u8 {
        self.canopy().min(self.health)
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Care {
    Irrigate,
    Drain,
    Brace,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Visit {
    pub day: u32,
    pub actor: u64,
    pub care: Care,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Plot {
    pub position: Position,
    pub profile: u8,
    pub moisture: u8,
    pub runoff_store: u8,
    pub erosion: u8,
    pub debris: u8,
    pub tree: Option<Tree>,
    pub last_visit: Option<Visit>,
    /// One viable seed cohort. Expires after 90 days without establishment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<Seed>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Seed {
    pub plant: u16,
    pub landed: u32,
    pub warm_days: u8,
}

impl Plot {
    fn new(position: Position, profile: u8, plant: Option<u16>) -> Result<Self, V3Error> {
        let p = province(profile).ok_or(V3Error::Invalid)?;
        if !position.valid() || plant.is_some_and(|i| !p.trees.contains(&i)) {
            return Err(V3Error::Invalid);
        }
        Ok(Self {
            position,
            profile,
            moisture: 50,
            runoff_store: 0,
            erosion: 0,
            debris: 0,
            tree: plant.map(|plant| Tree {
                plant,
                health: 100,
                growth_days: 0,
            }),
            last_visit: None,
            seed: None,
        })
    }
    fn wetland(&self) -> bool {
        matches!(self.profile, 21 | 22 | 24 | 25 | 28..=36 | 40 | 41 | 50)
    }
    fn steep(&self) -> bool {
        matches!(self.profile, 9 | 12 | 13 | 19 | 20 | 27 | 37 | 45 | 51)
    }
    fn evolve(&mut self, w: Weather) {
        let cover = self.tree.map_or(0, Tree::cover);
        let wet = self.wetland();
        let loss = if wet {
            1
        } else {
            4 + u8::from(w.temperature_deci_c > 280) * 4
                + u8::from(w.drought) * 4
                + u8::from(matches!(self.profile, 8..=10 | 26)) * 3
                - cover / 35
        };
        let incoming = w.rainfall_mm.min(200) as u8;
        let retained = incoming.min(if self.steep() { 10 } else { 24 } + cover / 5);
        let base = self.moisture.saturating_sub(loss);
        self.moisture = (base + retained).min(100);
        let flow = incoming - (self.moisture - base);
        self.runoff_store = self.runoff_store.saturating_add(flow / 2).min(60);
        let roots = if self.tree.is_some_and(|t| t.plant == 283) {
            cover / 4
        } else {
            cover / 8
        };
        let damage = (flow / 5 + u8::from(flow > 10 && self.steep()) * 5).saturating_sub(roots);
        self.erosion = self
            .erosion
            .saturating_add(damage)
            .min(100)
            .saturating_sub(u8::from(cover > 40 && flow < 5));
        let Some(tree) = self.tree.as_mut() else {
            return;
        };
        let dry = self.moisture
            < if matches!(tree.plant, 17 | 18 | 190) {
                8
            } else {
                22
            };
        let flooded = self.moisture > 90 && !wet;
        let frost = w.temperature_deci_c < 0;
        let tender = matches!(tree.plant, 17 | 18 | 20 | 21 | 35 | 190 | 195 | 196);
        let wind = w.wind_kmh > if tree.plant == 287 { 125 } else { 80 };
        let stress = 4 * u8::from(dry)
            + 3 * u8::from(flooded)
            + 6 * u8::from(frost && tender)
            + 15 * u8::from(wind)
            + u8::from(self.erosion > 85);
        if stress > 0 {
            tree.health = tree.health.saturating_sub(stress);
            if tree.health == 0 {
                self.debris = self.debris.saturating_add(1 + tree.canopy() / 10).min(30);
                self.tree = None;
            }
        } else if !frost {
            tree.health = (tree.health + 2).min(100);
            tree.growth_days = tree.growth_days.saturating_add(1);
        }
    }
    fn germinate(&mut self, day: u32, w: Weather) {
        let Some(seed) = self.seed.as_mut() else {
            return;
        };
        if day.saturating_sub(seed.landed) >= 90 {
            self.seed = None;
            return;
        }
        if day <= seed.landed || self.tree.is_some() {
            return;
        }
        if w.temperature_deci_c < 50
            || self.moisture < 25
            || (self.moisture > 90 && !matches!(seed.plant, 195 | 196))
            || self.erosion > 60
        {
            seed.warm_days = seed.warm_days.saturating_sub(1);
            return;
        }
        seed.warm_days += 1;
        if seed.warm_days >= 7 {
            self.tree = Some(Tree {
                plant: seed.plant,
                health: 75,
                growth_days: 0,
            });
            self.seed = None;
        }
    }
    fn need(&self) -> Option<Care> {
        if self.erosion >= 15 && self.debris > 0 {
            Some(Care::Brace)
        } else if (self.tree.is_some() || self.seed.is_some())
            && self.moisture < 25
            && self.runoff_store > 0
        {
            Some(Care::Irrigate)
        } else if self.tree.is_some() && self.moisture > 90 && !self.wetland() {
            Some(Care::Drain)
        } else {
            None
        }
    }
}
pub(super) fn penalty(plots: &[Plot], pos: Position) -> u8 {
    let Ok(i) = plots.binary_search_by_key(&pos, |p| p.position) else {
        return 0;
    };
    let p = &plots[i];
    let travel = province(p.profile).unwrap().travel;
    ((travel - 100).div_ceil(50) as u8
        + u8::from(p.moisture > 85)
        + u8::from(p.debris > 0 || p.erosion > 60))
    .min(4)
}

impl WorldV3 {
    /// Register an initial terrain patch, without creating harvestable inventory.
    pub fn add_plot(
        &mut self,
        pos: Position,
        profile: u8,
        plant: Option<u16>,
    ) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.pending_days != 0 {
            return Err(V3Error::Busy);
        }
        if self.spatial_version() != 20 || self.local_terrain_v1.is_some() {
            return Err(V3Error::Invalid);
        }
        if self.plots.len() >= MAX_PLOTS {
            return Err(V3Error::Capacity);
        }
        let i = self
            .plots
            .binary_search_by_key(&pos, |p| p.position)
            .err()
            .ok_or(V3Error::Invalid)?;
        self.plots.insert(i, Plot::new(pos, profile, plant)?);
        Ok(())
    }
    /// All-or-nothing import. Input order has no effect on simulation or saves.
    pub fn add_plots(&mut self, rows: &[(Position, u8, Option<u16>)]) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.pending_days != 0 {
            return Err(V3Error::Busy);
        }
        if self.spatial_version() != 20 || self.local_terrain_v1.is_some() || rows.is_empty() {
            return Err(V3Error::Invalid);
        }
        if rows.len() > MAX_PLOTS - self.plots.len() {
            return Err(V3Error::Capacity);
        }
        let mut merged = self.plots.clone();
        merged.reserve(rows.len());
        for &(pos, profile, plant) in rows {
            merged.push(Plot::new(pos, profile, plant)?);
        }
        merged.sort_unstable_by_key(|p| p.position);
        if merged.windows(2).any(|p| p[0].position == p[1].position) {
            return Err(V3Error::Invalid);
        }
        self.plots = merged;
        Ok(())
    }
    pub fn plot(&self, pos: Position) -> Option<&Plot> {
        self.plots
            .binary_search_by_key(&pos, |p| p.position)
            .ok()
            .map(|i| &self.plots[i])
    }
    pub fn plots(&self) -> &[Plot] {
        &self.plots
    }
    pub(super) fn valid_plots(&self) -> bool {
        self.plots.is_empty()
            || (self.spatial_version() == 20
                && self.local_terrain_v1.is_none()
                && self.plots.len() <= MAX_PLOTS
                && self.plots.windows(2).all(|w| w[0].position < w[1].position)
                && self.plots.iter().all(|p| {
                    p.position.valid()
                        && p.moisture <= 100
                        && p.erosion <= 100
                        && p.runoff_store <= 60
                        && p.debris <= 30
                        && province(p.profile).is_some_and(|s| {
                            p.seed.is_none_or(|b| {
                                p.tree.is_none()
                                    && b.landed > 0
                                    && b.landed <= self.day
                                    && self.day - b.landed < 90
                                    && b.warm_days < 7
                                    && u32::from(b.warm_days) <= self.day - b.landed
                                    && s.trees.contains(&b.plant)
                            }) && p.tree.is_none_or(|t| {
                                s.trees.contains(&t.plant)
                                    && (1..=100).contains(&t.health)
                                    && t.growth_days <= self.day
                            })
                        })
                        && p.last_visit.is_none_or(|v| {
                            v.day > 0
                                && v.day <= self.cursor.as_ref().map_or(self.day, |c| c.day)
                                && self.entities.contains_key(&v.actor)
                        })
                }))
    }
    pub(super) fn evolve_plots(&mut self, day: u32) {
        let mut cached = None;
        let source = self.local_terrain_v1.as_ref();
        for p in &mut self.plots {
            let chunk = p.position.chunk();
            let w = match cached {
                Some((k, w)) if k == chunk => w,
                _ => {
                    let w = weather_for_terrain(
                        self.seed,
                        chunk,
                        day,
                        local_terrain_v1::terrain_from(self.seed, source, chunk),
                    );
                    cached = Some((chunk, w));
                    w
                }
            };
            p.evolve(w);
            p.germinate(day, w);
        }
        // Disperse only after every plot has advanced. New seeds cannot grow on arrival.
        if day.is_multiple_of(30) {
            self.disperse(day)
        }
    }
    fn disperse(&mut self, day: u32) {
        for i in 0..self.plots.len() {
            let Some(tree) = self.plots[i].tree else {
                continue;
            };
            if tree.health < 65 || tree.growth_days < 730 {
                continue;
            }
            let pos = self.plots[i].position;
            let mut neighbors = pos.neighbors();
            neighbors.rotate_left(
                ((self.seed ^ pos.x as u64 ^ pos.y as u64 ^ u64::from(day / 30)) % 4) as usize,
            );
            for n in neighbors {
                let Ok(j) = self.plots.binary_search_by_key(&n, |p| p.position) else {
                    continue;
                };
                let dest = &mut self.plots[j];
                if dest.tree.is_none()
                    && dest.seed.is_none()
                    && province(dest.profile).unwrap().trees.contains(&tree.plant)
                {
                    dest.seed = Some(Seed {
                        plant: tree.plant,
                        landed: day,
                        warm_days: 0,
                    });
                    break;
                }
            }
        }
    }
    pub(super) fn tend_plot(&mut self, id: u64, day: u32) -> bool {
        if self.plots.is_empty() || self.minor_v5(id) || self.worker_v4(id).is_some() {
            return false;
        }
        let e = &self.entities[&id];
        let Ok(i) = self.plots.binary_search_by_key(&e.position, |p| p.position) else {
            return false;
        };
        let p = &mut self.plots[i];
        let Some(care) = p.need() else { return false };
        if p.last_visit.is_some_and(|v| v.day >= day)
            || e.destination.is_some()
            || e.health < 60
            || e.fatigue > 65
            || e.hunger > 50
            || e.thirst > 50
            || e.medical.injury() >= 50
            || e.medical.illness() > 25
            || e.species != SpeciesId::Human
        {
            return false;
        }
        let purpose = e
            .cognition_v4
            .as_ref()
            .and_then(|c| c.purpose)
            .map(|g| g.goal);
        let aligned = matches!(
            purpose,
            Some(SpatialGoal::Contribute | SpatialGoal::Supplies)
        );
        let familiar = p.last_visit.is_some_and(|v| v.actor == id);
        let score = u16::from(e.mind.personality().cooperation)
            + u16::from(aligned) * 30
            + u16::from(familiar) * 15;
        if score
            < 35 + ((id.wrapping_mul(31) ^ u64::from(day).wrapping_mul(17) ^ self.seed) % 45) as u16
        {
            return false;
        }
        match care {
            Care::Irrigate => {
                let n = p.runoff_store.min(20);
                p.runoff_store -= n;
                p.moisture += n;
            }
            Care::Drain => {
                p.moisture -= 15;
                p.runoff_store = (p.runoff_store + 15).min(60);
            }
            Care::Brace => {
                p.debris -= 1;
                p.erosion -= 15;
            }
        }
        p.last_visit = Some(Visit {
            day,
            actor: id,
            care,
        });
        self.entities.get_mut(&id).unwrap().fatigue += 6;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const O: Position = Position::ORIGIN;
    fn mild() -> Weather {
        Weather {
            temperature_deci_c: 200,
            rainfall_mm: 4,
            wind_kmh: 5,
            drought: false,
            storm: false,
            heat_exposure: 0,
            cold_exposure: 0,
        }
    }
    #[test]
    fn catalog_and_bounds() {
        let mut w = WorldV3::canonical_v20(1);
        let before = w.hash().unwrap();
        for (profile, tree) in [(0, None), (55, None), (6, Some(155)), (32, Some(1))] {
            assert_eq!(w.add_plot(O, profile, tree), Err(V3Error::Invalid));
        }
        assert_eq!(before, w.hash().unwrap());
        for x in (0..MAX_PLOTS as i32).rev() {
            w.add_plot(Position { x, y: 0 }, 1 + (x % 54) as u8, None)
                .unwrap();
        }
        assert_eq!(
            w.add_plot(Position { x: 9000, y: 0 }, 6, None),
            Err(V3Error::Capacity)
        );
        assert!(w.valid());
        assert_eq!(penalty(w.plots(), O), 0);
        assert!(penalty(w.plots(), Position { x: 11, y: 0 }) > 0);
        w.plots[1].position = O;
        assert!(!w.valid());
    }
    #[test]
    fn growth_dormancy_drought_and_single_fall() {
        let mut p = Plot::new(O, 6, Some(1)).unwrap();
        for _ in 0..100 {
            p.evolve(mild());
        }
        p.evolve(Weather {
            temperature_deci_c: -50,
            ..mild()
        });
        assert_eq!(p.tree.unwrap().growth_days, 100);
        let dry = Weather {
            drought: true,
            rainfall_mm: 0,
            ..mild()
        };
        for _ in 0..50 {
            p.evolve(dry);
        }
        assert!(p.tree.is_none());
        assert_eq!(p.debris, 1);
    }
    #[test]
    fn storms_and_saturation_distinguish_species() {
        let mut a = Plot::new(O, 42, Some(283)).unwrap();
        let mut b = Plot::new(O, 42, Some(287)).unwrap();
        for p in [&mut a, &mut b] {
            p.tree.as_mut().unwrap().growth_days = 2000;
            p.evolve(Weather {
                storm: true,
                wind_kmh: 100,
                rainfall_mm: 130,
                ..mild()
            });
        }
        assert!(a.erosion < b.erosion);
        assert!(a.tree.unwrap().health < b.tree.unwrap().health);
        let mut m = Plot::new(O, 29, Some(195)).unwrap();
        m.moisture = 100;
        m.evolve(mild());
        assert_eq!(m.tree.unwrap().health, 100);
        assert_eq!(m.need(), None);
    }
    #[test]
    fn thirsty_resident_declines_then_spends_finite_runoff_once() {
        for seed in 0..200 {
            let mut w = WorldV3::canonical_v20(seed);
            w.add_plot(O, 6, Some(1)).unwrap();
            w.plots[0].moisture = 5;
            w.plots[0].runoff_store = 11;
            w.entities.get_mut(&1).unwrap().thirst = 90;
            assert!(!w.tend_plot(1, 1));
            w.entities.get_mut(&1).unwrap().thirst = 0;
            let fatigue = w.entities[&1].fatigue;
            if w.tend_plot(1, 1) {
                assert_eq!(w.entities[&1].fatigue, fatigue + 6);
                assert_eq!((w.plots[0].moisture, w.plots[0].runoff_store), (16, 0));
                w.plots[0].runoff_store = 10;
                assert!(!w.tend_plot(1, 1));
                return;
            }
        }
        panic!("no willing founder")
    }
    #[test]
    fn compact_midday_replay() {
        let mut a = WorldV3::canonical_v20(42);
        a.add_plot(O, 6, Some(147)).unwrap();
        a.plots[0].moisture = 10;
        a.plots[0].runoff_store = 40;
        let mut b = a.clone();
        a.advance(6, 10000).unwrap();
        b.advance(6, 1).unwrap();
        assert_eq!(b.add_plot(O, 1, None), Err(V3Error::Busy));
        let mut b = WorldV3::from_compact_v20(&b.to_compact_v20().unwrap()).unwrap();
        while b.pending_days > 0 {
            b.advance(0, 1).unwrap();
        }
        assert_eq!(a.day, 6);
        assert_eq!(a.hash().unwrap(), b.hash().unwrap());
        assert!(a.valid());
        assert_eq!(a.plots, b.plots);
    }

    #[test]
    fn world_scheduler_records_voluntary_care_and_rejects_corrupt_state() {
        for seed in 0..50 {
            let mut w = WorldV3::canonical_v20(seed);
            w.add_plot(O, 6, Some(1)).unwrap();
            w.plots[0].moisture = 5;
            w.plots[0].runoff_store = 20;
            w.advance(1, 1000).unwrap();
            if let Some(v) = w.plots[0].last_visit {
                assert_eq!((v.day, v.care), (1, Care::Irrigate));
                assert_eq!(w.entities[&v.actor].position, O);
                let restored = WorldV3::from_compact_v20(&w.to_compact_v20().unwrap()).unwrap();
                assert_eq!(restored.plots, w.plots);
                w.plots[0].tree.as_mut().unwrap().plant = 155;
                assert!(!w.valid());
                return;
            }
        }
        panic!("no volunteer through world scheduler")
    }

    #[test]
    fn bulk_is_atomic_and_replays_at_capacity() {
        let mut w = WorldV3::canonical_v20(7);
        let mut rows: Vec<_> = (0..MAX_PLOTS as i32)
            .map(|i| {
                (
                    Position {
                        x: i / 128,
                        y: i % 128,
                    },
                    6,
                    Some(147),
                )
            })
            .collect();
        assert_eq!(w.add_plots(&[rows[0], rows[0]]), Err(V3Error::Invalid));
        assert!(w.plots().is_empty());
        let mut b = w.clone();
        w.add_plots(&rows).unwrap();
        rows.reverse();
        b.add_plots(&rows).unwrap();
        w.advance(3, 1000).unwrap();
        b.advance(3, 1).unwrap();
        let mut b = WorldV3::from_compact_v20(&b.to_compact_v20().unwrap()).unwrap();
        while b.pending_days > 0 {
            b.advance(0, 1).unwrap();
        }
        assert_eq!(w.day, 3);
        assert_eq!(w.hash().unwrap(), b.hash().unwrap());
    }
    #[test]
    fn native_seed_establishment_and_expiry() {
        let mut w = WorldV3::canonical_v20(7);
        let n = Position { x: 1, y: 0 };
        w.add_plots(&[
            (O, 6, Some(1)),
            (n, 6, None),
            (Position { x: 0, y: 1 }, 7, None),
        ])
        .unwrap();
        w.disperse(30);
        assert!(w.plot(n).unwrap().seed.is_none());
        w.plots[0].tree.as_mut().unwrap().growth_days = 730;
        w.disperse(750);
        assert_eq!(w.plots.iter().filter(|p| p.seed.is_some()).count(), 1);
        let mut p = w.plot(n).unwrap().clone();
        let mut expired = p.clone();
        expired.germinate(840, mild());
        assert!(expired.seed.is_none() && expired.tree.is_none());
        for day in 750..757 {
            p.germinate(day, mild());
        }
        assert!(p.tree.is_none());
        p.germinate(757, mild());
        assert_eq!(p.tree.unwrap().plant, 1);
        assert!(p.seed.is_none());
    }
}
