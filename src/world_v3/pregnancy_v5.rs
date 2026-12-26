//! Abstract, deterministic human pregnancy and birth transactions. Conception
//! is a private event requiring fresh, independent adult consent; no sexual
//! scene, player fertility override, or guaranteed birth. All values are
//! game-balancing assumptions, not clinical guidance.
use super::*;
pub const MAX_DAY_V5: u32 = 365_000;
const MAX_PREGNANCIES: usize = MAX_POPULATION * 2;
const POSTPARTUM_DAYS: u32 = 180;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PregnancyStatusV5 {
    Ongoing,
    Ready,
    Born,
    Lost,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PregnancyV5 {
    pub id: u64,
    pub gestator: u64,
    pub donor: u64,
    pub conceived_day: u32,
    pub due_day: u32,
    pub updated_day: u32,
    pub status: PregnancyStatusV5,
    pub risk: u16,
    pub nutrition_deficits: u16,
    pub intent_days: [u32; 2],
    pub parent_ages: [u32; 2],
    pub child: Option<u64>,
    pub finished_day: Option<u32>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PregnancyWorldV5 {
    next_id: u64,
    records: BTreeMap<u64, PregnancyV5>,
    active: BTreeMap<u64, u64>,
    ready: BTreeSet<u64>,
    checks: BTreeMap<u64, u32>,
    cooldowns: BTreeMap<u64, u32>,
    attempts: u64,
    failed: u64,
}
impl Default for PregnancyWorldV5 {
    fn default() -> Self {
        Self {
            next_id: 1,
            records: BTreeMap::new(),
            active: BTreeMap::new(),
            ready: BTreeSet::new(),
            checks: BTreeMap::new(),
            cooldowns: BTreeMap::new(),
            attempts: 0,
            failed: 0,
        }
    }
}
impl PregnancyWorldV5 {
    fn finish(&mut self, id: u64, day: u32, status: PregnancyStatusV5, child: Option<u64>) {
        let p = self.records.get_mut(&id).expect("active pregnancy");
        p.status = status;
        p.finished_day = Some(day);
        p.child = child;
        p.updated_day = day;
        self.active.remove(&p.gestator);
        self.active.remove(&p.donor);
        self.ready.remove(&id);
        self.cooldowns
            .insert(p.gestator, day.saturating_add(POSTPARTUM_DAYS));
        self.cooldowns
            .insert(p.donor, day.saturating_add(POSTPARTUM_DAYS));
    }
    fn valid(&self, w: &WorldV3, latest: u32) -> bool {
        if self.records.len() > MAX_PREGNANCIES
            || self.next_id != self.records.len() as u64 + 1
            || self.failed.checked_add(self.records.len() as u64) != Some(self.attempts)
        {
            return false;
        }
        let mut expected = BTreeMap::new();
        let mut ready = BTreeSet::new();
        let mut children = BTreeSet::new();
        for (&id, p) in &self.records {
            let (Some(g), Some(d)) = (w.human_profile_v5(p.gestator), w.human_profile_v5(p.donor))
            else {
                return false;
            };
            if id == 0
                || id != p.id
                || p.gestator == p.donor
                || g.role != HumanRole::Gestational
                || d.role != HumanRole::Donor
                || p.parent_ages[0] < 18
                || p.parent_ages[0] > 45
                || p.parent_ages[1] < 18
                || p.parent_ages[1] > 182
                || p.conceived_day > p.updated_day
                || p.updated_day > latest
                || p.due_day
                    .checked_sub(p.conceived_day)
                    .is_none_or(|v| !(252..=294).contains(&v))
                || p.intent_days
                    .iter()
                    .any(|day| *day > p.conceived_day || p.conceived_day - *day > 30)
                || p.risk > 1000
                || p.nutrition_deficits > 1000
            {
                return false;
            }
            match p.status {
                PregnancyStatusV5::Ongoing | PregnancyStatusV5::Ready => {
                    if p.child.is_some()
                        || p.finished_day.is_some()
                        || w.entities
                            .get(&p.gestator)
                            .is_none_or(|e| e.life != Life::Alive)
                        || expected.insert(p.gestator, id).is_some()
                        || expected.insert(p.donor, id).is_some()
                    {
                        return false;
                    }
                    if p.status == PregnancyStatusV5::Ready {
                        if p.updated_day < p.due_day || w.cursor.is_none() {
                            return false;
                        }
                        ready.insert(id);
                    } else if p.updated_day >= p.due_day {
                        return false;
                    }
                }
                PregnancyStatusV5::Born => {
                    let Some(child) = p.child else {
                        return false;
                    };
                    let Some(c) = w.human_profile_v5(child) else {
                        return false;
                    };
                    if !children.insert(child)
                        || p.finished_day != Some(p.updated_day)
                        || p.updated_day < p.due_day
                        || child <= p.gestator
                        || child <= p.donor
                        || c.parents != Some([p.gestator, p.donor])
                        || c.birth_day != p.finished_day
                    {
                        return false;
                    }
                }
                PregnancyStatusV5::Lost => {
                    if p.child.is_some() || p.finished_day != Some(p.updated_day) {
                        return false;
                    }
                }
            }
        }
        if expected != self.active || ready != self.ready {
            return false;
        }
        if self.checks.iter().any(|(id, day)| {
            !w.human_profile_v5(*id)
                .is_some_and(|p| p.role == HumanRole::Gestational)
                || *day > latest
        }) || self.cooldowns.iter().any(|(id, day)| {
            w.human_profile_v5(*id).is_none() || *day > latest.saturating_add(POSTPARTUM_DAYS)
        }) {
            return false;
        }
        w.entities()
            .filter(|e| e.species() == SpeciesId::Human)
            .all(|e| {
                let p = w
                    .human_profile_v5(e.id())
                    .expect("profile validation prior");
                if let Some(birth) = p.birth_day {
                    children.contains(&e.id())
                        && birth <= latest
                        && p.parents.is_some()
                        && e.age_years() == e.last_update.saturating_sub(birth) / 365
                } else {
                    p.parents.is_none() && (w.scenario != ScenarioV3::Canonical || e.id() <= 5)
                }
            })
    }
}
impl WorldV3 {
    pub(super) fn max_day(&self) -> u32 {
        if self.humans_v5.is_some() {
            MAX_DAY_V5
        } else {
            YEAR32
        }
    }
    pub(super) fn birthday_v5(&self, actor: u64, day: u32) -> bool {
        self.human_profile_v5(actor)
            .and_then(|p| p.birth_day)
            .map_or_else(
                || day.is_multiple_of(365),
                |birth| day > birth && (day - birth).is_multiple_of(365),
            )
    }
    pub fn pregnancies_v5(&self) -> impl Iterator<Item = &PregnancyV5> {
        self.pregnancy_v5.iter().flat_map(|s| s.records.values())
    }
    pub fn pregnancy_v5(&self, id: u64) -> Option<&PregnancyV5> {
        self.pregnancy_v5.as_ref()?.records.get(&id)
    }
    pub fn active_pregnancy_v5(&self, actor: u64) -> Option<&PregnancyV5> {
        let s = self.pregnancy_v5.as_ref()?;
        s.active.get(&actor).and_then(|id| s.records.get(id))
    }
    pub fn conception_counts_v5(&self) -> Option<(u64, u64, u64)> {
        self.pregnancy_v5
            .as_ref()
            .map(|s| (s.attempts, s.failed, s.records.len() as u64))
    }
    pub(super) fn validate_pregnancy_v5(&self, latest: u32) -> bool {
        match &self.pregnancy_v5 {
            Some(s) => self.humans_v5.is_some() && s.valid(self, latest),
            None => self.humans_v5.is_none(),
        }
    }
    pub(super) fn maybe_conceive_v5(&mut self, a: u64, b: u64, day: u32) {
        if self.parenthood_gate_at_v5(a, b, day) != ParenthoodGateV5::Eligible {
            return;
        }
        let Some(pa) = self.human_profile_v5(a) else {
            return;
        };
        let (g, d) = if pa.role == HumanRole::Gestational {
            (a, b)
        } else {
            (b, a)
        };
        let Some(s) = &self.pregnancy_v5 else {
            return;
        };
        if s.records.len() >= MAX_PREGNANCIES
            || s.active.contains_key(&g)
            || s.active.contains_key(&d)
            || s.cooldowns.get(&g).is_some_and(|v| *v > day)
            || s.cooldowns.get(&d).is_some_and(|v| *v > day)
            || s.checks.get(&g).is_some_and(|v| day.saturating_sub(*v) < 7)
        {
            return;
        }
        let x = &self.entities[&g];
        let y = &self.entities[&d];
        let pg = self.human_profile_v5(g).unwrap();
        let pd = self.human_profile_v5(d).unwrap();
        let intentions = [
            pg.romance
                .iter()
                .find(|r| r.peer == d)
                .unwrap()
                .parenthood_day,
            pd.romance
                .iter()
                .find(|r| r.peer == g)
                .unwrap()
                .parenthood_day,
        ];
        let ages = [x.age_years, y.age_years];
        let weather = weather_for(self.seed, x.position.chunk(), day);
        let reserve = if x.inventory(Resource::Food) > 1 && x.inventory(Resource::Water) > 1 {
            15
        } else {
            0
        };
        let health = i32::from(x.health.min(y.health).saturating_sub(65)) * 2;
        let penalty = x.age_years.saturating_sub(30) as i32 * 5
            + i32::from(x.mind.emotions().stress) / 2
            + if weather.storm { 35 } else { 0 };
        let chance = (65 + health + reserve + if self.sheltered(g) { 15 } else { 0 } - penalty)
            .clamp(5, 160) as u64;
        let roll =
            mix(self.seed ^ g.rotate_left(23) ^ d.rotate_left(41) ^ u64::from(day) ^ 0x81127b)
                % 1000;
        let s = self.pregnancy_v5.as_mut().unwrap();
        s.checks.insert(g, day);
        s.attempts += 1;
        if roll >= chance {
            s.failed += 1;
            return;
        }
        let id = s.next_id;
        s.next_id += 1;
        let due = day + 252 + (mix(self.seed ^ id ^ g.rotate_left(11) ^ 0xfa317) % 43) as u32;
        s.records.insert(
            id,
            PregnancyV5 {
                id,
                gestator: g,
                donor: d,
                conceived_day: day,
                due_day: due,
                updated_day: day,
                status: PregnancyStatusV5::Ongoing,
                risk: 0,
                nutrition_deficits: 0,
                intent_days: intentions,
                parent_ages: ages,
                child: None,
                finished_day: None,
            },
        );
        s.active.insert(g, id);
        s.active.insert(d, id);
        self.family_emit_v5(day, g, d, FamilyEventKind::Conceived, 0);
    }
    /// Pregnancy needs consume actual individually owned stock (gathered locally
    /// via the normal ledger if possible). No raw resource appears in a womb.
    pub(super) fn pregnancy_step_v5(&mut self, actor: u64, day: u32) -> Result<(), V3Error> {
        let Some(p) = self.active_pregnancy_v5(actor) else {
            return Ok(());
        };
        if p.gestator != actor || p.status != PregnancyStatusV5::Ongoing || p.updated_day >= day {
            return Ok(());
        }
        let id = p.id;
        let elapsed = day - p.conceived_day;
        let due = p.due_day;
        let donor = p.donor;
        let cadence = if elapsed >= 180 { 2 } else { 3 };
        let mut deficit = 0;
        if elapsed.is_multiple_of(cadence) {
            for r in [Resource::Food, Resource::Water] {
                if self.entities[&actor].inventory(r) == 0 {
                    match self.gather_at_day(actor, r, 1, day) {
                        Ok(()) => (),
                        Err(V3Error::Capacity | V3Error::Insufficient) => (),
                        Err(e) => return Err(e),
                    }
                }
                let e = self.entities.get_mut(&actor).unwrap();
                if e.inventory[r.index()] > 0 {
                    self.consumed[r.index()] = self.consumed[r.index()]
                        .checked_add(1)
                        .ok_or(V3Error::Overflow)?;
                    e.inventory[r.index()] -= 1;
                } else {
                    deficit += 1u16;
                }
            }
        }
        let e = &self.entities[&actor];
        let damage = if e.health < 50 { 6 } else { 0 }
            + if e.hunger > 0 || e.thirst > 0 { 5 } else { 0 }
            + u16::from(e.medical.last_effects().exposure_damage)
            + deficit * 5
            + if e.medical.injury() >= 50 { 3 } else { 0 };
        let supportive = self.sheltered(actor) && deficit == 0 && e.health >= 70;
        let s = self.pregnancy_v5.as_mut().unwrap();
        let p = s.records.get_mut(&id).unwrap();
        p.updated_day = day;
        p.nutrition_deficits = p.nutrition_deficits.saturating_add(deficit).min(1000);
        if damage > 0 {
            p.risk = p.risk.saturating_add(damage).min(1000);
        } else {
            p.risk = p.risk.saturating_sub(if supportive { 3 } else { 1 });
        }
        // Sensitive neutral simulation outcome, not clinical risk estimates.
        let risk = u64::from(p.risk);
        let lost = mix(self.seed ^ id.rotate_left(17) ^ u64::from(day) ^ 0xe2d19) % 100_000 < risk;
        if lost {
            s.finish(id, day, PregnancyStatusV5::Lost, None);
            self.family_emit_v5(day, actor, donor, FamilyEventKind::PregnancyLost, 0);
        } else if day >= due {
            p.status = PregnancyStatusV5::Ready;
            s.ready.insert(id);
        }
        if deficit > 0 {
            let e = self.entities.get_mut(&actor).unwrap();
            e.fatigue = e.fatigue.saturating_add(4).min(100);
            e.health = e.health.saturating_sub(1).max(1);
        }
        Ok(())
    }
    /// Called only after all previously living actors have updated for the day.
    /// One ready birth = one scheduler work unit, child receives a unique ID and
    /// completed-day timestamp; it cannot consume or act a second time today.
    pub(super) fn next_birth_v5(&mut self, day: u32) -> Result<Option<u64>, V3Error> {
        let Some(s) = &self.pregnancy_v5 else {
            return Ok(None);
        };
        let Some(id) = s.ready.first().copied() else {
            return Ok(None);
        };
        let p = s.records.get(&id).ok_or(V3Error::BadSave)?.clone();
        if p.status != PregnancyStatusV5::Ready || p.due_day > day || p.updated_day != day {
            return Err(V3Error::BadSave);
        }
        let g = self.entities.get(&p.gestator).ok_or(V3Error::BadSave)?;
        if g.life != Life::Alive || self.human_profile_v5(p.donor).is_none() {
            return Err(V3Error::BadSave);
        }
        let pos = g.position;
        let member = self.memberships.get(&p.gestator).copied().filter(|id| {
            self.settlements
                .get(id)
                .is_some_and(|s| s.position() == pos)
        });
        // Capacity failure leaves the ready birth and every prior ledger intact.
        // Never fabricate a child ID or silently drop a pregnancy.
        let child = self.insert(format!("Child-{}", self.next_id), SpeciesId::Human, 0, pos)?;
        let e = self.entities.get_mut(&child).unwrap();
        e.last_update = day;
        e.medical = HealthState::new(day);
        e.health = (100u16.saturating_sub(p.risk / 15)).max(20) as u8;
        self.register_birth_profile_v5(child, p.gestator, p.donor, day);
        if let Some(member) = member {
            self.admit_newborn_v5(child, member);
        }
        self.pregnancy_v5
            .as_mut()
            .unwrap()
            .finish(id, day, PregnancyStatusV5::Born, Some(child));
        self.family_emit_v5(day, child, p.gestator, FamilyEventKind::Birth, 0);
        Ok(Some(child))
    }
    pub(super) fn pregnancy_lifecycle_v5(&mut self, actor: u64, life: Life, day: u32) {
        if self.human_profile_v5(actor).is_none() {
            return;
        }
        if let Some(p) = self.active_pregnancy_v5(actor) {
            if p.gestator == actor {
                let id = p.id;
                let donor = p.donor;
                self.pregnancy_v5
                    .as_mut()
                    .unwrap()
                    .finish(id, day, PregnancyStatusV5::Lost, None);
                self.family_emit_v5(day, actor, donor, FamilyEventKind::PregnancyLost, 0);
            }
        }
        if matches!(life, Life::Dead | Life::Guardian) {
            self.family_emit_v5(day, actor, 0, FamilyEventKind::LifeEnded, 0);
        }
    }
    /// Fictional age-related risk, not a medical model. Keeps ordinary people
    /// from becoming immortal across post-ascension multi-generation simulation.
    pub(super) fn senescence_v5(&self, actor: u64, day: u32) -> bool {
        if self.human_profile_v5(actor).is_none() {
            return false;
        }
        let age = self.entities[&actor].age_years;
        if age < 65 {
            return false;
        }
        age >= 150
            || mix(self.seed ^ actor.rotate_left(19) ^ u64::from(day) ^ 0xee791) % 100_000
                < u64::from((age - 65) * 4 + 10)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture(seed: u64) -> Option<WorldV3> {
        let mut w = WorldV3::canonical_v5(seed);
        for day in 1..=300 {
            // Isolate many actual mutually observed local encounters so consent
            // and conception are evaluated by their own deterministic rules,
            // not assigned by the test. Actual gestation uses normal scheduler.
            w.day = day;
            for e in w.entities.values_mut() {
                e.last_update = day;
                e.medical = HealthState::new(day);
            }
            w.encounter_v5(1, 2, day);
            w.encounter_v5(2, 1, day);
            w.maybe_conceive_v5(1, 2, day);
            if w.active_pregnancy_v5(2).is_some() {
                return Some(w);
            }
        }
        None
    }
    fn conceived() -> WorldV3 {
        (1..80)
            .find_map(fixture)
            .expect("independent consent and probabilistic conception fixture")
    }
    fn ready_birth() -> (WorldV3, u64) {
        for seed in 1..80 {
            let Some(mut w) = fixture(seed) else {
                continue;
            };
            let p = w.active_pregnancy_v5(2).unwrap().clone();
            // Low-detail distant locale remains fully alive with daily
            // biological needs, pregnancy and actual resource ledgers.
            w.configure_interest_v4(InterestV4 {
                focus: Some(Position { x: 10000, y: 10000 }),
                detailed: 1,
                local: 2,
                settlement: 3,
                regional: 4,
            })
            .unwrap();
            w.advance(p.due_day - w.day - 1, u32::MAX).unwrap();
            if w.pregnancy_v5(p.id).unwrap().status != PregnancyStatusV5::Ongoing {
                continue;
            }
            let mut progress = w.advance(1, 1).unwrap();
            while progress.pending_days > 0
                && w.pregnancy_v5(p.id).unwrap().status == PregnancyStatusV5::Ongoing
            {
                progress = w.advance(0, 1).unwrap();
            }
            if w.pregnancy_v5(p.id).unwrap().status == PregnancyStatusV5::Ready
                && w.get_living_humans() == 5
            {
                return (w, p.id);
            }
        }
        panic!("no survivable tested pregnancy");
    }
    #[test]
    fn conception_is_not_guaranteed_or_forced_and_pregnancy_loss_on_death_is_neutral() {
        let mut none = WorldV3::canonical_v5(7);
        for day in 1..=60 {
            none.maybe_conceive_v5(1, 2, day);
        }
        assert_eq!(none.conception_counts_v5(), Some((0, 0, 0)));
        let mut w = conceived();
        let p = w.active_pregnancy_v5(2).unwrap().clone();
        assert_eq!(p.gestator, 2);
        assert_eq!(p.donor, 1);
        assert!((252..=294).contains(&(p.due_day - p.conceived_day)));
        assert!(p.intent_days.iter().all(|d| p.conceived_day - *d <= 30));
        assert_eq!(w.get_living_humans(), 5);
        assert!(w.valid());
        w.entities.get_mut(&2).unwrap().health = 0;
        w.finish_life(2, Life::Dead).unwrap();
        assert_eq!(
            w.pregnancy_v5(p.id).unwrap().status,
            PregnancyStatusV5::Lost
        );
        assert!(w.active_pregnancy_v5(1).is_none());
        assert_eq!(w.get_living_humans(), 4);
        assert!(!w.game_over());
        assert_eq!(
            w.family_event_counts_v5().unwrap()[FamilyEventKind::PregnancyLost as usize],
            1
        );
        assert!(w.valid());
    }
    #[test]
    fn real_gestation_birth_checkpoint_parentage_and_no_duplicate_id() {
        let (mut w, id) = ready_birth();
        assert_eq!(w.get_living_humans(), 5);
        assert!(w.cursor.is_some());
        assert!(w.valid());
        let p = w.pregnancy_v5(id).unwrap().clone();
        let due = p.due_day;
        let old_id = w.next_id;
        let raw = w.to_json().unwrap();
        let mut split = WorldV3::from_json(&raw).unwrap();
        w.advance(0, u32::MAX).unwrap();
        let mut progress = split.advance(0, 1).unwrap();
        while progress.pending_days > 0 {
            split = WorldV3::from_json(&split.to_json().unwrap()).unwrap();
            progress = split.advance(0, 1).unwrap();
        }
        assert_eq!(w.hash().unwrap(), split.hash().unwrap());
        let birth = w.pregnancy_v5(id).unwrap();
        assert_eq!(birth.status, PregnancyStatusV5::Born);
        assert_eq!(birth.child, Some(old_id));
        assert_eq!(w.next_id, old_id + 1);
        let c = w.entity(old_id).unwrap();
        let f = w.human_profile_v5(old_id).unwrap();
        assert_eq!(c.age_years(), 0);
        assert_eq!(c.last_update, due);
        assert_eq!(f.birth_day, Some(due));
        assert_eq!(f.parents, Some([p.gestator, p.donor]));
        assert_eq!(c.position(), w.entity(p.gestator).unwrap().position());
        assert!(f.guardians.contains(&p.gestator));
        assert_eq!(w.life_stage_for_v5(old_id), Some(LifeStageV5::Infant));
        assert_eq!(w.get_living_humans(), 6);
        assert_eq!(w.planet_v4().unwrap().people.humans, 6);
        assert_eq!(
            w.family_event_counts_v5().unwrap()[FamilyEventKind::Birth as usize],
            1
        );
        assert_eq!(w.next_birth_v5(due).unwrap(), None);
        let mut forged = w.clone();
        forged
            .pregnancy_v5
            .as_mut()
            .unwrap()
            .records
            .get_mut(&id)
            .unwrap()
            .child = Some(1);
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
        assert!(w.valid());
    }
    #[test]
    fn real_newborn_genome_has_validated_parental_lineage_and_weak_predispositions() {
        let (mut w, id) = ready_birth();
        w.advance(0, u32::MAX).unwrap();
        let preg = w.pregnancy_v5(id).unwrap();
        let child = preg.child.unwrap();
        let genome = w.genome_v5(child).unwrap();
        let a = w.genome_v5(preg.gestator).unwrap();
        let b = w.genome_v5(preg.donor).unwrap();
        assert_eq!(
            genome,
            super::super::genetics_v5::inherited_genome(w.seed, child, a, b)
        );
        assert_eq!(
            genome.founder_lineage_mask,
            a.founder_lineage_mask | b.founder_lineage_mask
        );
        let base = SpatialMind::new(w.seed, child, false);
        let p = base.personality();
        let prior = [
            p.curiosity,
            p.sociability,
            p.patience,
            p.sensitivity,
            p.risk_tolerance,
        ];
        let actual = w.entities[&child].mind.personality();
        assert_eq!(
            [
                actual.curiosity,
                actual.sociability,
                actual.patience,
                actual.sensitivity,
                actual.risk_tolerance
            ],
            std::array::from_fn(
                |i| ((3 * u16::from(prior[i]) + u16::from(genome.temperament[i])) / 4) as u8
            )
        );
        assert!(w.valid());
        let mut forged = w.clone();
        forged.corrupt_genome_fixture_v5(child);
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
    }
    #[test]
    fn descendants_survive_atomic_year32_and_postascension_day() {
        let (mut w, id) = ready_birth();
        w.advance(0, u32::MAX).unwrap();
        let child = w.pregnancy_v5(id).unwrap().child.unwrap();
        let birth = w.human_profile_v5(child).unwrap().birth_day.unwrap();
        // Near-event fixture preserves actual born genealogy/ledgers. Bring
        // clock and life-stage ages to day before canon event without waiting 32y.
        w.day = YEAR32 - 1;
        for (&id, e) in &mut w.entities {
            e.age_years = if id <= 5 {
                (match id {
                    1 => 18,
                    2 => 28,
                    3 => 23,
                    4 => 25,
                    _ => 30,
                }) + 31
            } else {
                (YEAR32 - 1 - birth) / 365
            };
            e.last_update = YEAR32 - 1;
            e.medical = HealthState::new(YEAR32 - 1);
            e.health = 100;
        }
        assert!(w.valid());
        let before = w.query_chunk(Position::ORIGIN.chunk()).unwrap();
        let p = w.advance(1, 1).unwrap();
        assert_eq!(p.work_used, 1);
        assert_eq!(p.in_progress_day, Some(YEAR32));
        assert_eq!(w.get_living_humans(), 1);
        assert!(!w.game_over());
        for (id, age) in [(1, 50), (2, 60), (3, 55), (4, 57), (5, 62)] {
            let e = w.entity(id).unwrap();
            assert_eq!(e.life(), Life::Guardian);
            assert_eq!(e.age_years(), age);
        }
        assert!(w.renewal);
        assert!(w.valid());
        let after = w.query_chunk(Position::ORIGIN.chunk()).unwrap();
        assert_eq!(after.capacity, before.capacity.map(|v| v * 2));
        let mut restored = WorldV3::from_json(&w.to_json().unwrap()).unwrap();
        w.advance(0, u32::MAX).unwrap();
        restored.advance(0, u32::MAX).unwrap();
        assert_eq!(w.hash().unwrap(), restored.hash().unwrap());
        assert_eq!(w.completed_day(), YEAR32);
        w.advance(1, u32::MAX).unwrap();
        assert_eq!(w.completed_day(), YEAR32 + 1);
        assert_eq!(w.entity(child).unwrap().life(), Life::Alive);
        assert!(!w.game_over());
    }
    #[test]
    fn senescence_counts_only_living_humans_and_birthdays_are_relative() {
        let mut w = WorldV3::synthetic_region_v5(7, 1).unwrap();
        let elder = w
            .spawn_synthetic(SpeciesId::Human, 150, Position::ORIGIN)
            .unwrap();
        w.advance(1, u32::MAX).unwrap();
        assert_eq!(w.entity(elder).unwrap().life(), Life::Dead);
        assert_eq!(w.get_living_humans(), 1);
        assert!(!w.game_over());
        assert!(w.valid());
        let (mut pregnant, id) = ready_birth();
        pregnant.advance(0, u32::MAX).unwrap();
        let child = pregnant.pregnancy_v5(id).unwrap().child.unwrap();
        let birth = pregnant.human_profile_v5(child).unwrap().birth_day.unwrap();
        assert!(!pregnant.birthday_v5(child, birth));
        assert!(!pregnant.birthday_v5(child, birth + 364));
        assert!(pregnant.birthday_v5(child, birth + 365));
    }
}
