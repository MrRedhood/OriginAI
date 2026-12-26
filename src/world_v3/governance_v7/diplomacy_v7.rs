//! Bounded bilateral community contact and independently ratified reciprocal
//! welcome agreements. Actual elected leaders must physically meet. An adopted
//! agreement only modestly influences voluntary migration utility, never moves
//! an actor, assigns citizenship or transfers resources by itself.
use super::*;
const DIPLOMACY_LIMIT: usize = 10_000;
const TREATY_LINK_LIMIT: usize = 8;
const RATIFY_DAYS: u32 = 5;
const AGREEMENT_DAYS: u32 = 180;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TreatyStatusV7 {
    Pending,
    LeaderRefused,
    Rejected,
    Ratified,
    Expired,
    Dissolved,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TreatyV7 {
    pub id: u64,
    pub settlements: [u64; 2],
    pub leaders: [u64; 2],
    pub contact: Position,
    pub posted_day: u32,
    pub closes_day: u32,
    pub status: TreatyStatusV7,
    pub resolved_day: Option<u32>,
    pub ratified_day: Option<u32>,
    pub ends_day: Option<u32>,
    pub electorate: [u32; 2],
    pub votes: [BTreeMap<u64, bool>; 2],
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiplomacyV7 {
    next: u64,
    treaties: BTreeMap<u64, TreatyV7>,
    pending: BTreeMap<u64, u64>,
    active: BTreeMap<u64, BTreeSet<u64>>,
}
impl Default for DiplomacyV7 {
    fn default() -> Self {
        Self {
            next: 1,
            treaties: BTreeMap::new(),
            pending: BTreeMap::new(),
            active: BTreeMap::new(),
        }
    }
}
impl TreatyV7 {
    fn side(&self, settlement: u64) -> Option<usize> {
        self.settlements.iter().position(|s| *s == settlement)
    }
    fn approved(&self) -> bool {
        (0..2).all(|i| {
            self.electorate[i] >= 2
                && self.votes[i].values().filter(|&&yes| yes).count() as u32
                    > self.electorate[i] / 2
        })
    }
}
impl DiplomacyV7 {
    fn active_pair(&self, a: u64, b: u64, day: u32) -> bool {
        self.active.get(&a).is_some_and(|set| {
            set.iter().any(|id| {
                let t = &self.treaties[id];
                t.settlements.contains(&b)
                    && t.status == TreatyStatusV7::Ratified
                    && t.ends_day.is_some_and(|d| day <= d)
            })
        })
    }
    fn remove_active(&mut self, id: u64) {
        for s in self.treaties[&id].settlements {
            if let Some(set) = self.active.get_mut(&s) {
                set.remove(&id);
                if set.is_empty() {
                    self.active.remove(&s);
                }
            }
        }
    }
}
impl WorldV3 {
    pub fn treaty_v7(&self, id: u64) -> Option<&TreatyV7> {
        self.governance_v7
            .as_ref()?
            .diplomacy
            .as_ref()?
            .treaties
            .get(&id)
    }
    pub fn treaties_v7(&self) -> impl Iterator<Item = &TreatyV7> {
        self.governance_v7
            .iter()
            .filter_map(|g| g.diplomacy.as_ref())
            .flat_map(|d| d.treaties.values())
    }
    pub fn active_treaty_v7(&self, a: u64, b: u64, day: u32) -> bool {
        a != b
            && [a, b]
                .iter()
                .all(|s| self.council_v7(*s).is_some_and(|c| c.members.len() >= 2))
            && self
                .governance_v7
                .as_ref()
                .and_then(|g| g.diplomacy.as_ref())
                .is_some_and(|d| d.active_pair(a, b, day))
    }
    pub(in crate::world_v3) fn treaty_migration_bonus_v7(
        &self,
        from: Option<u64>,
        to: u64,
        day: u32,
    ) -> u16 {
        if from.is_some_and(|a| self.active_treaty_v7(a, to, day)) {
            8
        } else {
            0
        }
    }
    fn leader_contact_v7(&self, actor: u64) -> Option<u64> {
        let id = *self.memberships.get(&actor)?;
        let c = self.council_v7(id)?;
        let e = self.entities.get(&actor)?;
        (c.leader == Some(actor)
            && c.members.len() >= 2
            && e.life == Life::Alive
            && e.species == SpeciesId::Human
            && e.health >= 40
            && !self.minor_v5(actor))
        .then_some(id)
    }
    pub fn propose_welcome_treaty_v7(&mut self, a: u64, b: u64) -> Result<u64, V3Error> {
        self.ensure_boundary()?;
        let mut settlements = [
            self.leader_contact_v7(a).ok_or(V3Error::Invalid)?,
            self.leader_contact_v7(b).ok_or(V3Error::Invalid)?,
        ];
        if settlements[0] == settlements[1]
            || self.entities[&a].position != self.entities[&b].position
        {
            return Err(V3Error::Invalid);
        }
        let mut leaders = [a, b];
        if settlements[0] > settlements[1] {
            settlements.swap(0, 1);
            leaders.swap(0, 1);
        }
        let g = self.governance_v7.as_ref().unwrap();
        if g.diplomacy.as_ref().is_some_and(|d| {
            d.treaties.len() >= DIPLOMACY_LIMIT
                || settlements.iter().any(|s| {
                    d.active
                        .get(s)
                        .is_some_and(|v| v.len() >= TREATY_LINK_LIMIT)
                })
        }) {
            return Err(V3Error::Capacity);
        }
        if g.diplomacy.as_ref().is_some_and(|d| {
            settlements.iter().any(|s| d.pending.contains_key(s))
                || d.active_pair(settlements[0], settlements[1], self.day)
        }) {
            return Err(V3Error::Busy);
        }
        let willing = leaders.iter().all(|actor| {
            let p = self.entities[actor].mind.personality();
            u16::from(p.cooperation) + u16::from(p.trust_disposition) >= 80
        });
        let contact = self.entities[&a].position;
        let g = self.governance_v7.as_mut().unwrap();
        let d = g.diplomacy.get_or_insert_with(Default::default);
        let id = d.next;
        d.next += 1;
        let status = if willing {
            TreatyStatusV7::Pending
        } else {
            TreatyStatusV7::LeaderRefused
        };
        d.treaties.insert(
            id,
            TreatyV7 {
                id,
                settlements,
                leaders,
                contact,
                posted_day: self.day,
                closes_day: self.day + RATIFY_DAYS,
                status,
                resolved_day: (!willing).then_some(self.day),
                ratified_day: None,
                ends_day: None,
                electorate: [0; 2],
                votes: [BTreeMap::new(), BTreeMap::new()],
            },
        );
        if willing {
            for s in settlements {
                d.pending.insert(s, id);
            }
        }
        Ok(id)
    }
    pub(super) fn diplomacy_actor_tick_v7(&mut self, actor: u64, settlement: u64, day: u32) {
        let Some(c) = self.council_v7(settlement) else {
            return;
        };
        if !c.members.contains(&actor) || !self.council_eligible(actor, settlement) {
            return;
        }
        let Some(d) = self.governance_v7.as_ref().unwrap().diplomacy.as_ref() else {
            return;
        };
        let Some(&id) = d.pending.get(&settlement) else {
            return;
        };
        let t = &d.treaties[&id];
        let side = t.side(settlement).unwrap();
        if day <= t.posted_day || day > t.closes_day || t.votes[side].contains_key(&actor) {
            return;
        }
        let e = &self.entities[&actor];
        let p = e.mind.personality();
        let trust = c
            .leader
            .and_then(|leader| {
                e.cognition_v4()
                    .and_then(|x| x.relationships.iter().find(|r| r.peer == leader))
            })
            .map_or(0, |r| r.trust);
        let pressure = if e.hunger > 1 || e.thirst > 1 { 20 } else { 0 };
        let yes = u16::from(p.cooperation)
            + u16::from(p.trust_disposition)
            + u16::from(trust) / 2
            + self.culture_bonus_v7(actor, PracticeV7::ReciprocalAid)
            >= 100 + pressure;
        self.governance_v7
            .as_mut()
            .unwrap()
            .diplomacy
            .as_mut()
            .unwrap()
            .treaties
            .get_mut(&id)
            .unwrap()
            .votes[side]
            .insert(actor, yes);
    }
    pub(super) fn diplomacy_departure_v7(&mut self, actor: u64, settlement: u64) {
        let Some(d) = self
            .governance_v7
            .as_mut()
            .and_then(|g| g.diplomacy.as_mut())
        else {
            return;
        };
        if let Some(&id) = d.pending.get(&settlement) {
            let t = d.treaties.get_mut(&id).unwrap();
            let side = t.side(settlement).unwrap();
            t.votes[side].remove(&actor);
        }
    }
    pub(in crate::world_v3) fn diplomacy_settlement_tick_v7(&mut self, settlement: u64, day: u32) {
        let Some(g) = &mut self.governance_v7 else {
            return;
        };
        let Some(d) = &mut g.diplomacy else {
            return;
        };
        if let Some(&id) = d.pending.get(&settlement) {
            let t = d.treaties.get_mut(&id).unwrap();
            if day >= t.closes_day {
                t.electorate = t
                    .settlements
                    .map(|s| g.councils.get(&s).map_or(0, |c| c.members.len() as u32));
                let approved = t.approved();
                t.resolved_day = Some(day);
                t.status = if approved {
                    TreatyStatusV7::Ratified
                } else {
                    TreatyStatusV7::Rejected
                };
                if approved {
                    t.ratified_day = Some(day);
                    t.ends_day = Some(day + AGREEMENT_DAYS);
                }
                for s in t.settlements {
                    d.pending.remove(&s);
                    if approved {
                        d.active.entry(s).or_default().insert(id);
                    }
                }
            }
        }
        let active: Vec<u64> = d
            .active
            .get(&settlement)
            .into_iter()
            .flatten()
            .copied()
            .collect();
        for id in active {
            let t = d.treaties.get_mut(&id).expect("indexed treaty");
            let ended = if t.ends_day.is_some_and(|end| day > end) {
                Some(TreatyStatusV7::Expired)
            } else if t
                .settlements
                .iter()
                .any(|s| g.councils.get(s).is_none_or(|c| c.members.len() < 2))
            {
                Some(TreatyStatusV7::Dissolved)
            } else {
                None
            };
            if let Some(s) = ended {
                t.status = s;
                t.resolved_day = Some(day);
                d.remove_active(id);
            }
        }
    }
}
impl DiplomacyV7 {
    pub(super) fn valid(&self, g: &GovernanceV7, w: &WorldV3, latest: u32) -> bool {
        if self.treaties.len() > DIPLOMACY_LIMIT || self.next != self.treaties.len() as u64 + 1 {
            return false;
        }
        let mut pending = BTreeMap::new();
        let mut active = BTreeMap::<u64, BTreeSet<u64>>::new();
        let mut pairs = BTreeSet::new();
        for (&id, t) in &self.treaties {
            let human = |a: &u64| {
                w.entities
                    .get(a)
                    .is_some_and(|e| e.species == SpeciesId::Human)
            };
            if id != t.id
                || id == 0
                || id >= self.next
                || t.settlements[0] >= t.settlements[1]
                || t.leaders[0] == t.leaders[1]
                || t.settlements.iter().any(|s| !g.councils.contains_key(s))
                || t.leaders.iter().any(|a| !human(a))
                || !t.contact.valid()
                || t.posted_day > latest
                || t.posted_day.checked_add(RATIFY_DAYS) != Some(t.closes_day)
                || t.votes
                    .iter()
                    .any(|v| v.len() > COUNCIL_LIMIT || v.keys().any(|a| !human(a)))
                || t.electorate.iter().any(|v| *v > COUNCIL_LIMIT as u32)
            {
                return false;
            }
            if t.status == TreatyStatusV7::Pending {
                if t.resolved_day.is_some()
                    || t.ratified_day.is_some()
                    || t.ends_day.is_some()
                    || t.electorate != [0; 2]
                    || t.closes_day < latest
                    || (0..2).any(|i| {
                        pending.insert(t.settlements[i], id).is_some()
                            || t.votes[i]
                                .keys()
                                .any(|a| !g.councils[&t.settlements[i]].members.contains(a))
                    })
                {
                    return false;
                }
            } else {
                if t.resolved_day
                    .is_none_or(|d| d < t.posted_day || d > latest)
                    || (0..2).any(|i| t.votes[i].len() > t.electorate[i] as usize)
                {
                    return false;
                }
                match t.status {
                    TreatyStatusV7::LeaderRefused => {
                        if t.resolved_day != Some(t.posted_day)
                            || t.electorate != [0; 2]
                            || t.ratified_day.is_some()
                            || t.ends_day.is_some()
                        {
                            return false;
                        }
                    }
                    TreatyStatusV7::Rejected => {
                        if t.resolved_day != Some(t.closes_day)
                            || t.approved()
                            || t.ratified_day.is_some()
                            || t.ends_day.is_some()
                        {
                            return false;
                        }
                    }
                    TreatyStatusV7::Ratified
                    | TreatyStatusV7::Expired
                    | TreatyStatusV7::Dissolved => {
                        if !t.approved()
                            || t.ratified_day != Some(t.closes_day)
                            || t.ends_day
                                != t.ratified_day.and_then(|d| d.checked_add(AGREEMENT_DAYS))
                        {
                            return false;
                        }
                        if t.status == TreatyStatusV7::Ratified {
                            if t.resolved_day != t.ratified_day
                                || t.ends_day.is_none_or(|d| d < latest.saturating_sub(1))
                                || !pairs.insert(t.settlements)
                            {
                                return false;
                            }
                            for s in t.settlements {
                                let set = active.entry(s).or_default();
                                if set.len() >= TREATY_LINK_LIMIT {
                                    return false;
                                }
                                set.insert(id);
                            }
                        } else if t.resolved_day < t.ratified_day
                            || t.status == TreatyStatusV7::Expired && t.resolved_day <= t.ends_day
                        {
                            return false;
                        }
                    }
                    TreatyStatusV7::Pending => unreachable!(),
                }
            }
        }
        pending == self.pending && active == self.active
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn two_councils(seed: u64) -> Option<(WorldV3, [u64; 2])> {
        let mut w = WorldV3::synthetic_region_v7(seed, 1).unwrap();
        let a = w.establish_settlement(1, "West").unwrap();
        let east = Position { x: 3, y: 0 };
        for n in 0..7 {
            let actor = w
                .spawn_synthetic(SpeciesId::Human, 22 + n, Position::ORIGIN)
                .unwrap();
            let _ = w.invite_member(a, actor).unwrap();
        }
        let founder = w.spawn_synthetic(SpeciesId::Human, 28, east).unwrap();
        let b = w.establish_settlement(founder, "East").unwrap();
        for n in 0..7 {
            let actor = w.spawn_synthetic(SpeciesId::Human, 22 + n, east).unwrap();
            let _ = w.invite_member(b, actor).unwrap();
        }
        for c in [a, b] {
            let organizer = w
                .settlement(c)
                .unwrap()
                .members()
                .find(|x| w.join_choice_v7(*x, c))?;
            w.form_council_v7(organizer, c).ok()?;
        }
        for _ in 0..18 {
            w.advance(1, u32::MAX).unwrap();
            if [a, b].iter().all(|c| {
                w.council_v7(*c)
                    .is_some_and(|v| v.leader.is_some() && v.members.len() >= 3)
            }) {
                return Some((w, [a, b]));
            }
        }
        None
    }
    fn pending_fixture() -> (WorldV3, u64, [u64; 2]) {
        for seed in 1..=80 {
            let Some((mut w, cs)) = two_councils(seed) else {
                continue;
            };
            let a = w.council_v7(cs[0]).unwrap().leader.unwrap();
            let b = w.council_v7(cs[1]).unwrap().leader.unwrap();
            if w.entity(a).unwrap().position() != w.entity(b).unwrap().position() {
                assert_eq!(w.propose_welcome_treaty_v7(a, b), Err(V3Error::Invalid));
                let target = w.entity(b).unwrap().position();
                if w.offer_destination(a, target).ok() != Some(TravelReply::Accepted) {
                    continue;
                }
                w.advance(1, u32::MAX).unwrap();
            }
            if w.entity(a).unwrap().position() != w.entity(b).unwrap().position() {
                continue;
            }
            let Ok(id) = w.propose_welcome_treaty_v7(a, b) else {
                continue;
            };
            if w.treaty_v7(id).unwrap().status != TreatyStatusV7::Pending {
                continue;
            }
            // The traveling delegate may independently return home for ratification.
            let home = w.settlement(cs[0]).unwrap().position();
            let _ = w.offer_destination(a, home);
            let old = w.clone();
            w.advance(RATIFY_DAYS, u32::MAX).unwrap();
            if w.treaty_v7(id).unwrap().status == TreatyStatusV7::Ratified {
                return (old, id, cs);
            }
        }
        panic!("no actual leaders meeting and two-council ratification fixture");
    }
    #[test]
    fn actual_contact_and_two_independent_ballots_enable_only_voluntary_migration() {
        let (mut w, id, cs) = pending_fixture();
        assert_eq!(w.treaty_v7(id).unwrap().status, TreatyStatusV7::Pending);
        assert_eq!(w.treaty_migration_bonus_v7(Some(cs[0]), cs[1], w.day), 0);
        let mut split = w.clone();
        w.advance(RATIFY_DAYS, u32::MAX).unwrap();
        let mut p = split.advance(RATIFY_DAYS, 1).unwrap();
        while p.pending_days > 0 {
            split = WorldV3::from_json(&split.to_json().unwrap()).unwrap();
            p = split.advance(0, 19).unwrap();
        }
        assert_eq!(w.hash().unwrap(), split.hash().unwrap());
        let t = w.treaty_v7(id).unwrap();
        assert_eq!(t.status, TreatyStatusV7::Ratified);
        assert!(t.approved());
        assert_eq!(t.ratified_day, Some(t.closes_day));
        assert_eq!(w.treaty_migration_bonus_v7(Some(cs[0]), cs[1], w.day), 8);
        assert_eq!(w.treaty_migration_bonus_v7(Some(cs[1]), cs[0], w.day), 8);
        assert_eq!(w.treaty_migration_bonus_v7(None, cs[1], w.day), 0);
        assert!(w.valid());
        let mut forged = w.clone();
        forged
            .governance_v7
            .as_mut()
            .unwrap()
            .diplomacy
            .as_mut()
            .unwrap()
            .active
            .clear();
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
        let depart: Vec<u64> = w
            .council_v7(cs[0])
            .unwrap()
            .members
            .iter()
            .copied()
            .skip(1)
            .collect();
        for a in depart {
            w.retire_synthetic(a).unwrap();
        }
        assert!(!w.active_treaty_v7(cs[0], cs[1], w.day));
        w.advance(1, u32::MAX).unwrap();
        assert_eq!(w.treaty_v7(id).unwrap().status, TreatyStatusV7::Dissolved);
        assert_eq!(w.treaty_migration_bonus_v7(Some(cs[0]), cs[1], w.day), 0);
        assert!(w.valid());
    }
}
