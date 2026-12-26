//! Small actual shared-practice system grounded in performed aid and lessons.
//! Participation days, transmission and community roots are persistent, not
//! invented ethnic labels, language, religion, festivals or automatic beliefs.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PracticeV7 {
    ReciprocalAid,
    Teaching,
}
impl PracticeV7 {
    fn index(self) -> usize {
        self as usize
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PracticeRecordV7 {
    pub level: u8,
    pub evidence_days: u32,
    pub transmissions: u32,
    pub last_observed: Option<u32>,
    pub learned_from: Option<u64>,
    pub origin_settlement: Option<u64>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PersonCultureV7 {
    pub practices: [PracticeRecordV7; 2],
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommunityCultureV7 {
    pub participation_days: [u64; 2],
    pub transmitted: [u64; 2],
    pub cross_community_exposures: [u64; 2],
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CultureBookV7 {
    personal: BTreeMap<u64, PersonCultureV7>,
    communities: BTreeMap<u64, CommunityCultureV7>,
}
impl WorldV3 {
    pub fn person_culture_v7(&self, id: u64) -> Option<&PersonCultureV7> {
        self.governance_v7
            .as_ref()?
            .culture
            .as_ref()?
            .personal
            .get(&id)
    }
    pub fn community_culture_v7(&self, id: u64) -> Option<CommunityCultureV7> {
        let g = self.governance_v7.as_ref()?;
        self.settlements.contains_key(&id).then(|| {
            g.culture
                .as_ref()
                .and_then(|c| c.communities.get(&id))
                .cloned()
                .unwrap_or_default()
        })
    }
    pub(in crate::world_v3) fn culture_bonus_v7(&self, id: u64, p: PracticeV7) -> u16 {
        self.person_culture_v7(id).map_or(0, |c| {
            u16::from(c.practices[p.index()].level.saturating_sub(2)) * 2
        })
    }
    pub(in crate::world_v3) fn decay_culture_v7(&mut self, id: u64, day: u32) {
        let Some(p) = self
            .governance_v7
            .as_mut()
            .and_then(|g| g.culture.as_mut())
            .and_then(|c| c.personal.get_mut(&id))
        else {
            return;
        };
        for r in &mut p.practices {
            if r.last_observed
                .is_some_and(|last| day > last && (day - last).is_multiple_of(90))
            {
                r.level = r.level.saturating_sub(1);
            }
        }
    }
    pub(in crate::world_v3) fn record_culture_v7(
        &mut self,
        actor: u64,
        peer: u64,
        day: u32,
        kind: SocialOutcome,
    ) {
        if self.governance_v7.is_none() || actor == peer {
            return;
        }
        let p = match kind {
            SocialOutcome::Aid => PracticeV7::ReciprocalAid,
            SocialOutcome::Lesson => PracticeV7::Teaching,
            _ => return,
        };
        let i = p.index();
        let (Some(a), Some(b)) = (self.entities.get(&actor), self.entities.get(&peer)) else {
            return;
        };
        if a.species != SpeciesId::Human
            || b.species != SpeciesId::Human
            || a.life != Life::Alive
            || b.life != Life::Alive
            || a.position != b.position
        {
            return;
        }
        let community = self
            .memberships
            .get(&actor)
            .copied()
            .filter(|id| self.settlements[id].position() == a.position);
        let prior = self
            .person_culture_v7(actor)
            .map_or(PracticeRecordV7::default(), |c| c.practices[i]);
        if prior.last_observed.is_some_and(|last| last >= day) {
            return;
        }
        let teacher = self
            .person_culture_v7(peer)
            .map_or(PracticeRecordV7::default(), |c| c.practices[i]);
        let learned = teacher.level >= 3 && prior.level < 3;
        let g = self.governance_v7.as_mut().unwrap();
        let book = g.culture.get_or_insert_with(Default::default);
        let r = &mut book.personal.entry(actor).or_default().practices[i];
        r.evidence_days += 1;
        r.last_observed = Some(day);
        r.level = r.level.saturating_add(1 + u8::from(learned)).min(5);
        if learned {
            r.transmissions += 1;
            r.learned_from = Some(peer);
        }
        if r.origin_settlement.is_none() && r.level >= 3 {
            r.origin_settlement = if learned {
                teacher.origin_settlement.or(community)
            } else {
                community
            };
        }
        if let Some(id) = community {
            let c = book.communities.entry(id).or_default();
            c.participation_days[i] += 1;
            c.transmitted[i] += u64::from(learned);
            c.cross_community_exposures[i] +=
                u64::from(r.origin_settlement.is_some_and(|origin| origin != id) && r.level >= 3);
        }
    }
}
impl CultureBookV7 {
    pub(super) fn valid(&self, w: &WorldV3, latest: u32) -> bool {
        if self.personal.len() > w.entities.len() || self.communities.len() > w.settlements.len() {
            return false;
        }
        let mut evidence = [0u64; 2];
        let mut learned = [0u64; 2];
        for (&id, p) in &self.personal {
            if w.entities
                .get(&id)
                .is_none_or(|e| e.species != SpeciesId::Human)
            {
                return false;
            }
            for (i, r) in p.practices.iter().enumerate() {
                if r.level > 5
                    || r.evidence_days > latest.saturating_add(1)
                    || r.transmissions > r.evidence_days
                    || u32::from(r.level) > r.evidence_days.saturating_add(r.transmissions)
                    || (r.evidence_days > 0) != r.last_observed.is_some()
                    || r.last_observed.is_some_and(|d| d > latest)
                    || (r.transmissions > 0) != r.learned_from.is_some()
                    || r.learned_from.is_some_and(|peer| {
                        peer == id
                            || w.entities
                                .get(&peer)
                                .is_none_or(|e| e.species != SpeciesId::Human)
                    })
                    || r.origin_settlement
                        .is_some_and(|s| !w.settlements.contains_key(&s))
                {
                    return false;
                }
                evidence[i] += u64::from(r.evidence_days);
                learned[i] += u64::from(r.transmissions);
            }
        }
        let mut observed = [0u64; 2];
        let mut transmitted = [0u64; 2];
        for (&id, c) in &self.communities {
            if !w.settlements.contains_key(&id) {
                return false;
            }
            for i in 0..2 {
                if c.transmitted[i] > c.participation_days[i]
                    || c.cross_community_exposures[i] > c.participation_days[i]
                {
                    return false;
                }
                let Some(n) = observed[i].checked_add(c.participation_days[i]) else {
                    return false;
                };
                observed[i] = n;
                let Some(n) = transmitted[i].checked_add(c.transmitted[i]) else {
                    return false;
                };
                transmitted[i] = n;
            }
        }
        (0..2).all(|i| observed[i] <= evidence[i] && transmitted[i] <= learned[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_local_teaching_produces_persistent_shared_practice_and_replay() {
        let mut selected = None;
        for seed in 1..=24 {
            let mut w = WorldV3::canonical_v7(seed);
            let c = w.establish_settlement(1, "Camp").unwrap();
            for a in 2..=5 {
                let _ = w.invite_member(c, a).unwrap();
            }
            w.gather(2, Resource::Medicine, 2).unwrap();
            let mut split = w.clone();
            w.advance(20, u32::MAX).unwrap();
            if w.community_culture_v7(c).unwrap().participation_days[1] > 0
                && w.entities()
                    .any(|e| w.culture_bonus_v7(e.id(), PracticeV7::Teaching) > 0)
            {
                let mut p = split.advance(20, 1).unwrap();
                while p.pending_days > 0 {
                    split = WorldV3::from_json(&split.to_json().unwrap()).unwrap();
                    p = split.advance(0, 23).unwrap();
                }
                assert_eq!(w.hash().unwrap(), split.hash().unwrap());
                selected = Some((w, c));
                break;
            }
        }
        let (w, c) = selected.expect("actual repeated local lessons create practice");
        let stats = w.community_culture_v7(c).unwrap();
        assert!(stats.participation_days[1] > 0);
        let actor = w
            .entities()
            .find(|e| w.culture_bonus_v7(e.id(), PracticeV7::Teaching) > 0)
            .unwrap()
            .id();
        let p = w.person_culture_v7(actor).unwrap().practices[1];
        assert!(p.evidence_days > 0 && p.level >= 3);
        assert!((2..=6).contains(&w.culture_bonus_v7(actor, PracticeV7::Teaching)));
        let mut decay = w.clone();
        decay.decay_culture_v7(actor, p.last_observed.unwrap() + 90);
        assert_eq!(
            decay.person_culture_v7(actor).unwrap().practices[1].level,
            p.level - 1
        );
        assert!(w.valid());
        let mut forged = w.clone();
        forged
            .governance_v7
            .as_mut()
            .unwrap()
            .culture
            .as_mut()
            .unwrap()
            .personal
            .get_mut(&actor)
            .unwrap()
            .practices[1]
            .origin_settlement = Some(u64::MAX);
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
    }
    #[test]
    fn practice_hook_is_bounded_and_ignores_nonlocal_or_nonlearning_events() {
        let mut w = WorldV3::synthetic_region_v7(7, 2).unwrap();
        let c = w.establish_settlement(1, "Camp").unwrap();
        w.record_culture_v7(1, 2, 0, SocialOutcome::Observed);
        assert!(w.person_culture_v7(1).is_none());
        // Hook-level fixture: caller has already performed an accepted aid action.
        // Repeated same-day delivery cannot artificially inflate learning.
        w.record_culture_v7(1, 2, 0, SocialOutcome::Aid);
        w.record_culture_v7(1, 2, 0, SocialOutcome::Aid);
        assert_eq!(
            w.person_culture_v7(1).unwrap().practices[0].evidence_days,
            1
        );
        assert_eq!(w.community_culture_v7(c).unwrap().participation_days[0], 1);
        let remote = w
            .spawn_synthetic(SpeciesId::Human, 22, Position { x: 10, y: 0 })
            .unwrap();
        w.record_culture_v7(1, remote, 0, SocialOutcome::Lesson);
        assert_eq!(w.person_culture_v7(1).unwrap().practices[1].level, 0);
    }
}
