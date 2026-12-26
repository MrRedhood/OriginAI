//! Version 8 bounded actual survey expeditions and evidence-based primitive
//! research. Independent Rust state; older snapshots never invent knowledge.
use super::*;
mod agenda_v8;
mod expedition_v8;
pub use agenda_v8::ScienceAgendaV8;
mod research_v8;
pub use expedition_v8::{ExpeditionStatusV8, ExpeditionV8, SurveyObservationV8};
pub use research_v8::{ResearchStatusV8, ResearchV8, SurveyTechnologyV8};
const EXPEDITION_LIMIT: usize = 20_000;
const ARCHIVE_LIMIT: usize = 64;
const RESEARCH_LIMIT: usize = 10_000;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScienceV8 {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    agendas: BTreeMap<u64, ScienceAgendaV8>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    failed_evidence: BTreeMap<u64, BTreeSet<[u64; 2]>>,
    next_expedition: u64,
    expeditions: BTreeMap<u64, ExpeditionV8>,
    active_expeditions: BTreeMap<u64, u64>,
    archives: BTreeMap<u64, VecDeque<u64>>,
    next_research: u64,
    research: BTreeMap<u64, ResearchV8>,
    active_research: BTreeMap<u64, u64>,
    technology: BTreeMap<u64, SurveyTechnologyV8>,
}
impl Default for ScienceV8 {
    fn default() -> Self {
        Self {
            next_expedition: 1,
            agendas: BTreeMap::new(),
            failed_evidence: BTreeMap::new(),
            expeditions: BTreeMap::new(),
            active_expeditions: BTreeMap::new(),
            archives: BTreeMap::new(),
            next_research: 1,
            research: BTreeMap::new(),
            active_research: BTreeMap::new(),
            technology: BTreeMap::new(),
        }
    }
}
impl WorldV3 {
    pub fn enable_v8(&mut self) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.science_v8.is_some() {
            return Ok(());
        }
        if self.spatial_version() != 7 {
            return Err(V3Error::Invalid);
        }
        self.science_v8 = Some(ScienceV8::default());
        Ok(())
    }
    pub fn canonical_v8(seed: u64) -> Self {
        let mut w = Self::canonical_v7(seed);
        w.enable_v8().expect("arrival");
        w
    }
    pub fn synthetic_region_v8(seed: u64, count: usize) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_v7(seed, count)?;
        w.enable_v8()?;
        Ok(w)
    }
    pub fn expedition_v8(&self, id: u64) -> Option<&ExpeditionV8> {
        self.science_v8.as_ref()?.expeditions.get(&id)
    }
    pub fn expeditions_v8(&self) -> impl Iterator<Item = &ExpeditionV8> {
        self.science_v8.iter().flat_map(|s| s.expeditions.values())
    }
    pub fn survey_archive_v8(&self, settlement: u64) -> impl Iterator<Item = &SurveyObservationV8> {
        self.science_v8.iter().flat_map(move |s| {
            s.archives
                .get(&settlement)
                .into_iter()
                .flatten()
                .filter_map(move |id| s.expeditions.get(id)?.observation.as_ref())
        })
    }
    pub fn research_v8(&self, id: u64) -> Option<&ResearchV8> {
        self.science_v8.as_ref()?.research.get(&id)
    }
    pub fn research_records_v8(&self) -> impl Iterator<Item = &ResearchV8> {
        self.science_v8.iter().flat_map(|s| s.research.values())
    }
    pub fn survey_technology_v8(&self, id: u64) -> Option<&SurveyTechnologyV8> {
        self.science_v8.as_ref()?.technology.get(&id)
    }
    pub(in crate::world_v3) fn expedition_active_v8(&self, actor: u64) -> bool {
        self.science_v8
            .as_ref()
            .is_some_and(|s| s.active_expeditions.contains_key(&actor))
    }
    pub(in crate::world_v3) fn science_reserved_mass_v8(&self, settlement: u64) -> u32 {
        self.science_v8
            .as_ref()
            .and_then(|s| {
                s.active_research
                    .get(&settlement)
                    .and_then(|id| s.research.get(id))
                    .map(|r| {
                        r.reserved
                            .iter()
                            .try_fold(0u32, |a, v| a.checked_add(*v))
                            .unwrap_or(u32::MAX)
                    })
            })
            .unwrap_or(0)
    }
    pub(in crate::world_v3) fn validate_science_v8(&self, latest: u32, raw: &mut [u64; 6]) -> bool {
        self.science_v8.as_ref().is_none_or(|s| {
            self.governance_v7.is_some()
                && s.valid_expeditions(self, latest)
                && s.valid_research(self, latest, raw)
                && s.valid_agendas(self, latest)
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn camp(seed: u64) -> (WorldV3, u64) {
        let mut w = WorldV3::synthetic_region_v8(seed, 1).unwrap();
        let c = w.establish_settlement(1, "Camp").unwrap();
        for n in 0..9 {
            let a = w
                .spawn_synthetic(SpeciesId::Human, 22 + n, Position::ORIGIN)
                .unwrap();
            let _ = w.invite_member(c, a).unwrap();
        }
        (w, c)
    }
    const TARGET: Position = Position { x: 2, y: 0 };
    fn launch(w: &mut WorldV3, actor: u64) -> Option<u64> {
        w.gather(actor, Resource::Food, 8).ok()?;
        w.gather(actor, Resource::Water, 8).ok()?;
        let id = w.offer_expedition_v8(actor, TARGET, Resource::Stone).ok()?;
        (w.expedition_v8(id).unwrap().status == ExpeditionStatusV8::Outbound).then_some(id)
    }
    fn until_return(w: &mut WorldV3, ids: &[u64]) -> bool {
        for _ in 0..16 {
            if ids
                .iter()
                .all(|id| w.expedition_v8(*id).unwrap().status == ExpeditionStatusV8::Completed)
            {
                return true;
            }
            if ids.iter().any(|id| {
                matches!(
                    w.expedition_v8(*id).unwrap().status,
                    ExpeditionStatusV8::Abandoned | ExpeditionStatusV8::ParticipantEnded
                )
            }) {
                return false;
            }
            w.advance(1, u32::MAX).unwrap();
        }
        false
    }
    fn pending_pair() -> (WorldV3, u64, [u64; 2]) {
        for seed in 1..=48 {
            let (mut w, c) = camp(seed);
            let members: Vec<_> = w.settlement(c).unwrap().members().collect();
            let mut ids = Vec::new();
            for actor in members {
                if let Some(id) = launch(&mut w, actor) {
                    ids.push(id);
                    if ids.len() == 2 {
                        break;
                    }
                }
            }
            if ids.len() != 2 {
                continue;
            }
            let mut later = w.clone();
            if until_return(&mut later, &ids) {
                return (w, c, [ids[0], ids[1]]);
            }
        }
        panic!("no actual two-person local survey fixture");
    }
    fn return_pair() -> (WorldV3, u64, [u64; 2]) {
        let (mut w, c, ids) = pending_pair();
        assert!(until_return(&mut w, &ids));
        (w, c, ids)
    }
    fn proposer(w: &WorldV3, c: u64) -> Option<u64> {
        let pos = w.settlement(c)?.position();
        w.settlement(c)?.members().find(|id| {
            w.entity(*id).is_some_and(|a| {
                a.life() == Life::Alive
                    && a.position() == pos
                    && a.health >= 60
                    && a.fatigue <= 70
                    && a.hunger == 0
                    && a.thirst == 0
            }) && !w.minor_v5(*id)
                && !w.expedition_active_v8(*id)
        })
    }
    fn put_materials(w: &mut WorldV3, c: u64, actor: u64) {
        for r in [Resource::Stone, Resource::Fiber] {
            w.gather(actor, r, 2).unwrap();
            w.deposit(actor, c, r, 2).unwrap();
        }
    }
    #[test]
    fn real_travel_two_station_days_returned_observations_and_replay() {
        let (mut w, c, ids) = pending_pair();
        let first = w.expedition_v8(ids[0]).unwrap().actor;
        assert_eq!(
            w.request_destination(first, Position::ORIGIN),
            Err(V3Error::Busy)
        );
        assert!(w.survey_archive_v8(c).next().is_none());
        let stone = w.gathered[Resource::Stone.index()];
        let initial = w.clone();
        let start = w.day;
        assert!(until_return(&mut w, &ids));
        assert_eq!(w.gathered[Resource::Stone.index()], stone);
        let days = w.day - start;
        let mut split = initial;
        let mut p = split.advance(days, 1).unwrap();
        while p.pending_days > 0 {
            split = WorldV3::from_json(&split.to_json().unwrap()).unwrap();
            p = split.advance(0, 31).unwrap();
        }
        assert_eq!(split.hash().unwrap(), w.hash().unwrap());
        assert_eq!(w.survey_archive_v8(c).count(), 2);
        for id in ids {
            let e = w.expedition_v8(id).unwrap();
            let o = e.observation.as_ref().unwrap();
            assert_eq!(e.required_survey_days, 2);
            assert_eq!(e.survey_progress, 2);
            assert!(
                e.arrived_day.unwrap() > e.posted_day
                    && o.day >= e.arrived_day.unwrap() + 2
                    && e.ended_day.unwrap() > o.day
            );
            assert!(e.food_used >= 3 && e.water_used >= 3);
            assert_eq!(o.resource, Resource::Stone);
            assert_eq!(o.position, TARGET);
            assert!(o.available > 0 && o.available <= o.capacity);
            assert!(w
                .entity(e.actor)
                .unwrap()
                .mind
                .knowledge()
                .iter()
                .any(|f| f.kind == FactKind::Resource(Resource::Stone) && f.position == TARGET));
        }
        assert!(w.valid());
        let mut forged = w.clone();
        let o = forged
            .science_v8
            .as_mut()
            .unwrap()
            .expeditions
            .get_mut(&ids[0])
            .unwrap()
            .observation
            .as_mut()
            .unwrap();
        o.available = o.capacity + 1;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
    }
    #[test]
    fn actual_research_materials_four_days_and_independent_validation_unlock_faster_survey() {
        let (mut w, c, ids) = return_pair();
        let a = proposer(&w, c).unwrap();
        put_materials(&mut w, c, a);
        let first = w.propose_survey_research_v8(a, c, ids[0], ids[1]).unwrap();
        assert_eq!(w.science_reserved_mass_v8(c), 4);
        assert_eq!(
            w.withdraw(a, c, Resource::Stone, 1),
            Err(V3Error::Insufficient)
        );
        w.cancel_survey_research_v8(a, first).unwrap();
        assert_eq!(w.settlement(c).unwrap().stock(Resource::Stone), 2);
        let id = w.propose_survey_research_v8(a, c, ids[0], ids[1]).unwrap();
        let before = w.consumed;
        let start = w.day;
        for _ in 0..31 {
            if w.research_v8(id).unwrap().status != ResearchStatusV8::Open {
                break;
            }
            w.advance(1, u32::MAX).unwrap();
        }
        let r = w.research_v8(id).unwrap();
        assert_eq!(r.status, ResearchStatusV8::Validated);
        assert_eq!(r.progress, 4);
        assert!(r.ended_day.unwrap() >= start + 4);
        assert!(
            r.validator.is_some()
                && r.validator != r.lead
                && !r.trial_workers.contains(&r.validator)
        );
        assert_eq!(
            w.consumed[Resource::Stone.index()],
            before[Resource::Stone.index()] + 2
        );
        assert_eq!(
            w.consumed[Resource::Fiber.index()],
            before[Resource::Fiber.index()] + 2
        );
        assert_eq!(w.science_reserved_mass_v8(c), 0);
        assert_eq!(w.survey_technology_v8(c).unwrap().survey_days, 1);
        let mut faster = None;
        for n in 0..12 {
            let worker = w
                .spawn_synthetic(SpeciesId::Human, 23 + n, Position::ORIGIN)
                .unwrap();
            if w.invite_member(c, worker).unwrap() {
                if let Some(e) = launch(&mut w, worker) {
                    faster = Some(e);
                    break;
                }
            }
        }
        let e = w
            .expedition_v8(faster.expect("actual accepting later surveyor"))
            .unwrap();
        assert_eq!(e.required_survey_days, 1);
        assert!(w.valid());
    }
    #[test]
    fn research_timeout_returns_actual_unspent_reserves() {
        let (mut w, c, ids) = return_pair();
        let a = proposer(&w, c).unwrap();
        put_materials(&mut w, c, a);
        let id = w.propose_survey_research_v8(a, c, ids[0], ids[1]).unwrap();
        let members: Vec<_> = w.settlement(c).unwrap().members().collect();
        w.spawn_synthetic(SpeciesId::Human, 25, Position { x: 5, y: 0 })
            .unwrap();
        for actor in members {
            w.retire_synthetic(actor).unwrap();
        }
        w.advance(31, u32::MAX).unwrap();
        assert_eq!(w.research_v8(id).unwrap().status, ResearchStatusV8::Expired);
        assert_eq!(w.settlement(c).unwrap().stock(Resource::Stone), 2);
        assert_eq!(w.settlement(c).unwrap().stock(Resource::Fiber), 2);
        assert!(w.survey_technology_v8(c).is_none());
        assert!(w.valid());
    }
    #[test]
    fn v7_source_bytes_and_no_invented_science_on_upgrade() {
        let old = WorldV3::canonical_v7(7);
        let bytes = old.to_json().unwrap();
        let h = old.hash().unwrap();
        let mut upgraded = WorldV3::from_json(&bytes).unwrap();
        upgraded.enable_v8().unwrap();
        assert_eq!(upgraded.spatial_version(), 8);
        assert!(upgraded.expeditions_v8().next().is_none());
        assert!(upgraded.research_records_v8().next().is_none());
        assert_eq!(old.to_json().unwrap(), bytes);
        assert_eq!(old.hash().unwrap(), h);
        assert!(upgraded.valid());
    }
    #[test]
    fn changed_actual_field_stock_fails_calibration_and_consumes_trials_without_unlock() {
        for seed in 1..=48 {
            let (mut w, c) = camp(seed);
            let mut first = None;
            let members: Vec<_> = w.settlement(c).unwrap().members().collect();
            for actor in members {
                if let Some(id) = launch(&mut w, actor) {
                    first = Some(id);
                    break;
                }
            }
            let Some(first) = first else {
                continue;
            };
            if !until_return(&mut w, &[first]) {
                continue;
            }
            // Four explicit synthetic adults actually extract and retain Stone
            // from the surveyed procedural chunk; no observation is forged.
            for _ in 0..4 {
                let worker = w
                    .spawn_synthetic(SpeciesId::Human, 25, Position::ORIGIN)
                    .unwrap();
                w.gather(worker, Resource::Stone, 80).unwrap();
            }
            let mut second = None;
            for n in 0..12 {
                let worker = w
                    .spawn_synthetic(SpeciesId::Human, 24 + n, Position::ORIGIN)
                    .unwrap();
                if w.invite_member(c, worker).unwrap() {
                    if let Some(id) = launch(&mut w, worker) {
                        second = Some(id);
                        break;
                    }
                }
            }
            let Some(second) = second else {
                continue;
            };
            if !until_return(&mut w, &[second]) {
                continue;
            }
            let a = w
                .expedition_v8(first)
                .unwrap()
                .observation
                .as_ref()
                .unwrap();
            let b = w
                .expedition_v8(second)
                .unwrap()
                .observation
                .as_ref()
                .unwrap();
            assert_eq!(a.capacity, b.capacity);
            assert!(a.available.abs_diff(b.available) > a.capacity / 5);
            let Some(actor) = proposer(&w, c) else {
                continue;
            };
            put_materials(&mut w, c, actor);
            let id = w
                .propose_survey_research_v8(actor, c, first, second)
                .unwrap();
            let before = w.consumed;
            for _ in 0..31 {
                if w.research_v8(id).unwrap().status != ResearchStatusV8::Open {
                    break;
                }
                w.advance(1, u32::MAX).unwrap();
            }
            if w.research_v8(id).unwrap().status != ResearchStatusV8::Failed {
                continue;
            }
            assert_eq!(w.research_v8(id).unwrap().progress, 4);
            assert_eq!(
                w.consumed[Resource::Stone.index()],
                before[Resource::Stone.index()] + 2
            );
            assert_eq!(
                w.consumed[Resource::Fiber.index()],
                before[Resource::Fiber.index()] + 2
            );
            assert!(w.survey_technology_v8(c).is_none());
            if let Some(actor) = proposer(&w, c) {
                assert_eq!(
                    w.propose_survey_research_v8(actor, c, second, first),
                    Err(V3Error::Invalid)
                );
            }
            assert!(w.valid());
            return;
        }
        panic!("no actual failed comparative calibration fixture");
    }
    #[test]
    fn optional_agenda_autonomously_prepares_surveys_and_real_research() {
        for seed in 1..=40 {
            let (mut w, c) = camp(seed);
            let candidates: Vec<_> = w.settlement(c).unwrap().members().collect();
            let mut configured = false;
            for a in candidates {
                if w.configure_science_agenda_v8(a, c, TARGET, Resource::Stone)
                    .is_ok()
                {
                    // Only communal experiment materials supplied, no actor
                    // expedition stock, no manual expedition/research proposal.
                    put_materials(&mut w, c, a);
                    configured = true;
                    break;
                }
            }
            if !configured {
                continue;
            }
            assert!(w.survey_archive_v8(c).next().is_none());
            assert!(w.expeditions_v8().next().is_none());
            let original = w.clone();
            for _ in 0..70 {
                w.advance(1, u32::MAX).unwrap();
                if w.survey_technology_v8(c).is_some() {
                    break;
                }
            }
            if w.survey_technology_v8(c).is_none() {
                continue;
            }
            let tech = w.survey_technology_v8(c).unwrap();
            let project = w.research_v8(tech.research).unwrap();
            assert_eq!(project.status, ResearchStatusV8::Validated);
            assert!(project.ended_day.unwrap() >= project.posted_day + 4);
            assert!(w.survey_archive_v8(c).count() >= 2);
            let a = w.expedition_v8(project.observations[0]).unwrap();
            let b = w.expedition_v8(project.observations[1]).unwrap();
            assert_ne!(a.actor, b.actor);
            assert!(
                a.initial_food >= a.supply_required
                    && a.initial_water >= a.supply_required
                    && a.food_used > 0
                    && a.water_used > 0
            );
            assert!(b.initial_food >= b.supply_required && b.initial_water >= b.supply_required);
            assert!(
                w.gathered[Resource::Food.index()] > 0 && w.gathered[Resource::Water.index()] > 0
            );
            let days = w.day;
            let mut split = original;
            let mut p = split.advance(days, 13).unwrap();
            while p.pending_days > 0 {
                split = WorldV3::from_json(&split.to_json().unwrap()).unwrap();
                p = split.advance(0, 97).unwrap();
            }
            assert_eq!(split.hash().unwrap(), w.hash().unwrap());
            assert!(w.valid());
            let mut corrupt = w.clone();
            corrupt
                .science_v8
                .as_mut()
                .unwrap()
                .agendas
                .get_mut(&c)
                .unwrap()
                .target = Position {
                x: i32::MAX,
                y: i32::MAX,
            };
            assert!(WorldV3::from_json(&corrupt.to_json().unwrap()).is_err());
            return;
        }
        panic!("no genuinely autonomous science agenda fixture");
    }
    #[test]
    fn agenda_requests_real_missing_experimental_materials_without_inventing_stock() {
        // Existing actual returned observations provide the prerequisites.
        let (mut w, c, _) = return_pair();
        let pos = w.settlement(c).unwrap().position();
        let members: Vec<_> = w.settlement(c).unwrap().members().collect();
        let mut configured = false;
        for actor in members {
            if w.entity(actor).unwrap().position() == pos
                && w.configure_science_agenda_v8(actor, c, TARGET, Resource::Stone)
                    .is_ok()
            {
                configured = true;
                break;
            }
        }
        assert!(configured);
        assert_eq!(w.settlement(c).unwrap().stock(Resource::Stone), 0);
        assert_eq!(w.settlement(c).unwrap().stock(Resource::Fiber), 0);
        for _ in 0..18 {
            w.advance(1, u32::MAX).unwrap();
            if [Resource::Stone, Resource::Fiber].iter().all(|r| {
                w.tasks_v4()
                    .any(|t| t.settlement == c && t.kind == TaskKindV4::Supply(*r))
            }) {
                break;
            }
        }
        assert!([Resource::Stone, Resource::Fiber]
            .iter()
            .all(|r| w.tasks_v4().any(|t| t.settlement == c
                && t.kind == TaskKindV4::Supply(*r)
                && t.required <= 2)));
        assert!(w.valid());
    }
}
