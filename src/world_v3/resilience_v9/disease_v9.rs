//! Abstract fictional game sickness. No real pathogen, medical guidance or
//! biological engineering parameters. Human-only sparse SEIR records, actual
//! same-cell contact, fresh untreated-water interaction and owned treatment.
use super::*;
const EXPOSED_DAYS: u32 = 3;
const INFECTIOUS_DAYS: u32 = 8;
const RECOVERED_DAYS: u32 = 30;
const EVENT_HISTORY: usize = 256;
fn cell(p: Position) -> u64 {
    u64::from(p.x as u32) << 32 | u64::from(p.y as u32)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiseaseStageV9 {
    Susceptible,
    Exposed,
    Infectious,
    Recovered,
}
impl DiseaseStageV9 {
    fn index(self) -> Option<usize> {
        match self {
            Self::Susceptible => None,
            Self::Exposed => Some(0),
            Self::Infectious => Some(1),
            Self::Recovered => Some(2),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExposureV9 {
    Environment,
    LocalContact(u64),
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiseaseCaseV9 {
    pub actor: u64,
    pub stage: DiseaseStageV9,
    pub exposed_day: u32,
    pub exposed_position: Position,
    pub source: ExposureV9,
    pub infectious_day: Option<u32>,
    pub recovered_day: Option<u32>,
    pub immune_until: Option<u32>,
    pub treated_days: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiseaseEventKindV9 {
    EnvironmentalExposure,
    ContactExposure,
    Infectious,
    Recovered,
    ImmunityEnded,
    Treated,
    ExposedEnded,
    InfectiousEnded,
    RecoveredEnded,
}
impl DiseaseEventKindV9 {
    fn index(self) -> usize {
        self as usize
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiseaseEventV9 {
    pub id: u64,
    pub actor: u64,
    pub peer: Option<u64>,
    pub day: u32,
    pub kind: DiseaseEventKindV9,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiseaseBookV9 {
    cases: BTreeMap<u64, DiseaseCaseV9>,
    infectious: BTreeMap<u64, BTreeSet<u64>>,
    current: [u32; 3],
    next_event: u64,
    events: VecDeque<DiseaseEventV9>,
    counts: [u64; 9],
}
impl Default for DiseaseBookV9 {
    fn default() -> Self {
        Self {
            cases: BTreeMap::new(),
            infectious: BTreeMap::new(),
            current: [0; 3],
            next_event: 1,
            events: VecDeque::new(),
            counts: [0; 9],
        }
    }
}
impl DiseaseBookV9 {
    fn event(&mut self, actor: u64, peer: Option<u64>, day: u32, kind: DiseaseEventKindV9) {
        let id = self.next_event;
        self.next_event += 1;
        self.counts[kind.index()] += 1;
        if self.events.len() == EVENT_HISTORY {
            self.events.pop_front();
        }
        self.events.push_back(DiseaseEventV9 {
            id,
            actor,
            peer,
            day,
            kind,
        });
    }
    fn remove_infectious(&mut self, actor: u64, p: Position) {
        let key = cell(p);
        if let Some(actors) = self.infectious.get_mut(&key) {
            actors.remove(&actor);
            if actors.is_empty() {
                self.infectious.remove(&key);
            }
        }
    }
}
impl WorldV3 {
    pub fn disease_stage_v9(&self, actor: u64) -> Option<DiseaseStageV9> {
        self.resilience_v9.as_ref()?;
        let e = self.entities.get(&actor)?;
        if e.species != SpeciesId::Human || e.life != Life::Alive {
            return None;
        }
        Some(
            self.disease_case_v9(actor)
                .map_or(DiseaseStageV9::Susceptible, |c| c.stage),
        )
    }
    pub fn disease_case_v9(&self, actor: u64) -> Option<&DiseaseCaseV9> {
        self.resilience_v9
            .as_ref()?
            .disease
            .as_ref()?
            .cases
            .get(&actor)
    }
    pub fn disease_population_v9(&self) -> Option<[u32; 4]> {
        let s = self.resilience_v9.as_ref()?;
        let counts = s.disease.as_ref().map_or([0; 3], |d| d.current);
        Some([
            self.get_living_humans().saturating_sub(counts.iter().sum()),
            counts[0],
            counts[1],
            counts[2],
        ])
    }
    pub fn disease_event_counts_v9(&self) -> Option<[u64; 9]> {
        self.resilience_v9
            .as_ref()
            .map(|s| s.disease.as_ref().map_or([0; 9], |d| d.counts))
    }
    pub fn disease_events_v9(&self) -> impl Iterator<Item = &DiseaseEventV9> {
        self.resilience_v9
            .iter()
            .filter_map(|s| s.disease.as_ref())
            .flat_map(|d| d.events.iter())
    }
    pub(in crate::world_v3) fn disease_step_v9(
        &mut self,
        actor: u64,
        day: u32,
        fresh_raw_water: bool,
        water_risk: u8,
        potable: bool,
    ) -> u8 {
        if self.resilience_v9.is_none() || self.entities[&actor].species != SpeciesId::Human {
            return 0;
        }
        let p = self.entities[&actor].position;
        let water_risk = if self.sanitation_active_v9(actor, day) {
            water_risk.saturating_sub(2)
        } else {
            water_risk
        };
        if let Some(case) = self.disease_case_v9(actor).cloned() {
            let d = self
                .resilience_v9
                .as_mut()
                .unwrap()
                .disease
                .as_mut()
                .unwrap();
            match case.stage {
                DiseaseStageV9::Exposed if day >= case.exposed_day.saturating_add(EXPOSED_DAYS) => {
                    let c = d.cases.get_mut(&actor).unwrap();
                    c.stage = DiseaseStageV9::Infectious;
                    c.infectious_day = Some(day);
                    d.current[0] -= 1;
                    d.current[1] += 1;
                    d.infectious.entry(cell(p)).or_default().insert(actor);
                    d.event(actor, None, day, DiseaseEventKindV9::Infectious);
                }
                DiseaseStageV9::Infectious
                    if day
                        >= case
                            .infectious_day
                            .unwrap()
                            .saturating_add(INFECTIOUS_DAYS - case.treated_days.min(2)) =>
                {
                    let c = d.cases.get_mut(&actor).unwrap();
                    c.stage = DiseaseStageV9::Recovered;
                    c.recovered_day = Some(day);
                    c.immune_until = Some(day.saturating_add(RECOVERED_DAYS));
                    d.current[1] -= 1;
                    d.current[2] += 1;
                    d.remove_infectious(actor, p);
                    d.event(actor, None, day, DiseaseEventKindV9::Recovered);
                    return 0;
                }
                DiseaseStageV9::Recovered if day >= case.immune_until.unwrap() => {
                    d.cases.remove(&actor);
                    d.current[2] -= 1;
                    d.event(actor, None, day, DiseaseEventKindV9::ImmunityEnded);
                }
                _ => (),
            }
        }
        match self.disease_stage_v9(actor) {
            Some(DiseaseStageV9::Infectious) => return 6,
            Some(DiseaseStageV9::Exposed | DiseaseStageV9::Recovered) | None => return 0,
            Some(DiseaseStageV9::Susceptible) => (),
        }
        // Select at most one actual currently infectious co-located person.
        // Indexed cells avoid population or global case scans.
        let peer = self
            .resilience_v9
            .as_ref()
            .unwrap()
            .disease
            .as_ref()
            .and_then(|d| d.infectious.get(&cell(p)))
            .and_then(|ids| ids.iter().next().copied());
        let contact = peer.filter(|id| {
            self.entities
                .get(id)
                .is_some_and(|e| e.life == Life::Alive && e.position == p)
        });
        let roll =
            mix(self.seed ^ actor.rotate_left(31) ^ u64::from(day) ^ 0x712f_8bf5_34de_837a) % 100;
        let source = if let Some(peer) = contact.filter(|_| roll < 8) {
            Some(ExposureV9::LocalContact(peer))
        } else if !potable
            && fresh_raw_water
            && water_risk > 0
            && roll >= 8
            && roll < 8 + u64::from(water_risk) * 2
        {
            Some(ExposureV9::Environment)
        } else {
            None
        };
        if let Some(source) = source {
            let d = self
                .resilience_v9
                .as_mut()
                .unwrap()
                .disease
                .get_or_insert_with(Default::default);
            d.cases.insert(
                actor,
                DiseaseCaseV9 {
                    actor,
                    stage: DiseaseStageV9::Exposed,
                    exposed_day: day,
                    exposed_position: p,
                    source,
                    infectious_day: None,
                    recovered_day: None,
                    immune_until: None,
                    treated_days: 0,
                },
            );
            d.current[0] += 1;
            let (peer, kind) = match source {
                ExposureV9::Environment => (None, DiseaseEventKindV9::EnvironmentalExposure),
                ExposureV9::LocalContact(peer) => (Some(peer), DiseaseEventKindV9::ContactExposure),
            };
            d.event(actor, peer, day, kind);
        }
        0
    }
    pub(in crate::world_v3) fn disease_treatment_v9(
        &mut self,
        actor: u64,
        day: u32,
        medicine_consumed: bool,
    ) {
        if !medicine_consumed {
            return;
        }
        let Some(d) = self.resilience_v9.as_mut().and_then(|s| s.disease.as_mut()) else {
            return;
        };
        let Some(c) = d
            .cases
            .get_mut(&actor)
            .filter(|c| c.stage == DiseaseStageV9::Infectious)
        else {
            return;
        };
        c.treated_days += 1;
        d.event(actor, None, day, DiseaseEventKindV9::Treated);
    }
    pub(in crate::world_v3) fn disease_relocate_v9(
        &mut self,
        actor: u64,
        old: Position,
        new: Position,
    ) {
        if old == new {
            return;
        }
        let Some(d) = self.resilience_v9.as_mut().and_then(|s| s.disease.as_mut()) else {
            return;
        };
        if d.cases
            .get(&actor)
            .is_some_and(|c| c.stage == DiseaseStageV9::Infectious)
        {
            d.remove_infectious(actor, old);
            d.infectious.entry(cell(new)).or_default().insert(actor);
        }
    }
    pub(in crate::world_v3) fn disease_end_life_v9(&mut self, actor: u64, day: u32) {
        let Some(d) = self.resilience_v9.as_mut().and_then(|s| s.disease.as_mut()) else {
            return;
        };
        let Some(c) = d.cases.remove(&actor) else {
            return;
        };
        let i = c.stage.index().unwrap();
        d.current[i] -= 1;
        let kind = match c.stage {
            DiseaseStageV9::Exposed => DiseaseEventKindV9::ExposedEnded,
            DiseaseStageV9::Infectious => {
                d.remove_infectious(actor, self.entities[&actor].position);
                DiseaseEventKindV9::InfectiousEnded
            }
            DiseaseStageV9::Recovered => DiseaseEventKindV9::RecoveredEnded,
            DiseaseStageV9::Susceptible => unreachable!(),
        };
        d.event(actor, None, day, kind);
    }
}
impl DiseaseBookV9 {
    pub(super) fn valid(&self, w: &WorldV3, start: u32, latest: u32) -> bool {
        if self.cases.len() > w.entities.len()
            || self.events.len() > EVENT_HISTORY
            || self.counts.iter().try_fold(1u64, |n, v| n.checked_add(*v)) != Some(self.next_event)
            || self.events.len() as u64 != (self.next_event - 1).min(EVENT_HISTORY as u64)
        {
            return false;
        }
        let mut current = [0u32; 3];
        let mut index = BTreeMap::<u64, BTreeSet<u64>>::new();
        let mut treated = 0u64;
        for (&id, c) in &self.cases {
            let Some(e) = w.entities.get(&id) else {
                return false;
            };
            let Some(i) = c.stage.index() else {
                return false;
            };
            if c.actor != id
                || e.species != SpeciesId::Human
                || e.life != Life::Alive
                || c.exposed_day <= start
                || c.exposed_day > latest
                || !c.exposed_position.valid()
                || matches!(c.source,ExposureV9::LocalContact(peer)if peer==id||w.entities.get(&peer).is_none_or(|x|x.species!=SpeciesId::Human))
            {
                return false;
            }
            current[i] += 1;
            treated += u64::from(c.treated_days);
            match c.stage {
                DiseaseStageV9::Exposed => {
                    if c.infectious_day.is_some()
                        || c.recovered_day.is_some()
                        || c.immune_until.is_some()
                        || c.treated_days != 0
                        || latest > c.exposed_day.saturating_add(EXPOSED_DAYS)
                    {
                        return false;
                    }
                }
                DiseaseStageV9::Infectious => {
                    let Some(d) = c.infectious_day else {
                        return false;
                    };
                    if d != c.exposed_day.saturating_add(EXPOSED_DAYS)
                        || d > latest
                        || c.recovered_day.is_some()
                        || c.immune_until.is_some()
                        || latest > d.saturating_add(INFECTIOUS_DAYS - c.treated_days.min(2))
                        || c.treated_days > latest - d + 1
                    {
                        return false;
                    }
                    index.entry(cell(e.position)).or_default().insert(id);
                }
                DiseaseStageV9::Recovered => {
                    let (Some(i), Some(r), Some(end)) =
                        (c.infectious_day, c.recovered_day, c.immune_until)
                    else {
                        return false;
                    };
                    if i != c.exposed_day.saturating_add(EXPOSED_DAYS)
                        || r < i.saturating_add(INFECTIOUS_DAYS - c.treated_days.min(2))
                        || r > i.saturating_add(INFECTIOUS_DAYS)
                        || r > latest
                        || end != r.saturating_add(RECOVERED_DAYS)
                        || latest > end
                        || c.treated_days > r - i
                    {
                        return false;
                    }
                }
                DiseaseStageV9::Susceptible => return false,
            }
        }
        if current != self.current
            || index != self.infectious
            || current.iter().sum::<u32>() > w.get_living_humans()
            || treated > self.counts[DiseaseEventKindV9::Treated.index()]
            || self.counts[DiseaseEventKindV9::Treated.index()]
                > w.consumed[Resource::Medicine.index()]
        {
            return false;
        }
        let [env, contact, infected, recovered, immunity, _, end_e, end_i, end_r] = self.counts;
        if env
            .checked_add(contact)
            .and_then(|x| x.checked_sub(infected))
            .and_then(|x| x.checked_sub(end_e))
            != Some(u64::from(current[0]))
            || infected
                .checked_sub(recovered)
                .and_then(|x| x.checked_sub(end_i))
                != Some(u64::from(current[1]))
            || recovered
                .checked_sub(immunity)
                .and_then(|x| x.checked_sub(end_r))
                != Some(u64::from(current[2]))
        {
            return false;
        }
        let mut recent = [0u64; 9];
        let first = self.next_event - self.events.len() as u64;
        let mut last = start;
        for (i, e) in self.events.iter().enumerate() {
            if e.id != first + i as u64
                || e.day < last
                || e.day > latest
                || w.entities
                    .get(&e.actor)
                    .is_none_or(|a| a.species != SpeciesId::Human)
                || (e.kind == DiseaseEventKindV9::ContactExposure) != e.peer.is_some()
                || e.peer.is_some_and(|peer| {
                    peer == e.actor
                        || w.entities
                            .get(&peer)
                            .is_none_or(|a| a.species != SpeciesId::Human)
                })
            {
                return false;
            }
            recent[e.kind.index()] += 1;
            last = e.day;
        }
        recent.iter().enumerate().all(|(i, v)| *v <= self.counts[i])
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn risky_cell(seed: u64) -> Option<Position> {
        (-5..=5)
            .flat_map(|x| {
                (-5..=5).map(move |y| Position {
                    x: x * CHUNK_SIDE,
                    y: y * CHUNK_SIDE,
                })
            })
            .find(|p| {
                matches!(
                    terrain_for(seed, p.chunk()),
                    Terrain::Wetlands | Terrain::Coast
                )
            })
    }
    fn cohort(seed: u64) -> Option<WorldV3> {
        let p = risky_cell(seed)?;
        let mut w = WorldV3::synthetic_region_v9(seed, 1).unwrap();
        let founder = w.spawn_synthetic(SpeciesId::Human, 25, p).unwrap();
        let c = w.establish_settlement(founder, "Camp").unwrap();
        for n in 0..18 {
            let a = w.spawn_synthetic(SpeciesId::Human, 20 + n, p).unwrap();
            let _ = w.invite_member(c, a).unwrap();
        }
        w.retire_synthetic(1).unwrap();
        Some(w)
    }
    #[test]
    fn actual_local_environment_contact_recovery_and_replay() {
        let mut selected = None;
        for seed in 1..=24 {
            let Some(initial) = cohort(seed) else {
                continue;
            };
            let mut w = initial.clone();
            w.advance(70, u32::MAX).unwrap();
            let counts = w.disease_event_counts_v9().unwrap();
            if counts[DiseaseEventKindV9::EnvironmentalExposure.index()] > 0
                && counts[DiseaseEventKindV9::ContactExposure.index()] > 0
                && counts[DiseaseEventKindV9::Recovered.index()] > 0
                && counts[DiseaseEventKindV9::ImmunityEnded.index()] > 0
                && counts[DiseaseEventKindV9::Treated.index()] > 0
            {
                selected = Some((initial, w));
                break;
            }
        }
        let (mut split, w) =
            selected.expect("actual environment/contact/treatment/recovery game fixture");
        let mut p = split.advance(70, 11).unwrap();
        while p.pending_days > 0 {
            split = WorldV3::from_json(&split.to_json().unwrap()).unwrap();
            p = split.advance(0, 79).unwrap();
        }
        assert_eq!(split.hash().unwrap(), w.hash().unwrap());
        let pop = w.disease_population_v9().unwrap();
        assert_eq!(pop.iter().sum::<u32>(), w.get_living_humans());
        let counts = w.disease_event_counts_v9().unwrap();
        assert!(
            counts[DiseaseEventKindV9::Treated.index()] <= w.consumed[Resource::Medicine.index()]
        );
        assert!(w
            .disease_events_v9()
            .all(|e| e.kind != DiseaseEventKindV9::ContactExposure || e.peer.is_some()));
        assert!(w.valid());
        let mut forged = w.clone();
        forged
            .resilience_v9
            .as_mut()
            .unwrap()
            .disease
            .as_mut()
            .unwrap()
            .current[0] += 1;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
    }
    #[test]
    fn actual_infectious_actor_end_removes_local_contact_index_and_retains_history() {
        for seed in 1..=24 {
            let Some(mut w) = cohort(seed) else {
                continue;
            };
            for _ in 0..30 {
                w.advance(1, u32::MAX).unwrap();
                let id = w
                    .entities()
                    .find(|e| w.disease_stage_v9(e.id()) == Some(DiseaseStageV9::Infectious))
                    .map(Entity::id);
                if let Some(actor) = id {
                    let key = cell(w.entity(actor).unwrap().position());
                    let before = w.disease_event_counts_v9().unwrap()
                        [DiseaseEventKindV9::InfectiousEnded.index()];
                    assert!(w
                        .resilience_v9
                        .as_ref()
                        .unwrap()
                        .disease
                        .as_ref()
                        .unwrap()
                        .infectious[&key]
                        .contains(&actor));
                    let mut corrupted = w.clone();
                    corrupted
                        .resilience_v9
                        .as_mut()
                        .unwrap()
                        .disease
                        .as_mut()
                        .unwrap()
                        .infectious
                        .clear();
                    assert!(WorldV3::from_json(&corrupted.to_json().unwrap()).is_err());
                    w.retire_synthetic(actor).unwrap();
                    assert!(w.disease_stage_v9(actor).is_none());
                    assert_eq!(
                        w.disease_event_counts_v9().unwrap()
                            [DiseaseEventKindV9::InfectiousEnded.index()],
                        before + 1
                    );
                    assert!(w
                        .resilience_v9
                        .as_ref()
                        .unwrap()
                        .disease
                        .as_ref()
                        .unwrap()
                        .infectious
                        .get(&key)
                        .is_none_or(|set| !set.contains(&actor)));
                    assert!(w.valid());
                    return;
                }
            }
        }
        panic!("no actual infectious fixture");
    }
    #[test]
    fn fictional_environmental_exposure_hook_requires_actual_untreated_water_flag() {
        // Focused hook-level fixture: production integration supplies actual
        // water consumption flags, verified separately by v6 treatment tests.
        // The hypothetical identical roll is not a real-world risk estimate.
        let seed = 7;
        let mut w = WorldV3::synthetic_region_v9(seed, 1).unwrap();
        let day = (1..=100)
            .find(|d| {
                let roll =
                    mix(seed ^ 1u64.rotate_left(31) ^ u64::from(*d) ^ 0x712f_8bf5_34de_837a) % 100;
                (8..16).contains(&roll)
            })
            .unwrap();
        let mut potable = w.clone();
        let mut no_drink = w.clone();
        assert_eq!(w.disease_step_v9(1, day, true, 4, false), 0);
        assert_eq!(w.disease_stage_v9(1), Some(DiseaseStageV9::Exposed));
        assert_eq!(potable.disease_step_v9(1, day, true, 4, true), 0);
        assert_eq!(
            potable.disease_stage_v9(1),
            Some(DiseaseStageV9::Susceptible)
        );
        assert_eq!(no_drink.disease_step_v9(1, day, false, 4, false), 0);
        assert_eq!(
            no_drink.disease_stage_v9(1),
            Some(DiseaseStageV9::Susceptible)
        );
    }
}
