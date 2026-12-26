//! v5 first human lifecycle slice. All romance and parenthood choices arise
//! independently in adult agents; private intimacy is never depicted or commanded.
//! No pregnancy/birth is created by this module. Parentage records are reserved
//! for later validated birth transactions; guardianship is functional here.
use super::*;
const REL_LIMIT: usize = 4;
const GUARDIAN_LIMIT: usize = 2;
const EVENT_LIMIT: usize = 256;
const ADULT: u32 = 18;
const CONSENT_DAYS: u32 = 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HumanRole {
    Gestational,
    Donor,
    Unspecified,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LifeStageV5 {
    Infant,
    YoungChild,
    Child,
    Adolescent,
    Adult,
    Elder,
}
pub fn life_stage_v5(age: u32) -> LifeStageV5 {
    match age {
        0 => LifeStageV5::Infant,
        1..=5 => LifeStageV5::YoungChild,
        6..=12 => LifeStageV5::Child,
        13..=17 => LifeStageV5::Adolescent,
        18..=64 => LifeStageV5::Adult,
        _ => LifeStageV5::Elder,
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RomanceChoice {
    #[default]
    Undecided,
    Interested,
    Love,
    Declined,
    Withdrawn,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ParenthoodChoice {
    #[default]
    Undecided,
    Willing,
    Declined,
    Postponed,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommitmentChoice {
    #[default]
    Undecided,
    Willing,
    Declined,
    Withdrawn,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RomanticEdgeV5 {
    pub peer: u64,
    pub meetings: u16,
    pub attraction: u8,
    pub affection: u8,
    pub trust: u8,
    pub first_contact: u32,
    pub last_contact: u32,
    pub choice: RomanceChoice,
    pub choice_day: u32,
    pub parenthood: ParenthoodChoice,
    pub parenthood_day: u32,
    pub commitment: CommitmentChoice,
    pub commitment_day: u32,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HumanProfileV5 {
    pub role: HumanRole,
    pub genome: HumanGenomeV5,
    pub romantic_drive: u8,
    pub parenthood_drive: u8,
    pub parents: Option<[u64; 2]>,
    pub birth_day: Option<u32>,
    pub guardians: Vec<u64>,
    pub former_guardians: Vec<u64>,
    pub romance: Vec<RomanticEdgeV5>,
    pub last_abuse: Option<(u32, u64)>,
}
impl HumanProfileV5 {
    fn edge(&self, peer: u64) -> Option<&RomanticEdgeV5> {
        self.romance.iter().find(|e| e.peer == peer)
    }
    fn edge_mut(&mut self, peer: u64, day: u32) -> Option<&mut RomanticEdgeV5> {
        let i = if let Some(i) = self.romance.iter().position(|e| e.peer == peer) {
            i
        } else {
            if self.romance.len() == REL_LIMIT {
                let i = self
                    .romance
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| e.choice != RomanceChoice::Love)
                    .min_by_key(|(_, e)| {
                        (
                            u16::from(e.affection) + u16::from(e.trust),
                            e.last_contact,
                            e.peer,
                        )
                    })
                    .map(|(i, _)| i)?;
                self.romance.remove(i);
            }
            self.romance.push(RomanticEdgeV5 {
                peer,
                meetings: 0,
                attraction: 0,
                affection: 0,
                trust: 30,
                first_contact: day,
                last_contact: day,
                choice: RomanceChoice::Undecided,
                choice_day: day,
                parenthood: ParenthoodChoice::Undecided,
                parenthood_day: day,
                commitment: CommitmentChoice::Undecided,
                commitment_day: day,
            });
            self.romance.len() - 1
        };
        Some(&mut self.romance[i])
    }
}
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FamilyEventKind {
    InterestChanged,
    LoveChosen,
    ParenthoodChanged,
    GuardianshipAccepted,
    GuardianshipRefused,
    CareProvided,
    AbusiveDirectiveRefused,
    Conceived,
    PregnancyLost,
    Birth,
    LifeEnded,
    CommitmentChanged,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FamilyEventV5 {
    pub id: u64,
    pub day: u32,
    pub actor: u64,
    pub peer: u64,
    pub kind: FamilyEventKind,
    pub amount: u32,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HumanWorldV5 {
    profiles: BTreeMap<u64, HumanProfileV5>,
    next_event: u64,
    event_counts: [u64; 12],
    recent: VecDeque<FamilyEventV5>,
}
impl HumanWorldV5 {
    fn shrink_profile_buffers(p: &mut HumanProfileV5) {
        p.guardians.shrink_to_fit();
        p.former_guardians.shrink_to_fit();
        p.romance.shrink_to_fit();
    }
    pub(super) fn shrink_retained_profile(&mut self, id: u64) {
        if let Some(p) = self.profiles.get_mut(&id) {
            Self::shrink_profile_buffers(p);
        }
    }
    // Both maps are already ID-sorted; merge once without allocating or
    // repeated BTreeMap lookups when restoring a historical-heavy world.
    pub(super) fn shrink_all_retained_profiles(&mut self, entities: &BTreeMap<u64, Entity>) {
        let mut actors = entities.iter().peekable();
        for (&id, p) in &mut self.profiles {
            while actors.peek().is_some_and(|(eid, _)| **eid < id) {
                actors.next();
            }
            if actors
                .peek()
                .is_some_and(|(eid, e)| **eid == id && e.life != Life::Alive)
            {
                Self::shrink_profile_buffers(p);
            }
        }
    }
    #[cfg(test)]
    pub(super) fn reserve_retained_test_profile(&mut self, id: u64) {
        if let Some(p) = self.profiles.get_mut(&id) {
            p.guardians.reserve(32);
            p.former_guardians.reserve(32);
            p.romance.reserve(32);
        }
    }
}
impl Default for HumanWorldV5 {
    fn default() -> Self {
        Self {
            profiles: BTreeMap::new(),
            next_event: 1,
            event_counts: [0; 12],
            recent: VecDeque::new(),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ParenthoodGateV5 {
    Eligible,
    NotHuman,
    NotAdult,
    NotLiving,
    CloseKin,
    NotMutualLove,
    NotSharedIntent,
    IncompatibleBiology,
    HealthOrNeeds,
    NotCoLocated,
    StaleIntent,
    RecentCoercion,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GuardianReplyV5 {
    Accepted,
    RefusedCapacity,
    RefusedAdult,
    RefusedChild,
    RefusedHealth,
}

fn clamp_add(x: &mut u8, n: u8) {
    *x = x.saturating_add(n).min(100);
}
fn profile(seed: u64, id: u64, founder: bool, e: &Entity) -> HumanProfileV5 {
    let p = e.mind.personality();
    let role = if founder {
        if id == 1 {
            HumanRole::Donor
        } else {
            HumanRole::Gestational
        }
    } else {
        // Explicit synthetic profile generation; no claim about sex of any
        // real person, no ordinary births inferred from this deterministic fixture.
        if mix(seed ^ id.rotate_left(24) ^ 0x52b77a13).is_multiple_of(2) {
            HumanRole::Donor
        } else {
            HumanRole::Gestational
        }
    };
    let romantic_drive = ((u16::from(p.sociability)
        + u16::from(p.empathy)
        + u16::from(p.trust_disposition)
        + (mix(seed ^ id ^ 0xb318) % 101) as u16)
        / 4) as u8;
    let parenthood_drive = ((u16::from(p.cooperation)
        + u16::from(p.patience)
        + u16::from(p.empathy)
        + (mix(seed ^ id ^ 0x8207) % 101) as u16)
        / 4) as u8;
    HumanProfileV5 {
        role,
        genome: super::genetics_v5::initial_genome(seed, id, founder),
        romantic_drive,
        parenthood_drive,
        parents: None,
        birth_day: None,
        guardians: Vec::new(),
        former_guardians: Vec::new(),
        romance: Vec::new(),
        last_abuse: None,
    }
}
impl HumanWorldV5 {
    fn emit(&mut self, day: u32, actor: u64, peer: u64, kind: FamilyEventKind, amount: u32) {
        let id = self.next_event;
        self.next_event = self.next_event.saturating_add(1);
        self.event_counts[kind as usize] = self.event_counts[kind as usize].saturating_add(1);
        if self.recent.len() == EVENT_LIMIT {
            self.recent.pop_front();
        }
        self.recent.push_back(FamilyEventV5 {
            id,
            day,
            actor,
            peer,
            kind,
            amount,
        });
    }
    fn ancestors(&self, id: u64, depth: u8) -> BTreeSet<u64> {
        let mut seen = BTreeSet::new();
        let mut todo = VecDeque::from([(id, 0u8)]);
        while let Some((person, d)) = todo.pop_front() {
            if d >= depth {
                continue;
            }
            if let Some(parents) = self.profiles.get(&person).and_then(|p| p.parents) {
                for parent in parents {
                    if seen.insert(parent) {
                        todo.push_back((parent, d + 1));
                    }
                }
            }
        }
        seen
    }
    fn close_kin(&self, a: u64, b: u64) -> bool {
        if a == b {
            return true;
        }
        let Some(x) = self.profiles.get(&a) else {
            return false;
        };
        let Some(y) = self.profiles.get(&b) else {
            return false;
        };
        let ax = self.ancestors(a, 4);
        let by = self.ancestors(b, 4);
        ax.contains(&b)
            || by.contains(&a)
            || ax.iter().any(|id| by.contains(id))
            || x.guardians.contains(&b)
            || x.former_guardians.contains(&b)
            || y.guardians.contains(&a)
            || y.former_guardians.contains(&a)
            || x.guardians
                .iter()
                .chain(&x.former_guardians)
                .any(|id| y.guardians.contains(id) || y.former_guardians.contains(id))
    }
    fn valid(&self, w: &WorldV3, latest: u32) -> bool {
        if self.profiles.len()
            != w.entities
                .values()
                .filter(|e| e.species == SpeciesId::Human)
                .count()
            || self.recent.len() > EVENT_LIMIT
            || self.next_event == 0
            || self
                .event_counts
                .iter()
                .try_fold(0u64, |a, &b| a.checked_add(b))
                != Some(self.next_event - 1)
        {
            return false;
        }
        for (&id, p) in &self.profiles {
            let Some(e) = w.entities.get(&id) else {
                return false;
            };
            if e.species != SpeciesId::Human
                || p.romantic_drive > 100
                || p.parenthood_drive > 100
                || p.guardians.len() > GUARDIAN_LIMIT
                || p.former_guardians.len() > 8
                || !w.validate_genome_v5(id)
                || p.romance.len() > REL_LIMIT
            {
                return false;
            }
            if w.scenario == ScenarioV3::Canonical
                && id <= 5
                && p.role
                    != if id == 1 {
                        HumanRole::Donor
                    } else {
                        HumanRole::Gestational
                    }
            {
                return false;
            }
            if p.parents.is_some_and(|parents| {
                parents[0] == parents[1]
                    || parents
                        .iter()
                        .any(|x| *x >= id || !self.profiles.contains_key(x))
            }) {
                return false;
            }
            if p.guardians.iter().enumerate().any(|(i, g)| {
                *g == id
                    || p.guardians[..i].contains(g)
                    || !self.profiles.contains_key(g)
                    || w.entities.get(g).is_none_or(|a| a.age_years < ADULT)
            }) {
                return false;
            }
            if p.former_guardians.iter().enumerate().any(|(i, g)| {
                *g == id
                    || p.guardians.contains(g)
                    || p.former_guardians[..i].contains(g)
                    || !self.profiles.contains_key(g)
                    || w.entities.get(g).is_none_or(|e| e.age_years < ADULT)
            }) {
                return false;
            }
            if e.age_years < ADULT && !p.romance.is_empty() {
                return false;
            }
            if p.last_abuse.is_some_and(|(day, peer)| {
                day > latest || peer == id || !self.profiles.contains_key(&peer)
            }) {
                return false;
            }
            for (i, r) in p.romance.iter().enumerate() {
                if r.peer == id
                    || p.romance[..i].iter().any(|x| x.peer == r.peer)
                    || !self.profiles.contains_key(&r.peer)
                    || w.entities.get(&r.peer).is_none_or(|p| p.age_years < ADULT)
                    || self.close_kin(id, r.peer)
                    || r.meetings == 0
                    || [r.attraction, r.affection, r.trust]
                        .into_iter()
                        .any(|v| v > 100)
                    || r.first_contact > r.last_contact
                    || r.last_contact > latest
                    || r.choice_day > latest
                    || r.parenthood_day > latest
                    || r.commitment_day > latest
                    || r.commitment == CommitmentChoice::Willing && r.choice != RomanceChoice::Love
                    || r.choice == RomanceChoice::Love && (r.meetings < 8 || r.affection < 35)
                    || r.parenthood == ParenthoodChoice::Willing && r.choice != RomanceChoice::Love
                {
                    return false;
                }
            }
        }
        let first = self.next_event.saturating_sub(self.recent.len() as u64);
        self.recent.iter().enumerate().all(|(i, e)| {
            e.id == first + i as u64
                && e.day <= latest
                && self.profiles.contains_key(&e.actor)
                && if e.kind == FamilyEventKind::LifeEnded {
                    e.peer == 0
                } else {
                    e.actor != e.peer && self.profiles.contains_key(&e.peer)
                }
                && if e.kind == FamilyEventKind::CareProvided {
                    (1..=2).contains(&e.amount)
                } else {
                    e.amount == 0
                }
        })
    }
}
impl WorldV3 {
    pub fn enable_v5(&mut self) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.humans_v5.is_some() {
            return Ok(());
        }
        if !self.cognition_v4 {
            return Err(V3Error::Invalid);
        }
        if self.entities.values().any(|e| {
            e.species == SpeciesId::Human
                && e.age_years < ADULT
                && (e.destination.is_some()
                    || self.migrating_v4(e.id)
                    || self.worker_v4(e.id).is_some()
                    || e.cognition_v4()
                        .and_then(|c| c.plan)
                        .is_some_and(|p| p.status == PlanStatus::Active))
        }) {
            return Err(V3Error::Invalid);
        }
        let mut state = HumanWorldV5::default();
        for (&id, e) in &self.entities {
            if e.species == SpeciesId::Human {
                state.profiles.insert(
                    id,
                    profile(
                        self.seed,
                        id,
                        self.scenario == ScenarioV3::Canonical && id <= 5,
                        e,
                    ),
                );
            }
        }
        self.humans_v5 = Some(state);
        self.pregnancy_v5 = Some(PregnancyWorldV5::default());
        Ok(())
    }
    pub fn canonical_v5(seed: u64) -> Self {
        let mut w = Self::canonical_v4(seed);
        w.enable_v5().expect("arrival");
        w
    }
    pub fn synthetic_region_v5(seed: u64, count: usize) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_v4(seed, count)?;
        w.enable_v5()?;
        Ok(w)
    }
    pub fn human_profile_v5(&self, id: u64) -> Option<&HumanProfileV5> {
        self.humans_v5.as_ref()?.profiles.get(&id)
    }
    pub fn family_events_v5(&self) -> impl Iterator<Item = &FamilyEventV5> {
        self.humans_v5.iter().flat_map(|f| f.recent.iter())
    }
    pub fn family_event_counts_v5(&self) -> Option<[u64; 12]> {
        self.humans_v5.as_ref().map(|s| s.event_counts)
    }
    pub fn life_stage_for_v5(&self, id: u64) -> Option<LifeStageV5> {
        self.human_profile_v5(id)?;
        Some(life_stage_v5(self.entity(id)?.age_years))
    }
    pub(super) fn minor_v5(&self, id: u64) -> bool {
        self.human_profile_v5(id).is_some() && self.entities[&id].age_years < ADULT
    }
    pub(super) fn register_human_v5(&mut self, id: u64) {
        let Some(s) = &mut self.humans_v5 else {
            return;
        };
        let e = &self.entities[&id];
        if e.species == SpeciesId::Human {
            s.profiles.insert(
                id,
                profile(
                    self.seed,
                    id,
                    self.scenario == ScenarioV3::Canonical && id <= 5,
                    e,
                ),
            );
        }
    }
    pub(super) fn family_emit_v5(
        &mut self,
        day: u32,
        actor: u64,
        peer: u64,
        kind: FamilyEventKind,
        amount: u32,
    ) {
        if let Some(f) = &mut self.humans_v5 {
            f.emit(day, actor, peer, kind, amount);
        }
    }
    #[cfg(test)]
    pub(super) fn corrupt_genome_fixture_v5(&mut self, id: u64) {
        self.humans_v5
            .as_mut()
            .unwrap()
            .profiles
            .get_mut(&id)
            .unwrap()
            .genome
            .founder_lineage_mask = 31;
    }
    pub(super) fn register_birth_profile_v5(
        &mut self,
        child: u64,
        gestator: u64,
        donor: u64,
        day: u32,
    ) {
        let genome = super::genetics_v5::inherited_genome(
            self.seed,
            child,
            self.genome_v5(gestator).expect("birth parent"),
            self.genome_v5(donor).expect("birth parent"),
        );
        self.entities
            .get_mut(&child)
            .unwrap()
            .mind
            .apply_predispositions_v5(genome.temperament);
        let living = self
            .entities
            .get(&donor)
            .is_some_and(|e| e.life == Life::Alive);
        let p = self
            .humans_v5
            .as_mut()
            .unwrap()
            .profiles
            .get_mut(&child)
            .unwrap();
        p.parents = Some([gestator, donor]);
        p.genome = genome;
        p.birth_day = Some(day);
        p.guardians.push(gestator);
        if living {
            p.guardians.push(donor);
        }
    }
    pub(super) fn validate_humans_v5(&self, latest: u32) -> bool {
        self.humans_v5
            .as_ref()
            .is_none_or(|f| self.cognition_v4 && f.valid(self, latest))
    }
    pub fn mutually_in_love_v5(&self, a: u64, b: u64) -> bool {
        if a == b || self.minor_v5(a) || self.minor_v5(b) {
            return false;
        }
        self.entities.get(&a).is_some_and(|e| e.life == Life::Alive)
            && self.entities.get(&b).is_some_and(|e| e.life == Life::Alive)
            && self
                .human_profile_v5(a)
                .and_then(|p| p.edge(b))
                .is_some_and(|e| e.choice == RomanceChoice::Love)
            && self
                .human_profile_v5(b)
                .and_then(|p| p.edge(a))
                .is_some_and(|e| e.choice == RomanceChoice::Love)
    }
    pub fn mutually_committed_v5(&self, a: u64, b: u64) -> bool {
        self.mutually_in_love_v5(a, b)
            && self
                .human_profile_v5(a)
                .and_then(|p| p.edge(b))
                .is_some_and(|e| e.commitment == CommitmentChoice::Willing)
            && self
                .human_profile_v5(b)
                .and_then(|p| p.edge(a))
                .is_some_and(|e| e.commitment == CommitmentChoice::Willing)
    }
    pub fn parenthood_gate_v5(&self, a: u64, b: u64) -> ParenthoodGateV5 {
        self.parenthood_gate_at_v5(a, b, self.day)
    }
    pub(super) fn parenthood_gate_at_v5(&self, a: u64, b: u64, day: u32) -> ParenthoodGateV5 {
        let Some(s) = &self.humans_v5 else {
            return ParenthoodGateV5::NotHuman;
        };
        let (Some(x), Some(y)) = (self.entities.get(&a), self.entities.get(&b)) else {
            return ParenthoodGateV5::NotHuman;
        };
        let (Some(p), Some(q)) = (s.profiles.get(&a), s.profiles.get(&b)) else {
            return ParenthoodGateV5::NotHuman;
        };
        if x.age_years < ADULT || y.age_years < ADULT {
            return ParenthoodGateV5::NotAdult;
        }
        if x.life != Life::Alive || y.life != Life::Alive {
            return ParenthoodGateV5::NotLiving;
        }
        if s.close_kin(a, b) {
            return ParenthoodGateV5::CloseKin;
        }
        if !self.mutually_in_love_v5(a, b) {
            return ParenthoodGateV5::NotMutualLove;
        }
        let r = p.edge(b).unwrap();
        let t = q.edge(a).unwrap();
        if r.parenthood != ParenthoodChoice::Willing || t.parenthood != ParenthoodChoice::Willing {
            return ParenthoodGateV5::NotSharedIntent;
        }
        if day.saturating_sub(r.parenthood_day) > CONSENT_DAYS
            || day.saturating_sub(t.parenthood_day) > CONSENT_DAYS
        {
            return ParenthoodGateV5::StaleIntent;
        }
        let gestator = match (p.role, q.role) {
            (HumanRole::Gestational, HumanRole::Donor) => x,
            (HumanRole::Donor, HumanRole::Gestational) => y,
            _ => return ParenthoodGateV5::IncompatibleBiology,
        };
        // Recent abuse cannot create consent and imposes an explicit temporary
        // safety pause even when prior independent intent still exists.
        if [p.last_abuse, q.last_abuse]
            .into_iter()
            .flatten()
            .any(|(when, _)| day.saturating_sub(when) < 7)
        {
            return ParenthoodGateV5::RecentCoercion;
        }
        // Game-balancing thresholds, not medical advice or universal biology.
        if gestator.age_years > 45
            || x.health < 65
            || y.health < 65
            || x.hunger > 0
            || x.thirst > 0
            || y.hunger > 0
            || y.thirst > 0
            || x.fatigue >= 75
            || y.fatigue >= 75
            || x.mind.emotions().stress >= 80
            || y.mind.emotions().stress >= 80
        {
            return ParenthoodGateV5::HealthOrNeeds;
        }
        if x.position != y.position {
            return ParenthoodGateV5::NotCoLocated;
        }
        ParenthoodGateV5::Eligible
    }
    pub(super) fn encounter_v5(&mut self, a: u64, b: u64, day: u32) {
        let Some(s) = &self.humans_v5 else {
            return;
        };
        let (Some(x), Some(y)) = (self.entities.get(&a), self.entities.get(&b)) else {
            return;
        };
        let (Some(px), Some(_)) = (s.profiles.get(&a), s.profiles.get(&b)) else {
            return;
        };
        if a == b
            || x.age_years < ADULT
            || y.age_years < ADULT
            || x.life != Life::Alive
            || y.life != Life::Alive
            || x.position != y.position
            || s.close_kin(a, b)
        {
            return;
        }
        let p = x.mind.personality();
        let q = y.mind.personality();
        let distance = u16::from(p.sociability.abs_diff(q.sociability))
            + u16::from(p.empathy.abs_diff(q.empathy))
            + u16::from(p.patience.abs_diff(q.patience));
        let compatibility = 100u16.saturating_sub(distance / 3);
        let stress = x.mind.emotions().stress;
        let trust = x
            .cognition_v4()
            .and_then(|c| c.relationships.iter().find(|e| e.peer == b))
            .map_or(30, |e| e.trust);
        let willingness = ((u16::from(px.romantic_drive) + compatibility + u16::from(trust)) / 3)
            .saturating_sub(u16::from(stress / 3));
        let roll = mix(self.seed ^ a.rotate_left(13) ^ b.rotate_left(29) ^ u64::from(day)) % 100;
        let family_drive = px.parenthood_drive;
        let commitment_drive =
            (u16::from(p.cooperation) + u16::from(p.patience) + u16::from(100 - p.independence))
                / 3;
        let healthy =
            x.health >= 65 && x.hunger == 0 && x.thirst == 0 && x.fatigue < 75 && stress < 80;
        let state = self.humans_v5.as_mut().unwrap();
        let Some(r) = state.profiles.get_mut(&a).unwrap().edge_mut(b, day) else {
            return;
        };
        if r.meetings > 0 && r.last_contact == day {
            return;
        }
        r.last_contact = day;
        r.meetings = r.meetings.saturating_add(1);
        if roll < u64::from(willingness) {
            clamp_add(&mut r.attraction, 6);
            clamp_add(&mut r.affection, 5);
            clamp_add(&mut r.trust, 4);
        } else {
            r.attraction = r.attraction.saturating_sub(2);
            r.affection = r.affection.saturating_sub(1);
            if stress >= 80 {
                r.trust = r.trust.saturating_sub(1);
            }
        }
        let old = r.choice;
        r.choice = if old == RomanceChoice::Love && r.affection < 35 {
            RomanceChoice::Withdrawn
        } else if old == RomanceChoice::Love
            || (r.meetings >= 8
                && r.affection >= 60
                && r.trust >= 55
                && r.attraction >= 40
                && roll < u64::from(willingness))
        {
            RomanceChoice::Love
        } else if r.attraction >= 25 && r.affection >= 20 {
            RomanceChoice::Interested
        } else if r.meetings >= 10 && r.attraction < 10 {
            RomanceChoice::Declined
        } else {
            RomanceChoice::Undecided
        };
        let change = r.choice != old;
        let chosen = r.choice == RomanceChoice::Love;
        if change {
            r.choice_day = day;
        }
        let commitment_before = r.commitment;
        if !chosen {
            r.commitment = if commitment_before == CommitmentChoice::Willing {
                CommitmentChoice::Withdrawn
            } else {
                CommitmentChoice::Undecided
            };
        } else if r.commitment == CommitmentChoice::Undecided
            || day.saturating_sub(r.commitment_day) >= CONSENT_DAYS
        {
            let draw = mix(self.seed
                ^ a.rotate_left(5)
                ^ b.rotate_left(42)
                ^ u64::from(day / CONSENT_DAYS)
                ^ 0xc011)
                % 100;
            r.commitment = if draw < u64::from(commitment_drive) {
                CommitmentChoice::Willing
            } else {
                CommitmentChoice::Declined
            };
            r.commitment_day = day;
        }
        let commitment_changed = commitment_before != r.commitment;
        if commitment_changed {
            r.commitment_day = day;
        }
        let parent_before = r.parenthood;
        // Individual voluntary family planning only after one's own love choice.
        // The other actor's willingness is never written by this encounter.
        if !chosen {
            r.parenthood = ParenthoodChoice::Undecided;
        } else if !healthy {
            r.parenthood = ParenthoodChoice::Postponed;
        } else if r.parenthood == ParenthoodChoice::Undecided
            || day.saturating_sub(r.parenthood_day) >= CONSENT_DAYS
        {
            let draw = mix(self.seed
                ^ a.rotate_left(37)
                ^ b.rotate_left(9)
                ^ u64::from(day / CONSENT_DAYS)
                ^ 0xa31d)
                % 100;
            r.parenthood = if draw < u64::from(family_drive) {
                ParenthoodChoice::Willing
            } else {
                ParenthoodChoice::Declined
            };
            r.parenthood_day = day;
        }
        let parent_changed = parent_before != r.parenthood;
        if parent_changed {
            r.parenthood_day = day;
        }
        if change {
            state.emit(
                day,
                a,
                b,
                if chosen {
                    FamilyEventKind::LoveChosen
                } else {
                    FamilyEventKind::InterestChanged
                },
                0,
            );
        }
        if parent_changed {
            state.emit(day, a, b, FamilyEventKind::ParenthoodChanged, 0);
        }
        if commitment_changed {
            state.emit(day, a, b, FamilyEventKind::CommitmentChanged, 0);
        }
    }
    pub(super) fn family_step_v5(&mut self, actor: u64, day: u32) {
        if self.human_profile_v5(actor).is_none() || self.minor_v5(actor) {
            return;
        }
        let e = &self.entities[&actor];
        if e.life != Life::Alive {
            return;
        }
        let period = e.cognition_v4().map_or(1, |c| c.tier.period());
        if !(u64::from(day) + actor).is_multiple_of(u64::from(period)) {
            return;
        }
        let pos = e.position;
        let pivot = mix(self.seed ^ actor.rotate_left(7) ^ u64::from(day)) % self.next_id;
        let candidates = self.spatial_index.family_candidates(pos, actor, pivot);
        let peer = candidates.into_iter().find(|&b| {
            self.human_profile_v5(b).is_some()
                && !self.minor_v5(b)
                && !self.humans_v5.as_ref().unwrap().close_kin(actor, b)
        });
        if let Some(peer) = peer {
            self.encounter_v5(actor, peer, day);
            self.maybe_conceive_v5(actor, peer, day);
        }
        // Separation naturally weakens unreciprocated feelings; a persistent
        // bond is not erased simply because the camera or settlement is distant.
        if day.is_multiple_of(30) {
            let f = self
                .humans_v5
                .as_mut()
                .unwrap()
                .profiles
                .get_mut(&actor)
                .unwrap();
            for r in &mut f.romance {
                if day.saturating_sub(r.last_contact) >= 30 && r.choice != RomanceChoice::Love {
                    r.attraction = r.attraction.saturating_sub(1);
                    r.affection = r.affection.saturating_sub(1);
                }
            }
        }
    }
    pub fn offer_guardianship_v5(
        &mut self,
        adult: u64,
        child: u64,
    ) -> Result<GuardianReplyV5, V3Error> {
        self.ensure_boundary()?;
        let (Some(a), Some(c)) = (self.entities.get(&adult), self.entities.get(&child)) else {
            return Err(V3Error::Invalid);
        };
        let Some(f) = &self.humans_v5 else {
            return Err(V3Error::Invalid);
        };
        if adult == child
            || a.age_years < ADULT
            || c.age_years >= ADULT
            || a.life != Life::Alive
            || c.life != Life::Alive
            || a.position != c.position
            || !f.profiles.contains_key(&adult)
            || !f.profiles.contains_key(&child)
        {
            return Err(V3Error::Invalid);
        }
        if f.profiles[&child].guardians.contains(&adult) {
            return Err(V3Error::Invalid);
        }
        let p = a.mind.personality();
        let threshold = u64::from(
            (u16::from(p.empathy) + u16::from(p.cooperation) + u16::from(p.patience)) / 3,
        );
        let roll = mix(self.seed ^ adult.rotate_left(31) ^ child ^ u64::from(self.day)) % 100;
        let active: Vec<u64> = f.profiles[&child]
            .guardians
            .iter()
            .copied()
            .filter(|id| self.entities[id].life == Life::Alive)
            .collect();
        let retired: Vec<u64> = f.profiles[&child]
            .guardians
            .iter()
            .copied()
            .filter(|id| !active.contains(id))
            .collect();
        let reply = if active.len() >= GUARDIAN_LIMIT
            || f.profiles[&child].former_guardians.len() + retired.len() > 8
            || f.profiles[&child].former_guardians.contains(&adult)
        {
            GuardianReplyV5::RefusedCapacity
        } else if a.health < 55 || a.hunger > 0 || a.thirst > 0 {
            GuardianReplyV5::RefusedHealth
        } else if roll >= threshold {
            GuardianReplyV5::RefusedAdult
        } else if c.age_years >= 6
            && mix(self.seed ^ child.rotate_left(21) ^ adult ^ u64::from(self.day)) % 100
                >= u64::from(c.mind.personality().trust_disposition)
        {
            GuardianReplyV5::RefusedChild
        } else {
            GuardianReplyV5::Accepted
        };
        let f = self.humans_v5.as_mut().unwrap();
        if reply == GuardianReplyV5::Accepted {
            let p = f.profiles.get_mut(&child).unwrap();
            p.guardians = active;
            p.guardians.push(adult);
            p.former_guardians.extend(retired);
        }
        f.emit(
            self.day,
            adult,
            child,
            if reply == GuardianReplyV5::Accepted {
                FamilyEventKind::GuardianshipAccepted
            } else {
                FamilyEventKind::GuardianshipRefused
            },
            0,
        );
        Ok(reply)
    }
    /// Abusive player order is refused. Never writes attraction, consent or
    /// parenthood. Same-day repeats coalesce; no automatic violence or suicide.
    pub fn refuse_coercion_v5(&mut self, a: u64, b: u64) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if a == b
            || self.human_profile_v5(a).is_none()
            || self.human_profile_v5(b).is_none()
            || self.minor_v5(a)
            || self.minor_v5(b)
            || self.entities[&a].life != Life::Alive
            || self.entities[&b].life != Life::Alive
        {
            return Err(V3Error::Invalid);
        }
        for (actor, peer) in [(a, b), (b, a)] {
            let f = self.humans_v5.as_mut().unwrap();
            let p = f.profiles.get_mut(&actor).unwrap();
            if p.last_abuse.is_some_and(|(day, _)| day == self.day) {
                continue;
            }
            p.last_abuse = Some((self.day, peer));
            f.emit(
                self.day,
                actor,
                peer,
                FamilyEventKind::AbusiveDirectiveRefused,
                0,
            );
            self.entities.get_mut(&actor).unwrap().mind.react_abuse_v5();
        }
        Ok(())
    }
    /// Physical, voluntary care from an established guardian's own surplus
    /// before the child's daily meal. Never creates or teleports a resource.
    pub(super) fn child_supply_v5(&mut self, child: u64, day: u32) {
        if !self.minor_v5(child) {
            return;
        }
        let guardians = self.human_profile_v5(child).unwrap().guardians.clone();
        for adult in guardians {
            let a = &self.entities[&adult];
            let c = &self.entities[&child];
            if a.life != Life::Alive
                || a.age_years < ADULT
                || a.health < 40
                || a.position != c.position
            {
                continue;
            }
            let mut amount = 0;
            for r in [Resource::Food, Resource::Water] {
                if self.entities[&child].inventory(r) == 0
                    && self.entities[&adult].inventory(r) > 1
                    && self.inventory_space_v6(child) > 0
                {
                    self.entities.get_mut(&adult).unwrap().inventory[r.index()] -= 1;
                    self.entities.get_mut(&child).unwrap().inventory[r.index()] += 1;
                    amount += 1;
                }
            }
            if amount > 0 {
                self.humans_v5.as_mut().unwrap().emit(
                    day,
                    adult,
                    child,
                    FamilyEventKind::CareProvided,
                    amount,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boundary_upgrade_preserves_old_v4_and_founders_are_unscripted() {
        let mut old = WorldV3::canonical_v4(7);
        old.advance(3, u32::MAX).unwrap();
        let raw = old.to_json().unwrap();
        let hash = old.hash().unwrap();
        let mut new = WorldV3::from_json(&raw).unwrap();
        new.enable_v5().unwrap();
        assert_eq!(new.spatial_version(), 5);
        assert_eq!(old.spatial_version(), 4);
        assert_eq!(old.to_json().unwrap(), raw);
        assert_eq!(old.hash().unwrap(), hash);
        assert_eq!(new.get_living_humans(), old.get_living_humans());
        assert_eq!(new.gathered, old.gathered);
        assert_eq!(new.consumed, old.consumed);
        for (&id, e) in &old.entities {
            assert_eq!(new.entities[&id], *e);
            let p = new.human_profile_v5(id).unwrap();
            assert_eq!(
                p.role,
                if id == 1 {
                    HumanRole::Donor
                } else {
                    HumanRole::Gestational
                }
            );
            assert!(p.romance.is_empty() && p.parents.is_none() && p.guardians.is_empty());
        }
        assert_eq!(
            WorldV3::from_json(&new.to_json().unwrap())
                .unwrap()
                .hash()
                .unwrap(),
            new.hash().unwrap()
        );
        assert!(new.valid());
    }
    fn set_fixture_day(w: &mut WorldV3, day: u32) {
        // Local interaction unit fixture: preserve canonical pre-year age and
        // valid timestamps while isolating consent evaluation from travel.
        w.day = day;
        for e in w.entities.values_mut() {
            e.last_update = day;
            e.medical = HealthState::new(day);
        }
    }
    #[test]
    fn mutual_love_and_affirmative_parenthood_are_separate_independent_decisions() {
        let mut eligible = None;
        for seed in 1..40 {
            let mut w = WorldV3::canonical_v5(seed);
            for day in 1..=240 {
                set_fixture_day(&mut w, day);
                w.encounter_v5(1, 2, day);
                // Directed evaluation cannot write the second actor's choice.
                if day == 1 {
                    assert!(w.human_profile_v5(2).unwrap().edge(1).is_none());
                }
                w.encounter_v5(2, 1, day);
                if w.parenthood_gate_v5(1, 2) == ParenthoodGateV5::Eligible {
                    eligible = Some(w);
                    break;
                }
            }
            if eligible.is_some() {
                break;
            }
        }
        let mut w = eligible.expect("independently consenting deterministic fixture");
        assert!(w.mutually_in_love_v5(1, 2));
        assert_eq!(w.get_living_humans(), 5);
        assert_eq!(w.parenthood_gate_v5(1, 2), ParenthoodGateV5::Eligible);
        assert!(w.valid());
        let a = w.human_profile_v5(1).unwrap().romance.clone();
        let b = w.human_profile_v5(2).unwrap().romance.clone();
        let before = w.entities[&1].mind.emotions().stress;
        let count =
            w.family_event_counts_v5().unwrap()[FamilyEventKind::AbusiveDirectiveRefused as usize];
        w.refuse_coercion_v5(1, 2).unwrap();
        assert_eq!(w.human_profile_v5(1).unwrap().romance, a);
        assert_eq!(w.parenthood_gate_v5(1, 2), ParenthoodGateV5::RecentCoercion);
        assert_eq!(w.human_profile_v5(2).unwrap().romance, b);
        assert!(w.entities[&1].mind.emotions().stress > before);
        w.refuse_coercion_v5(1, 2).unwrap();
        assert_eq!(
            w.family_event_counts_v5().unwrap()[FamilyEventKind::AbusiveDirectiveRefused as usize],
            count + 2
        );
        assert_eq!(w.get_living_humans(), 5);
        let mut away = w.clone();
        let old = away.entities[&2].position;
        let remote = Position { x: 1, y: 0 };
        away.entities.get_mut(&2).unwrap().position = remote;
        away.spatial_index.relocate(2, old, remote);
        assert!(matches!(
            away.parenthood_gate_v5(1, 2),
            ParenthoodGateV5::NotCoLocated
                | ParenthoodGateV5::HealthOrNeeds
                | ParenthoodGateV5::RecentCoercion
        ));
    }
    #[test]
    fn one_sided_love_or_young_age_never_enables_parenthood() {
        let mut w = WorldV3::canonical_v5(7);
        for day in 1..=120 {
            set_fixture_day(&mut w, day);
            w.encounter_v5(1, 2, day);
        }
        assert!(w.human_profile_v5(2).unwrap().edge(1).is_none());
        assert!(!w.mutually_in_love_v5(1, 2));
        assert_eq!(w.parenthood_gate_v5(1, 2), ParenthoodGateV5::NotMutualLove);
        let mut synthetic = WorldV3::synthetic_region_v5(7, 1).unwrap();
        let child = synthetic
            .spawn_synthetic(SpeciesId::Human, 17, Position::ORIGIN)
            .unwrap();
        synthetic.encounter_v5(1, child, 0);
        synthetic.encounter_v5(child, 1, 0);
        assert!(synthetic
            .human_profile_v5(child)
            .unwrap()
            .romance
            .is_empty());
        assert_eq!(
            synthetic.parenthood_gate_v5(1, child),
            ParenthoodGateV5::NotAdult
        );
        assert_eq!(
            synthetic.refuse_coercion_v5(1, child),
            Err(V3Error::Invalid)
        );
        assert_eq!(
            synthetic.request_destination(child, Position { x: 1, y: 0 }),
            Err(V3Error::Invalid)
        );
        assert_eq!(
            synthetic.establish_settlement(child, "Invalid"),
            Err(V3Error::Invalid)
        );
    }
    #[test]
    fn voluntary_guardianship_and_owned_surplus_care_are_real() {
        let mut found = None;
        for seed in 1..30 {
            let mut w = WorldV3::synthetic_region_v5(seed, 1).unwrap();
            let child = w
                .spawn_synthetic(SpeciesId::Human, 1, Position::ORIGIN)
                .unwrap();
            if w.offer_guardianship_v5(1, child).unwrap() == GuardianReplyV5::Accepted {
                found = Some((w, child));
                break;
            }
        }
        let (mut w, child) = found.expect("consenting guardian");
        for r in [Resource::Food, Resource::Water] {
            w.gather(1, r, 3).unwrap();
        }
        let ledger = w.gathered;
        w.child_supply_v5(child, 0);
        assert_eq!(w.gathered, ledger);
        for r in [Resource::Food, Resource::Water] {
            assert_eq!(w.entities[&child].inventory(r), 1);
            assert_eq!(w.entities[&1].inventory(r), 2);
        }
        assert_eq!(w.human_profile_v5(child).unwrap().guardians, vec![1]);
        assert_eq!(
            w.family_event_counts_v5().unwrap()[FamilyEventKind::CareProvided as usize],
            1
        );
        assert_eq!(w.gather(child, Resource::Food, 1), Err(V3Error::Invalid));
        assert_eq!(w.life_stage_for_v5(child), Some(LifeStageV5::YoungChild));
        w.advance(1, u32::MAX).unwrap();
        assert_eq!(w.entities[&child].last_update, 1);
        assert_eq!(w.entities[&child].inventory(Resource::Food), 0);
        assert!(w.entities[&child].health > 0);
        assert!(w.human_profile_v5(child).unwrap().romance.is_empty());
        assert!(w.valid());
    }
    #[test]
    fn parentage_kinship_guard_rejects_siblings_before_any_romance() {
        let mut w = WorldV3::synthetic_region_v5(7, 1).unwrap();
        let p = w
            .spawn_synthetic(SpeciesId::Human, 40, Position::ORIGIN)
            .unwrap();
        let q = w
            .spawn_synthetic(SpeciesId::Human, 42, Position::ORIGIN)
            .unwrap();
        let a = w
            .spawn_synthetic(SpeciesId::Human, 18, Position::ORIGIN)
            .unwrap();
        let b = w
            .spawn_synthetic(SpeciesId::Human, 19, Position::ORIGIN)
            .unwrap();
        // Deliberate private genealogy fixture; no player setter exists.
        let f = w.humans_v5.as_mut().unwrap();
        f.profiles.get_mut(&a).unwrap().parents = Some([p, q]);
        f.profiles.get_mut(&b).unwrap().parents = Some([p, q]);
        assert_eq!(w.parenthood_gate_v5(a, b), ParenthoodGateV5::CloseKin);
        w.encounter_v5(a, b, 0);
        assert!(w.human_profile_v5(a).unwrap().romance.is_empty());
        assert!(!w.valid());
    }
    #[test]
    fn actual_daily_family_updates_replay_across_work_splits() {
        let mut one = WorldV3::synthetic_region_v5(11, 20).unwrap();
        let mut split = one.clone();
        one.advance(20, u32::MAX).unwrap();
        let mut p = split.advance(20, 7).unwrap();
        while p.pending_days > 0 {
            split = WorldV3::from_json(&split.to_json().unwrap()).unwrap();
            p = split.advance(0, 53).unwrap();
        }
        assert_eq!(one.hash().unwrap(), split.hash().unwrap());
        assert!(one
            .humans_v5
            .as_ref()
            .unwrap()
            .profiles
            .values()
            .any(|p| !p.romance.is_empty()));
        assert!(one.valid());
        let mut forged = one.clone();
        forged.humans_v5.as_mut().unwrap().event_counts[0] += 1;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
    }
}
#[cfg(test)]
mod robustness_tests {
    use super::*;
    #[test]
    fn independent_parenthood_does_not_require_commitment() {
        for seed in 1..60 {
            let mut w = WorldV3::canonical_v5(seed);
            for day in 1..=240 {
                w.day = day;
                for e in w.entities.values_mut() {
                    e.last_update = day;
                    e.medical = HealthState::new(day);
                }
                w.encounter_v5(1, 2, day);
                w.encounter_v5(2, 1, day);
                if w.parenthood_gate_v5(1, 2) == ParenthoodGateV5::Eligible
                    && !w.mutually_committed_v5(1, 2)
                {
                    assert!(w.mutually_in_love_v5(1, 2));
                    let a = w.human_profile_v5(1).unwrap().edge(2).unwrap();
                    let b = w.human_profile_v5(2).unwrap().edge(1).unwrap();
                    assert_eq!(a.parenthood, ParenthoodChoice::Willing);
                    assert_eq!(b.parenthood, ParenthoodChoice::Willing);
                    assert!(
                        !(a.commitment == CommitmentChoice::Willing
                            && b.commitment == CommitmentChoice::Willing)
                    );
                    assert!(w.valid());
                    return;
                }
            }
        }
        panic!("no deterministic optional-commitment fixture");
    }
    #[test]
    fn replacement_guardian_preserves_former_guardian_and_kinship() {
        for seed in 1..80 {
            let mut w = WorldV3::synthetic_region_v5(seed, 3).unwrap();
            let child = w
                .spawn_synthetic(SpeciesId::Human, 1, Position::ORIGIN)
                .unwrap();
            if w.offer_guardianship_v5(1, child).unwrap() != GuardianReplyV5::Accepted
                || w.offer_guardianship_v5(2, child).unwrap() != GuardianReplyV5::Accepted
            {
                continue;
            }
            w.retire_synthetic(1).unwrap();
            if w.offer_guardianship_v5(3, child).unwrap() != GuardianReplyV5::Accepted {
                continue;
            }
            let profile = w.human_profile_v5(child).unwrap();
            assert_eq!(profile.guardians, vec![2, 3]);
            assert_eq!(profile.former_guardians, vec![1]);
            assert!(w.humans_v5.as_ref().unwrap().close_kin(child, 1));
            assert!(w.valid());
            assert_eq!(
                WorldV3::from_json(&w.to_json().unwrap())
                    .unwrap()
                    .hash()
                    .unwrap(),
                w.hash().unwrap()
            );
            return;
        }
        panic!("no independent replacement-guardian fixture");
    }
}
