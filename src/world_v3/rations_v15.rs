//! Optional adult local subsistence distribution from already communal stock.
//! Existing raw/processed ownership, treatment and survival remain authoritative.
//! No real-world water quality claims, forced ownership, or new market rights.
use super::*;
const RETAINED_RATIONS: usize = 256;
type RetainedRationTotalsV15 = ([u64; 3], [u64; 3], u32, [u32; 3], [u32; 3]);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RationKindV15 {
    Food,
    RawWater,
    PotableWater,
}
impl RationKindV15 {
    pub(super) fn index(self) -> usize {
        match self {
            Self::Food => 0,
            Self::RawWater => 1,
            Self::PotableWater => 2,
        }
    }
    fn need(self) -> u8 {
        match self {
            Self::Food => 0,
            _ => 1,
        }
    }
    fn raw(self) -> Option<Resource> {
        match self {
            Self::Food => Some(Resource::Food),
            Self::RawWater => Some(Resource::Water),
            _ => None,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RationEventV15 {
    pub id: u64,
    pub day: u32,
    pub actor: u64,
    pub settlement: u64,
    pub kind: RationKindV15,
    pub stock_before: u32,
    pub consumed: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RationSettlementV15 {
    pub settlement: u64,
    pub last_day: u32,
    pub issued: [u64; 3],
    pub consumed: [u64; 3],
    pub issued_today: [u32; 3],
    pub consumed_today: [u32; 3],
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RationsV15 {
    started_day: u32,
    enabled: bool,
    total_events: u64,
    baseline_consumed: [u64; 3],
    pub(super) settlements: BTreeMap<u64, RationSettlementV15>,
    pub(super) recent: VecDeque<RationEventV15>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RationSummaryV15 {
    pub enabled: bool,
    pub issued: [u64; 3],
    pub consumed: [u64; 3],
    pub settlements: u32,
    pub retained: u32,
    pub oldest_event: u64,
    pub newest_event: u64,
}
pub(super) struct PreparedRationV15 {
    event: RationEventV15,
    record: RationSettlementV15,
}
impl WorldV3 {
    pub fn enable_v15(&mut self) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.pending_days != 0 {
            return Err(V3Error::Busy);
        }
        if self.rations_v15.is_some() {
            return Ok(());
        }
        if self.spatial_version() != 14 {
            return Err(V3Error::Invalid);
        }
        self.rations_v15 = Some(RationsV15 {
            started_day: self.day,
            enabled: false,
            total_events: 0,
            baseline_consumed: [
                self.consumed[Resource::Food.index()],
                self.consumed[Resource::Water.index()],
                self.potable_consumed_v6(),
            ],
            settlements: BTreeMap::new(),
            recent: VecDeque::new(),
        });
        Ok(())
    }
    pub fn canonical_v15(seed: u64) -> Self {
        let mut w = Self::canonical_v14(seed);
        w.enable_v15().expect("arrival");
        w
    }
    pub fn synthetic_region_v15(seed: u64, count: usize) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_v14(seed, count)?;
        w.enable_v15()?;
        Ok(w)
    }
    pub fn synthetic_region_with_record_limit_v15(
        seed: u64,
        count: usize,
        limit: u32,
    ) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_with_record_limit_v14(seed, count, limit)?;
        w.enable_v15()?;
        Ok(w)
    }
    pub fn set_rationing_v15(&mut self, enabled: bool) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.pending_days != 0 {
            return Err(V3Error::Busy);
        }
        self.rations_v15.as_mut().ok_or(V3Error::Invalid)?.enabled = enabled;
        Ok(())
    }
    pub fn ration_summary_v15(&self) -> Option<RationSummaryV15> {
        let b = self.rations_v15.as_ref()?;
        let mut issued = [0u64; 3];
        let mut consumed = [0u64; 3];
        for r in b.settlements.values() {
            for i in 0..3 {
                issued[i] += r.issued[i];
                consumed[i] += r.consumed[i];
            }
        }
        Some(RationSummaryV15 {
            enabled: b.enabled,
            issued,
            consumed,
            settlements: b.settlements.len() as u32,
            retained: b.recent.len() as u32,
            oldest_event: b.recent.front().map_or(0, |e| e.id),
            newest_event: b.recent.back().map_or(0, |e| e.id),
        })
    }
    pub fn ration_settlement_v15(&self, id: u64) -> Option<&RationSettlementV15> {
        self.rations_v15.as_ref()?.settlements.get(&id)
    }
    pub fn ration_event_v15(&self, id: u64) -> Option<&RationEventV15> {
        let b = self.rations_v15.as_ref()?;
        let offset = id.checked_sub(b.recent.front()?.id)?;
        b.recent.get(usize::try_from(offset).ok()?)
    }
    /// Local adult access only, same membership rule as existing withdrawals.
    /// Child guardian/meal logic is deliberately not replaced.
    pub(super) fn ration_member_v15(&self, actor: u64, day: u32) -> Option<u64> {
        let b = self.rations_v15.as_ref()?;
        if !b.enabled || day <= b.started_day {
            return None;
        }
        let a = self.entities.get(&actor)?;
        let settlement = *self.memberships.get(&actor)?;
        let s = self.settlements.get(&settlement)?;
        if a.life != Life::Alive
            || a.species != SpeciesId::Human
            || a.age_years < 18
            || a.position != s.position()
            || self.inventory_space_v6(actor) == 0
        {
            return None;
        }
        Some(settlement)
    }
    pub(super) fn prepare_ration_v15(
        &self,
        actor: u64,
        settlement: u64,
        day: u32,
        kind: RationKindV15,
        stock_before: u32,
        consumed: bool,
    ) -> Result<PreparedRationV15, V3Error> {
        let b = self.rations_v15.as_ref().ok_or(V3Error::Invalid)?;
        if self.ration_member_v15(actor, day) != Some(settlement) || stock_before == 0 {
            return Err(V3Error::Invalid);
        }
        let id = b.total_events.checked_add(1).ok_or(V3Error::Overflow)?;
        let mut record = b
            .settlements
            .get(&settlement)
            .cloned()
            .unwrap_or(RationSettlementV15 {
                settlement,
                last_day: day,
                issued: [0; 3],
                consumed: [0; 3],
                issued_today: [0; 3],
                consumed_today: [0; 3],
            });
        if record.last_day > day {
            return Err(V3Error::BadSave);
        }
        if record.last_day < day {
            record.last_day = day;
            record.issued_today = [0; 3];
            record.consumed_today = [0; 3];
        }
        let i = kind.index();
        record.issued[i] = record.issued[i].checked_add(1).ok_or(V3Error::Overflow)?;
        record.issued_today[i] = record.issued_today[i]
            .checked_add(1)
            .ok_or(V3Error::Overflow)?;
        if consumed {
            record.consumed[i] = record.consumed[i].checked_add(1).ok_or(V3Error::Overflow)?;
            record.consumed_today[i] = record.consumed_today[i]
                .checked_add(1)
                .ok_or(V3Error::Overflow)?;
        }
        Ok(PreparedRationV15 {
            event: RationEventV15 {
                id,
                day,
                actor,
                settlement,
                kind,
                stock_before,
                consumed,
            },
            record,
        })
    }
    pub(super) fn commit_ration_v15(&mut self, p: PreparedRationV15) -> u64 {
        let b = self.rations_v15.as_mut().expect("prepared ration");
        let id = p.event.id;
        b.total_events = id;
        b.settlements.insert(p.record.settlement, p.record);
        if b.recent.len() == RETAINED_RATIONS {
            b.recent.pop_front();
        }
        b.recent.push_back(p.event);
        id
    }
    pub(super) fn issue_raw_ration_v15(
        &mut self,
        actor: u64,
        day: u32,
        kind: RationKindV15,
    ) -> Result<Option<u64>, V3Error> {
        let Some(r) = kind.raw() else {
            return Err(V3Error::Invalid);
        };
        let Some(s) = self.ration_member_v15(actor, day) else {
            return Ok(None);
        };
        if self.entities[&actor].inventory(r) > 0 {
            return Ok(None);
        }
        let available = self.settlements[&s].stock(r);
        if available == 0 {
            return Ok(None);
        }
        let p = self.prepare_ration_v15(actor, s, day, kind, available, false)?;
        // The actual standard daily consumption still occurs after cognition.
        // Preflight its counter before changing communal/personal ownership.
        self.consumed[r.index()]
            .checked_add(1)
            .ok_or(V3Error::Overflow)?;
        self.withdraw_owned_v15(actor, s, r, 1)?;
        Ok(Some(self.commit_ration_v15(p)))
    }
    pub(super) fn confirm_raw_ration_v15(&mut self, event_id: u64) {
        let b = self.rations_v15.as_mut().expect("issued ration book");
        // One actor can issue at most two raw events in its current step,
        // so neither can be evicted before that step's real consumption.
        let offset = (event_id - b.recent.front().expect("issued event").id) as usize;
        let event = b.recent.get_mut(offset).expect("issued event retained");
        debug_assert_eq!(event.id, event_id);
        debug_assert!(!event.consumed && event.kind.raw().is_some());
        let record = b
            .settlements
            .get_mut(&event.settlement)
            .expect("issued settlement record");
        let i = event.kind.index();
        debug_assert_eq!(record.last_day, event.day);
        debug_assert!(
            record.consumed[i] < record.issued[i]
                && record.consumed_today[i] < record.issued_today[i]
        );
        // Bounded above by previously preflighted issued counters.
        record.consumed[i] += 1;
        record.consumed_today[i] += 1;
        event.consumed = true;
    }
    pub(super) fn validate_rations_v15(&self, latest: u32) -> bool {
        let Some(b) = &self.rations_v15 else {
            return true;
        };
        if self.auto_barter_v14.is_none()
            || b.started_day > self.day
            || b.settlements.len() > self.settlements.len()
            || b.recent.len() != b.total_events.min(RETAINED_RATIONS as u64) as usize
        {
            return false;
        }
        let global = [
            self.consumed[Resource::Food.index()],
            self.consumed[Resource::Water.index()],
            self.potable_consumed_v6(),
        ];
        let mut issued = [0u64; 3];
        let mut consumed = [0u64; 3];
        for (&id, r) in &b.settlements {
            if id != r.settlement
                || !self.settlements.contains_key(&id)
                || r.last_day <= b.started_day
                || r.last_day > latest
                || r.issued_today.iter().all(|n| *n == 0)
                || u64::from(r.issued_today[1]) + u64::from(r.issued_today[2])
                    > MAX_POPULATION as u64
            {
                return false;
            }
            let bound = u64::from(r.last_day - b.started_day) * MAX_POPULATION as u64;
            if r.issued[1]
                .checked_add(r.issued[2])
                .is_none_or(|n| n > bound)
            {
                return false;
            }
            for i in 0..3 {
                if r.issued[i] > bound
                    || r.consumed[i] > r.issued[i]
                    || r.issued_today[i] as usize > MAX_POPULATION
                    || r.consumed_today[i] > r.issued_today[i]
                    || u64::from(r.issued_today[i]) > r.issued[i]
                    || u64::from(r.consumed_today[i]) > r.consumed[i]
                    || (i == 2
                        && (r.issued[i] != r.consumed[i]
                            || r.issued_today[i] != r.consumed_today[i]))
                {
                    return false;
                }
                let Some(x) = issued[i].checked_add(r.issued[i]) else {
                    return false;
                };
                issued[i] = x;
                let Some(x) = consumed[i].checked_add(r.consumed[i]) else {
                    return false;
                };
                consumed[i] = x;
            }
        }
        let world_bound = u64::from(latest - b.started_day) * MAX_POPULATION as u64;
        if issued[0] > world_bound
            || issued[1]
                .checked_add(issued[2])
                .is_none_or(|n| n > world_bound)
            || issued.into_iter().try_fold(0u64, |a, n| a.checked_add(n)) != Some(b.total_events)
            || (0..3).any(|i| {
                global[i]
                    .checked_sub(b.baseline_consumed[i])
                    .is_none_or(|n| n < consumed[i])
            })
        {
            return false;
        }
        let mut seen = BTreeSet::new();
        let mut prior_day = b.started_day;
        let full = b.total_events <= RETAINED_RATIONS as u64;
        let mut retained = BTreeMap::<u64, RetainedRationTotalsV15>::new();
        for (n, e) in b.recent.iter().enumerate() {
            let Some(record) = b.settlements.get(&e.settlement) else {
                return false;
            };
            let Some(actor) = self.entities.get(&e.actor) else {
                return false;
            };
            if e.id != b.total_events - b.recent.len() as u64 + 1 + n as u64
                || e.day <= b.started_day
                || e.day < prior_day
                || e.day > latest
                || e.day > record.last_day
                || !(1..=settlements::BUILT_STORAGE).contains(&e.stock_before)
                || actor.species != SpeciesId::Human
                || actor.age_years < 18
                || actor.last_update < e.day
                || (e.kind == RationKindV15::PotableWater && !e.consumed)
                || !seen.insert((e.actor, e.day, e.kind.need()))
            {
                return false;
            }
            let t = retained.entry(e.settlement).or_default();
            let i = e.kind.index();
            t.0[i] += 1;
            t.1[i] += u64::from(e.consumed);
            if t.2 != e.day {
                t.2 = e.day;
                t.3 = [0; 3];
                t.4 = [0; 3];
            }
            t.3[i] += 1;
            t.4[i] += u32::from(e.consumed);
            prior_day = e.day;
        }
        for (&id, r) in &b.settlements {
            if let Some(t) = retained.get(&id) {
                if r.last_day != t.2
                    || (0..3).any(|i| {
                        r.issued[i] < t.0[i]
                            || r.consumed[i] < t.1[i]
                            || r.issued_today[i] < t.3[i]
                            || r.consumed_today[i] < t.4[i]
                            || (full
                                && (r.issued[i] != t.0[i]
                                    || r.consumed[i] != t.1[i]
                                    || r.issued_today[i] != t.3[i]
                                    || r.consumed_today[i] != t.4[i]))
                    })
                {
                    return false;
                }
            } else if full || b.recent.front().is_none_or(|e| r.last_day > e.day) {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn communal_rations_v15_policy_cannot_change_already_queued_days() {
        let mut w = WorldV3::synthetic_region_v15(7, 1).unwrap();
        w.set_rationing_v15(true).unwrap();
        w.advance(2, 0).unwrap();
        let h = w.hash().unwrap();
        assert_eq!(w.set_rationing_v15(false), Err(V3Error::Busy));
        assert_eq!(w.hash().unwrap(), h);
        let mut old = WorldV3::synthetic_region_v14(7, 1).unwrap();
        old.advance(2, 0).unwrap();
        let h = old.hash().unwrap();
        assert_eq!(old.enable_v15(), Err(V3Error::Busy));
        assert_eq!(old.hash().unwrap(), h);
    }
    #[test]
    fn actual_rations_v15_keep_bounded_provenance_and_exact_older_totals() {
        let mut w = WorldV3::synthetic_region_v15(7, 1).unwrap();
        for n in 0..160 {
            let pos = Position {
                x: n % 16,
                y: n / 16,
            };
            let actor = if n == 0 {
                1
            } else {
                w.spawn_synthetic(SpeciesId::Human, 25, pos).unwrap()
            };
            let site = w
                .establish_settlement(actor, &format!("Actual stock site {n}"))
                .unwrap();
            for r in [Resource::Food, Resource::Water] {
                w.gather(actor, r, 1).unwrap();
                w.deposit(actor, site, r, 1).unwrap();
            }
        }
        w.set_rationing_v15(true).unwrap();
        w.advance(1, u32::MAX).unwrap();
        let s = w.ration_summary_v15().unwrap();
        assert_eq!(s.issued, [160, 160, 0]);
        assert_eq!(s.consumed, s.issued);
        assert_eq!(s.settlements, 160);
        assert_eq!(s.retained, 256);
        assert_eq!((s.oldest_event, s.newest_event), (65, 320));
        assert!(w.ration_event_v15(64).is_none());
        assert!(w.ration_event_v15(65).is_some());
        assert_eq!(w.ration_settlement_v15(1).unwrap().consumed, [1, 1, 0]);
        let restored = WorldV3::from_compact_v15(&w.to_compact_v15().unwrap()).unwrap();
        assert_eq!(restored.hash().unwrap(), w.hash().unwrap());
        assert_eq!(restored.ration_summary_v15(), Some(s));
        assert!(w.valid());
    }
}
