//! Version 7 bounded community institutions. Voluntary local membership,
//! candidacy and ballots; elected leadership is authority to coordinate
//! proposals, never authority to override individual behavior or ownership.
use super::*;
mod culture_v7;
mod diplomacy_v7;
pub use culture_v7::{
    CommunityCultureV7, CultureBookV7, PersonCultureV7, PracticeRecordV7, PracticeV7,
};
pub use diplomacy_v7::{DiplomacyV7, TreatyStatusV7, TreatyV7};
const COUNCIL_LIMIT: usize = 32;
const CANDIDATE_LIMIT: usize = 8;
const EVENT_HISTORY: usize = 256;
const TERM_DAYS: u32 = 90;
const ELECTION_DAYS: u32 = 5;
const NOMINATION_DAYS: u32 = 2;
const POLICY_DAYS: u32 = 5;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum CouncilPolicyV7 {
    #[default]
    Balanced,
    FoodReserve,
    WaterReserve,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ElectionV7 {
    pub opened: u32,
    pub closes: u32,
    pub candidates: BTreeSet<u64>,
    pub votes: BTreeMap<u64, u64>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ElectionResultV7 {
    pub day: u32,
    pub electorate: u32,
    pub candidates: BTreeSet<u64>,
    pub votes: BTreeMap<u64, u64>,
    pub winner: Option<u64>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PolicyBallotV7 {
    pub proposer: u64,
    pub opened: u32,
    pub closes: u32,
    pub policy: CouncilPolicyV7,
    pub votes: BTreeMap<u64, bool>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PolicyResultV7 {
    pub day: u32,
    pub proposer: u64,
    pub electorate: u32,
    pub policy: CouncilPolicyV7,
    pub votes: BTreeMap<u64, bool>,
    pub adopted: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CouncilV7 {
    pub settlement: u64,
    pub organizer: u64,
    pub formed_day: u32,
    pub members: BTreeSet<u64>,
    pub opted_out: BTreeSet<u64>,
    pub leader: Option<u64>,
    pub term_ends: u32,
    pub next_election: u32,
    pub election: Option<ElectionV7>,
    pub last_election: Option<ElectionResultV7>,
    pub policy: CouncilPolicyV7,
    pub policy_ballot: Option<PolicyBallotV7>,
    pub last_policy: Option<PolicyResultV7>,
    pub enacted: Option<PolicyResultV7>,
    pub adopted_policies: u64,
    pub rejected_policies: u64,
}
impl CouncilV7 {
    pub fn confidence_percent(&self) -> u32 {
        let Some(leader) = self.leader else {
            return 0;
        };
        self.last_election.as_ref().map_or(0, |r| {
            let count = r.votes.values().filter(|&&v| v == leader).count() as u32;
            count * 100 / r.electorate.max(1)
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CouncilEventKindV7 {
    Formed,
    Joined,
    Departed,
    ElectionOpened,
    Elected,
    ElectionFailed,
    LeaderEnded,
    PolicyProposed,
    PolicyAdopted,
    PolicyRejected,
}
impl CouncilEventKindV7 {
    const COUNT: usize = 10;
    fn index(self) -> usize {
        self as usize
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CouncilEventV7 {
    pub id: u64,
    pub day: u32,
    pub settlement: u64,
    pub actor: u64,
    pub kind: CouncilEventKindV7,
    pub amount: u32,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GovernanceV7 {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    diplomacy: Option<DiplomacyV7>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    culture: Option<CultureBookV7>,
    councils: BTreeMap<u64, CouncilV7>,
    next_event: u64,
    events: VecDeque<CouncilEventV7>,
    counts: [u64; CouncilEventKindV7::COUNT],
}
impl Default for GovernanceV7 {
    fn default() -> Self {
        Self {
            councils: BTreeMap::new(),
            diplomacy: None,
            culture: None,
            next_event: 1,
            events: VecDeque::new(),
            counts: [0; CouncilEventKindV7::COUNT],
        }
    }
}
impl GovernanceV7 {
    fn event(
        &mut self,
        settlement: u64,
        actor: u64,
        day: u32,
        kind: CouncilEventKindV7,
        amount: u32,
    ) {
        let id = self.next_event;
        self.next_event += 1;
        self.counts[kind.index()] += 1;
        if self.events.len() == EVENT_HISTORY {
            self.events.pop_front();
        }
        self.events.push_back(CouncilEventV7 {
            id,
            day,
            settlement,
            actor,
            kind,
            amount,
        });
    }
}
fn winner(votes: &BTreeMap<u64, u64>, electorate: u32) -> Option<u64> {
    if electorate < 2 || votes.len() as u32 <= electorate / 2 {
        return None;
    }
    let mut totals = BTreeMap::<u64, u32>::new();
    for &candidate in votes.values() {
        *totals.entry(candidate).or_default() += 1;
    }
    // Plurality only after affirmative quorum; ties use stable ID.
    totals
        .into_iter()
        .max_by_key(|&(id, v)| (v, std::cmp::Reverse(id)))
        .map(|(id, _)| id)
}
impl WorldV3 {
    pub fn enable_v7(&mut self) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.governance_v7.is_some() {
            return Ok(());
        }
        if self.spatial_version() != 6 {
            return Err(V3Error::Invalid);
        }
        self.governance_v7 = Some(GovernanceV7::default());
        Ok(())
    }
    pub fn canonical_v7(seed: u64) -> Self {
        let mut w = Self::canonical_v6(seed);
        w.enable_v7().expect("arrival");
        w
    }
    pub fn synthetic_region_v7(seed: u64, count: usize) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_v6(seed, count)?;
        w.enable_v7()?;
        Ok(w)
    }
    pub fn council_v7(&self, id: u64) -> Option<&CouncilV7> {
        self.governance_v7.as_ref()?.councils.get(&id)
    }
    pub fn council_events_v7(&self) -> impl Iterator<Item = &CouncilEventV7> {
        self.governance_v7.iter().flat_map(|g| g.events.iter())
    }
    pub fn council_event_counts_v7(&self) -> Option<[u64; 10]> {
        self.governance_v7.as_ref().map(|g| g.counts)
    }
    fn council_eligible(&self, actor: u64, id: u64) -> bool {
        self.memberships.get(&actor) == Some(&id)
            && self.entities.get(&actor).is_some_and(|e| {
                e.life == Life::Alive
                    && e.species == SpeciesId::Human
                    && e.health >= 40
                    && e.fatigue <= 75
                    && self
                        .settlements
                        .get(&id)
                        .is_some_and(|s| e.position == s.position())
            })
            && !self.minor_v5(actor)
    }
    fn join_choice_v7(&self, actor: u64, id: u64) -> bool {
        let p = self.entities[&actor].mind.personality();
        let willingness =
            (u32::from(p.cooperation) + u32::from(p.sociability) + u32::from(p.trust_disposition))
                / 3;
        let threshold = (willingness + 15).min(90);
        u64::from(threshold)
            > mix(self.seed ^ id.rotate_left(11) ^ actor.rotate_left(37) ^ 0x8763_40bd_9d2c_c117)
                % 100
    }
    pub fn form_council_v7(&mut self, actor: u64, id: u64) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        self.form_council_at_v7(actor, id, self.day)
    }
    fn consider_council_v7(&mut self, actor: u64, id: u64, day: u32) {
        if self.governance_v7.is_none()
            || self.council_v7(id).is_some()
            || !self.council_eligible(actor, id)
        {
            return;
        }
        let p = self.entities[&actor].mind.personality();
        let s = &self.settlements[&id];
        if p.cooperation < 55
            || p.ambition < 45
            || !self.join_choice_v7(actor, id)
            || s.members().take(3).count() < 3
            || s.stock(Resource::Food) >= 3 && s.stock(Resource::Water) >= 3
            || s.members()
                .take(8)
                .filter(|a| self.council_eligible(*a, id))
                .take(2)
                .count()
                < 2
            || !mix(self.seed
                ^ actor.rotate_left(17)
                ^ id.rotate_left(29)
                ^ u64::from(day)
                ^ 0xa71d_1278_4f62_537c)
            .is_multiple_of(16)
        {
            return;
        }
        let _ = self.form_council_at_v7(actor, id, day);
    }
    fn form_council_at_v7(&mut self, actor: u64, id: u64, day: u32) -> Result<(), V3Error> {
        if !self.council_eligible(actor, id) || !self.join_choice_v7(actor, id) {
            return Err(V3Error::Invalid);
        }
        let g = self.governance_v7.as_mut().ok_or(V3Error::Invalid)?;
        if g.councils.contains_key(&id) {
            return Err(V3Error::Invalid);
        }
        g.councils.insert(
            id,
            CouncilV7 {
                settlement: id,
                organizer: actor,
                formed_day: day,
                members: BTreeSet::from([actor]),
                opted_out: BTreeSet::new(),
                leader: None,
                term_ends: 0,
                next_election: day,
                election: Some(ElectionV7 {
                    opened: day,
                    closes: day + ELECTION_DAYS,
                    candidates: BTreeSet::new(),
                    votes: BTreeMap::new(),
                }),
                last_election: None,
                policy: CouncilPolicyV7::Balanced,
                policy_ballot: None,
                last_policy: None,
                enacted: None,
                adopted_policies: 0,
                rejected_policies: 0,
            },
        );
        g.event(id, actor, day, CouncilEventKindV7::Formed, 1);
        g.event(id, actor, day, CouncilEventKindV7::Joined, 1);
        g.event(id, 0, day, CouncilEventKindV7::ElectionOpened, 0);
        Ok(())
    }
    pub fn propose_policy_v7(
        &mut self,
        actor: u64,
        id: u64,
        policy: CouncilPolicyV7,
    ) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if !self.council_eligible(actor, id) {
            return Err(V3Error::Invalid);
        }
        let g = self.governance_v7.as_mut().ok_or(V3Error::Invalid)?;
        let c = g.councils.get_mut(&id).ok_or(V3Error::Invalid)?;
        if !c.members.contains(&actor)
            || c.leader.is_none()
            || c.members.len() < 2
            || c.policy == policy
            || c.policy_ballot.is_some()
            || c.election.is_some()
        {
            return Err(V3Error::Invalid);
        }
        c.policy_ballot = Some(PolicyBallotV7 {
            proposer: actor,
            opened: self.day,
            closes: self.day + POLICY_DAYS,
            policy,
            votes: BTreeMap::new(),
        });
        g.event(
            id,
            actor,
            self.day,
            CouncilEventKindV7::PolicyProposed,
            policy as u32,
        );
        Ok(())
    }
    fn candidate_score_v7(&self, voter: u64, candidate: u64) -> u32 {
        let e = &self.entities[&candidate];
        let trust = self.entities[&voter]
            .cognition_v4()
            .and_then(|c| c.relationships.iter().find(|x| x.peer == candidate))
            .map_or(0, |x| x.trust);
        u32::from(e.mind.skill())
            + u32::from(e.mind.personality().cooperation)
            + u32::from(trust) * 2
    }
    pub(super) fn council_actor_tick_v7(&mut self, actor: u64, day: u32) {
        let Some(&id) = self.memberships.get(&actor) else {
            return;
        };
        if self.governance_v7.is_none() || !self.council_eligible(actor, id) {
            return;
        }
        self.consider_council_v7(actor, id, day);
        if self.council_v7(id).is_none() {
            return;
        }
        let c = self.council_v7(id).unwrap();
        let joining = !c.members.contains(&actor)
            && !c.opted_out.contains(&actor)
            && c.members.len() < COUNCIL_LIMIT
            && self.join_choice_v7(actor, id);
        if !joining && !c.members.contains(&actor) {
            return;
        }
        let p = self.entities[&actor].mind.personality();
        let nominate = c.election.as_ref().is_some_and(|e| {
            day <= e.opened + NOMINATION_DAYS
                && !e.candidates.contains(&actor)
                && e.candidates.len() < CANDIDATE_LIMIT
                && (p.ambition >= 45 || p.cooperation >= 70)
        });
        let vote = c
            .election
            .as_ref()
            .filter(|e| {
                day > e.opened + NOMINATION_DAYS && day <= e.closes && !e.votes.contains_key(&actor)
            })
            .and_then(|e| {
                if p.cooperation < 25 && p.trust_disposition < 25 {
                    return None;
                }
                e.candidates
                    .iter()
                    .copied()
                    .filter(|candidate| self.council_eligible(*candidate, id))
                    .max_by_key(|&candidate| {
                        (
                            self.candidate_score_v7(actor, candidate),
                            std::cmp::Reverse(candidate),
                        )
                    })
            });
        let policy_vote = c
            .policy_ballot
            .as_ref()
            .filter(|b| day > b.opened && day <= b.closes && !b.votes.contains_key(&actor))
            .map(|b| {
                let s = &self.settlements[&id];
                let n = c.members.len() as u32;
                match b.policy {
                    CouncilPolicyV7::FoodReserve => {
                        s.stock(Resource::Food) < (n * 3).min(24)
                            || self.entities[&actor].inventory(Resource::Food) < 2
                    }
                    CouncilPolicyV7::WaterReserve => {
                        s.stock(Resource::Water) < (n * 3).min(24)
                            || self.entities[&actor].inventory(Resource::Water) < 2
                    }
                    CouncilPolicyV7::Balanced => match c.policy {
                        CouncilPolicyV7::FoodReserve => s.stock(Resource::Food) >= (n * 3).min(24),
                        CouncilPolicyV7::WaterReserve => {
                            s.stock(Resource::Water) >= (n * 3).min(24)
                        }
                        _ => false,
                    },
                }
            });
        let g = self.governance_v7.as_mut().unwrap();
        let c = g.councils.get_mut(&id).unwrap();
        if joining {
            c.members.insert(actor);
        }
        if nominate {
            c.election.as_mut().unwrap().candidates.insert(actor);
        }
        if let Some(candidate) = vote {
            c.election.as_mut().unwrap().votes.insert(actor, candidate);
        }
        if let Some(yes) = policy_vote {
            c.policy_ballot.as_mut().unwrap().votes.insert(actor, yes);
        }
        if joining {
            g.event(id, actor, day, CouncilEventKindV7::Joined, 1);
        }
        self.diplomacy_actor_tick_v7(actor, id, day);
    }
    pub(super) fn council_settlement_tick_v7(&mut self, id: u64, day: u32) {
        let Some(g) = &mut self.governance_v7 else {
            return;
        };
        let Some(c) = g.councils.get_mut(&id) else {
            return;
        };
        let mut events = Vec::new();
        if c.leader.is_some() && day >= c.term_ends {
            let previous = c.leader.take().unwrap();
            c.term_ends = 0;
            c.next_election = day;
            events.push((previous, CouncilEventKindV7::LeaderEnded, 0));
        }
        if c.election.as_ref().is_some_and(|e| day >= e.closes) {
            let e = c.election.take().unwrap();
            let electorate = c.members.len() as u32;
            let choice = winner(&e.votes, electorate);
            c.last_election = Some(ElectionResultV7 {
                day,
                electorate,
                candidates: e.candidates,
                votes: e.votes,
                winner: choice,
            });
            c.leader = choice;
            c.term_ends = choice.map_or(0, |_| day + TERM_DAYS);
            c.next_election = choice.map_or(day + 7, |_| day + TERM_DAYS);
            events.push((
                choice.unwrap_or(0),
                if choice.is_some() {
                    CouncilEventKindV7::Elected
                } else {
                    CouncilEventKindV7::ElectionFailed
                },
                electorate,
            ));
        }
        if c.policy_ballot.as_ref().is_some_and(|b| day >= b.closes) {
            let b = c.policy_ballot.take().unwrap();
            let electorate = c.members.len() as u32;
            let yes = b.votes.values().filter(|&&v| v).count() as u32;
            let adopted = electorate >= 2 && yes > electorate / 2;
            if adopted {
                c.policy = b.policy;
                c.adopted_policies += 1;
            } else {
                c.rejected_policies += 1;
            }
            let receipt = PolicyResultV7 {
                day,
                proposer: b.proposer,
                electorate,
                policy: b.policy,
                votes: b.votes,
                adopted,
            };
            if adopted {
                c.enacted = Some(receipt.clone());
            }
            c.last_policy = Some(receipt);
            events.push((
                b.proposer,
                if adopted {
                    CouncilEventKindV7::PolicyAdopted
                } else {
                    CouncilEventKindV7::PolicyRejected
                },
                yes,
            ));
        }
        if c.leader.is_none()
            && c.election.is_none()
            && c.policy_ballot.is_none()
            && c.members.len() >= 2
            && day >= c.next_election
        {
            c.election = Some(ElectionV7 {
                opened: day,
                closes: day + ELECTION_DAYS,
                candidates: BTreeSet::new(),
                votes: BTreeMap::new(),
            });
            events.push((0, CouncilEventKindV7::ElectionOpened, 0));
        }
        for (actor, kind, amount) in events {
            g.event(id, actor, day, kind, amount);
        }
    }
    pub(in crate::world_v3) fn council_departure_v7(&mut self, actor: u64, id: u64, day: u32) {
        let Some(g) = &mut self.governance_v7 else {
            return;
        };
        let Some(c) = g.councils.get_mut(&id) else {
            return;
        };
        c.opted_out.remove(&actor);
        if !c.members.remove(&actor) {
            return;
        }
        if let Some(e) = &mut c.election {
            e.candidates.remove(&actor);
            e.votes.retain(|v, choice| *v != actor && *choice != actor);
        }
        if let Some(b) = &mut c.policy_ballot {
            b.votes.remove(&actor);
        }
        let ended = c.leader == Some(actor) || c.members.len() < 2 && c.leader.is_some();
        let former = if ended {
            let old = c.leader.take();
            c.term_ends = 0;
            c.next_election = day;
            old
        } else {
            None
        };
        if c.members.len() < 2 {
            c.policy = CouncilPolicyV7::Balanced;
            c.enacted = None;
        }
        g.event(id, actor, day, CouncilEventKindV7::Departed, 1);
        if let Some(old) = former {
            g.event(id, old, day, CouncilEventKindV7::LeaderEnded, 0);
        }
        self.diplomacy_departure_v7(actor, id);
    }
    /// An exit request is not an override: the resident independently decides.
    pub fn request_council_exit_v7(&mut self, actor: u64, id: u64) -> Result<bool, V3Error> {
        self.ensure_boundary()?;
        if !self.council_eligible(actor, id)
            || self
                .council_v7(id)
                .is_none_or(|c| !c.members.contains(&actor))
        {
            return Err(V3Error::Invalid);
        }
        let p = self.entities[&actor].mind.personality();
        if p.independence <= p.cooperation {
            return Ok(false);
        }
        self.council_departure_v7(actor, id, self.day);
        self.governance_v7
            .as_mut()
            .unwrap()
            .councils
            .get_mut(&id)
            .unwrap()
            .opted_out
            .insert(actor);
        Ok(true)
    }
    pub(super) fn council_supply_target_v7(
        &self,
        id: u64,
        r: Resource,
        population: u32,
    ) -> Option<u32> {
        let c = self.council_v7(id)?;
        if c.members.len() < 2 {
            return None;
        }
        match (c.policy, r) {
            (CouncilPolicyV7::FoodReserve, Resource::Food)
            | (CouncilPolicyV7::WaterReserve, Resource::Water) => Some((population * 3).min(24)),
            _ => None,
        }
    }
    pub(super) fn validate_governance_v7(&self, latest: u32) -> bool {
        self.governance_v7
            .as_ref()
            .is_none_or(|g| self.economy_v6.is_some() && g.valid(self, latest))
    }
}
impl GovernanceV7 {
    fn valid(&self, w: &WorldV3, latest: u32) -> bool {
        if self
            .diplomacy
            .as_ref()
            .is_some_and(|d| !d.valid(self, w, latest))
        {
            return false;
        }
        if self.culture.as_ref().is_some_and(|c| !c.valid(w, latest)) {
            return false;
        }
        if self.councils.len() > w.settlements.len()
            || self.events.len() > EVENT_HISTORY
            || self.counts.iter().try_fold(1u64, |a, v| a.checked_add(*v)) != Some(self.next_event)
            || self.events.len() as u64 != (self.next_event - 1).min(EVENT_HISTORY as u64)
        {
            return false;
        }
        let start = self.next_event - self.events.len() as u64;
        let mut recent = [0u64; 10];
        let mut last = 0;
        for (i, e) in self.events.iter().enumerate() {
            if e.id != start + i as u64
                || e.day < last
                || e.day > latest
                || !self.councils.contains_key(&e.settlement)
                || (e.actor != 0 && !w.entities.contains_key(&e.actor))
            {
                return false;
            }
            recent[e.kind.index()] += 1;
            last = e.day;
        }
        if recent.iter().enumerate().any(|(i, v)| *v > self.counts[i]) {
            return false;
        }
        for (&id, c) in &self.councils {
            let known = |a: &u64| {
                w.entities
                    .get(a)
                    .is_some_and(|e| e.species == SpeciesId::Human)
            };
            if id != c.settlement
                || !w.settlements.contains_key(&id)
                || !known(&c.organizer)
                || c.formed_day > latest
                || c.members.len() > COUNCIL_LIMIT
                || c.members.iter().any(|a| {
                    !known(a)
                        || w.entities[a].life != Life::Alive
                        || w.minor_v5(*a)
                        || w.memberships.get(a) != Some(&id)
                })
                || c.opted_out.iter().any(|a| {
                    !known(a)
                        || c.members.contains(a)
                        || w.entities[a].life != Life::Alive
                        || w.minor_v5(*a)
                        || w.memberships.get(a) != Some(&id)
                })
                || c.next_election > latest.saturating_add(TERM_DAYS)
                || c.members.len() < 2 && c.policy != CouncilPolicyV7::Balanced
            {
                return false;
            }
            if let Some(leader) = c.leader {
                if c.members.len() < 2
                    || !c.members.contains(&leader)
                    || c.last_election.as_ref().is_none_or(|r| {
                        r.winner != Some(leader)
                            || r.day.checked_add(TERM_DAYS) != Some(c.term_ends)
                    })
                    || c.term_ends < latest
                {
                    return false;
                }
            } else if c.term_ends != 0 {
                return false;
            }
            if let Some(e) = &c.election {
                if c.leader.is_some()
                    || e.opened > latest
                    || e.closes < latest
                    || e.opened.checked_add(ELECTION_DAYS) != Some(e.closes)
                    || e.candidates.len() > CANDIDATE_LIMIT
                    || e.candidates.iter().any(|a| !c.members.contains(a))
                    || e.votes
                        .iter()
                        .any(|(a, v)| !c.members.contains(a) || !e.candidates.contains(v))
                {
                    return false;
                }
            }
            if let Some(r) = &c.last_election {
                if r.day > latest
                    || r.electorate > COUNCIL_LIMIT as u32
                    || r.votes.len() > r.electorate as usize
                    || r.candidates.len() > CANDIDATE_LIMIT
                    || r.candidates.iter().any(|a| !known(a))
                    || r.votes
                        .iter()
                        .any(|(a, v)| !known(a) || !r.candidates.contains(v))
                    || r.winner != winner(&r.votes, r.electorate)
                {
                    return false;
                }
            }
            if let Some(b) = &c.policy_ballot {
                if !known(&b.proposer)
                    || b.opened > latest
                    || b.closes < latest
                    || b.opened.checked_add(POLICY_DAYS) != Some(b.closes)
                    || b.votes.keys().any(|a| !c.members.contains(a))
                {
                    return false;
                }
            }
            if let Some(r) = &c.last_policy {
                let yes = r.votes.values().filter(|&&v| v).count() as u32;
                if r.day > latest
                    || r.electorate > COUNCIL_LIMIT as u32
                    || r.votes.len() > r.electorate as usize
                    || !known(&r.proposer)
                    || r.votes.keys().any(|a| !known(a))
                    || r.adopted != (r.electorate >= 2 && yes > r.electorate / 2)
                {
                    return false;
                }
            }
            if let Some(r) = &c.enacted {
                let yes = r.votes.values().filter(|&&v| v).count() as u32;
                if c.adopted_policies == 0
                    || r.policy != c.policy
                    || !r.adopted
                    || r.day > latest
                    || r.electorate < 2
                    || r.electorate > COUNCIL_LIMIT as u32
                    || r.votes.len() > r.electorate as usize
                    || yes <= r.electorate / 2
                    || !known(&r.proposer)
                    || r.votes.keys().any(|a| !known(a))
                {
                    return false;
                }
            } else if c.policy != CouncilPolicyV7::Balanced {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn start(seed: u64) -> Option<(WorldV3, u64)> {
        let mut w = WorldV3::synthetic_region_v7(seed, 1).unwrap();
        let c = w.establish_settlement(1, "Camp").unwrap();
        for n in 0..7 {
            let actor = w
                .spawn_synthetic(SpeciesId::Human, 22 + n, Position::ORIGIN)
                .unwrap();
            let _ = w.invite_member(c, actor).unwrap();
        }
        let founder = w
            .settlement(c)
            .unwrap()
            .members()
            .find(|a| w.join_choice_v7(*a, c))?;
        w.form_council_v7(founder, c).unwrap();
        Some((w, c))
    }
    fn elected_fixture() -> (WorldV3, u64) {
        for seed in 1..=50 {
            let Some((mut w, c)) = start(seed) else {
                continue;
            };
            for _ in 0..18 {
                w.advance(1, u32::MAX).unwrap();
                if w.council_v7(c).is_some_and(|v| {
                    v.leader.is_some()
                        && v.members.len() >= 3
                        && v.members.iter().any(|a| w.council_eligible(*a, c))
                }) {
                    return (w, c);
                }
            }
        }
        panic!("no actual consenting election fixture");
    }
    #[test]
    fn actual_voluntary_membership_election_and_partial_budget_replay() {
        let (w, c) = elected_fixture();
        let council = w.council_v7(c).unwrap();
        let leader = council.leader.unwrap();
        let receipt = council.last_election.as_ref().unwrap();
        assert_eq!(receipt.winner, Some(leader));
        assert!(receipt.votes.len() as u32 > receipt.electorate / 2);
        assert!(council.confidence_percent() > 0);
        assert_eq!(council.term_ends, receipt.day + TERM_DAYS);
        assert!(w.valid());
        let (mut a, id) = start(w.seed).unwrap();
        assert!(a.council_v7(id).unwrap().leader.is_none());
        assert_eq!(a.council_v7(id).unwrap().members.len(), 1);
        let mut b = a.clone();
        let days = w.day;
        a.advance(days, u32::MAX).unwrap();
        let mut p = b.advance(days, 1).unwrap();
        while p.pending_days > 0 {
            b = WorldV3::from_json(&b.to_json().unwrap()).unwrap();
            p = b.advance(0, 11).unwrap();
        }
        assert_eq!(a.hash().unwrap(), b.hash().unwrap());
        assert_eq!(a.hash().unwrap(), w.hash().unwrap());
        let mut forged = w.clone();
        forged
            .governance_v7
            .as_mut()
            .unwrap()
            .councils
            .get_mut(&c)
            .unwrap()
            .leader = Some(u64::MAX);
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
    }
    #[test]
    fn approved_reserve_policy_changes_real_voluntary_supply_tasks() {
        let mut selected = None;
        for seed in 1..=50 {
            let Some((mut w, c)) = start(seed) else {
                continue;
            };
            for _ in 0..18 {
                w.advance(1, u32::MAX).unwrap();
                if let Some(council) = w.council_v7(c) {
                    if council.leader.is_some() && council.members.len() >= 3 {
                        let actor = council
                            .members
                            .iter()
                            .copied()
                            .find(|a| w.council_eligible(*a, c));
                        if let Some(actor) = actor {
                            if w.propose_policy_v7(actor, c, CouncilPolicyV7::FoodReserve)
                                .is_ok()
                            {
                                assert_eq!(
                                    w.council_v7(c).unwrap().policy,
                                    CouncilPolicyV7::Balanced
                                );
                                w.advance(POLICY_DAYS, u32::MAX).unwrap();
                                let council = w.council_v7(c).unwrap();
                                if council.policy == CouncilPolicyV7::FoodReserve
                                    && w.tasks_v4().any(|t| {
                                        t.settlement == c
                                            && t.kind == TaskKindV4::Supply(Resource::Food)
                                    })
                                {
                                    selected = Some((w, c));
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            if selected.is_some() {
                break;
            }
        }
        let (w, c) = selected.expect("actual ballot adopted and actual food task posted");
        let council = w.council_v7(c).unwrap();
        let enacted = council.enacted.as_ref().unwrap();
        assert!(enacted.adopted);
        assert!(enacted.votes.values().filter(|&&v| v).count() as u32 > enacted.electorate / 2);
        let daily = w.settlement_daily_v4(c).unwrap();
        let target = w
            .council_supply_target_v7(c, Resource::Food, daily.people.living)
            .unwrap();
        assert_eq!(target, (daily.people.living * 3).min(24));
        assert!(w.tasks_v4().any(|t| t.settlement == c
            && t.kind == TaskKindV4::Supply(Resource::Food)
            && t.posted_day >= enacted.day
            && t.required <= 24));
        assert!(w.valid());
        let mut forged = w.clone();
        forged
            .governance_v7
            .as_mut()
            .unwrap()
            .councils
            .get_mut(&c)
            .unwrap()
            .enacted = None;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
    }
    #[test]
    fn leadership_ends_with_actual_departure_and_never_assigns_replacement() {
        let (mut w, c) = elected_fixture();
        let leader = w.council_v7(c).unwrap().leader.unwrap();
        w.retire_synthetic(leader).unwrap();
        let council = w.council_v7(c).unwrap();
        assert!(council.leader.is_none());
        assert!(!council.members.contains(&leader));
        assert_eq!(council.term_ends, 0);
        assert!(w
            .council_events_v7()
            .any(|e| e.actor == leader && e.kind == CouncilEventKindV7::LeaderEnded));
        assert!(w.valid());
        w.advance(1, u32::MAX).unwrap();
        assert!(w.council_v7(c).unwrap().election.is_some());
        assert!(w.council_v7(c).unwrap().leader.is_none());
        assert!(w.valid());
    }
    #[test]
    fn child_or_nonmember_cannot_form_or_vote_and_old_snapshot_unchanged() {
        let old = WorldV3::canonical_v6(7);
        let bytes = old.to_json().unwrap();
        let mut upgraded = WorldV3::from_json(&bytes).unwrap();
        upgraded.enable_v7().unwrap();
        assert_eq!(upgraded.spatial_version(), 7);
        assert_eq!(old.to_json().unwrap(), bytes);
        assert_eq!(WorldV3::from_json(&bytes).unwrap().spatial_version(), 6);
        let (mut w, c) = elected_fixture();
        let child = w
            .spawn_synthetic(SpeciesId::Human, 10, Position::ORIGIN)
            .unwrap();
        assert_eq!(w.form_council_v7(child, c), Err(V3Error::Invalid));
        assert_eq!(
            w.propose_policy_v7(child, c, CouncilPolicyV7::WaterReserve),
            Err(V3Error::Invalid)
        );
        assert!(w.valid());
    }

    #[test]
    fn autonomous_local_organization_has_no_instant_leader() {
        for seed in 1..=60 {
            let mut w = WorldV3::synthetic_region_v7(seed, 1).unwrap();
            let c = w.establish_settlement(1, "Camp").unwrap();
            for n in 0..7 {
                let actor = w
                    .spawn_synthetic(SpeciesId::Human, 23 + n, Position::ORIGIN)
                    .unwrap();
                let _ = w.invite_member(c, actor).unwrap();
            }
            for _ in 0..20 {
                assert!(w.council_v7(c).is_none());
                w.advance(1, u32::MAX).unwrap();
                if let Some(council) = w.council_v7(c) {
                    assert_eq!(council.formed_day, w.day);
                    assert!(council.leader.is_none());
                    assert!(council.election.is_some());
                    assert!(w
                        .council_events_v7()
                        .any(|e| e.kind == CouncilEventKindV7::Formed
                            && e.actor == council.organizer));
                    assert!(w.valid());
                    return;
                }
            }
        }
        panic!("no actual autonomous consensual organization fixture");
    }
}
