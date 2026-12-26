//! Bounded reciprocal local barter. Both NPCs independently evaluate utility,
//! survival and capacity; no price/currency or forced exchange is introduced.
//! Pending offered assets remain the proposer's reserved property.
use super::*;
const BARTER_HISTORY_LIMIT: usize = 20_000;
const BARTER_DAYS: u32 = 3;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum BarterAssetV6 {
    Raw(Resource),
    Good(GoodV6),
}
impl BarterAssetV6 {
    fn mass(self) -> u32 {
        match self {
            Self::Raw(_) => 1,
            Self::Good(g) => g.mass(),
        }
    }
    fn valid(self) -> bool {
        self != Self::Good(GoodV6::HandTool)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BarterLegV6 {
    pub asset: BarterAssetV6,
    pub amount: u32,
}
impl BarterLegV6 {
    fn valid(self) -> bool {
        self.asset.valid()
            && self.amount > 0
            && self.amount <= INVENTORY_CAPACITY / self.asset.mass()
    }
    fn mass(self) -> u32 {
        self.amount * self.asset.mass()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BarterStatusV6 {
    Pending,
    Accepted,
    MakerRefused,
    ReceiverRefused,
    Unavailable,
    Cancelled,
    Expired,
    Separated,
    ParticipantEnded,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BarterOfferV6 {
    pub id: u64,
    pub maker: u64,
    pub receiver: u64,
    pub offered: BarterLegV6,
    pub requested: BarterLegV6,
    pub posted_day: u32,
    pub expires_day: u32,
    pub resolved_day: Option<u32>,
    pub status: BarterStatusV6,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BarterBookV6 {
    next: u64,
    offers: BTreeMap<u64, BarterOfferV6>,
    engaged: BTreeMap<u64, u64>,
}
impl Default for BarterBookV6 {
    fn default() -> Self {
        Self {
            next: 1,
            offers: BTreeMap::new(),
            engaged: BTreeMap::new(),
        }
    }
}
impl BarterBookV6 {
    pub(super) fn reserved_mass(&self, actor: u64) -> u32 {
        self.engaged
            .get(&actor)
            .and_then(|id| self.offers.get(id))
            .filter(|o| o.maker == actor)
            .map_or(0, |o| o.offered.mass())
    }
    fn validate(
        &self,
        e: &EconomyV6,
        w: &WorldV3,
        latest: u32,
        raw: &mut [u64; 6],
        goods: &mut [u64; GOODS_COUNT],
    ) -> bool {
        if self.offers.len() > BARTER_HISTORY_LIMIT || self.next != self.offers.len() as u64 + 1 {
            return false;
        }
        let mut engaged = BTreeMap::new();
        for (&id, o) in &self.offers {
            if id == 0
                || id >= self.next
                || id != o.id
                || o.maker == o.receiver
                || !o.offered.valid()
                || !o.requested.valid()
                || o.offered.asset == o.requested.asset
                || o.posted_day > latest
                || o.posted_day.checked_add(BARTER_DAYS) != Some(o.expires_day)
                || [o.maker, o.receiver].iter().any(|a| {
                    w.entities
                        .get(a)
                        .is_none_or(|x| x.species != SpeciesId::Human)
                })
            {
                return false;
            }
            if o.status == BarterStatusV6::Pending {
                if o.resolved_day.is_some()
                    || o.expires_day < latest.saturating_sub(1)
                    || [o.maker, o.receiver]
                        .iter()
                        .any(|a| w.entities[a].life != Life::Alive || w.minor_v5(*a))
                    || engaged.insert(o.maker, id).is_some()
                    || engaged.insert(o.receiver, id).is_some()
                    || u64::from(w.entities[&o.maker].total())
                        + mass(&e.person(o.maker))
                        + u64::from(o.offered.mass())
                        > u64::from(INVENTORY_CAPACITY)
                {
                    return false;
                }
                match o.offered.asset {
                    BarterAssetV6::Raw(r) => raw[r.index()] += u64::from(o.offered.amount),
                    BarterAssetV6::Good(g) => goods[g.index()] += u64::from(o.offered.amount),
                }
            } else if o.resolved_day.is_none_or(|d| {
                d < o.posted_day
                    || d > latest
                    || (o.status == BarterStatusV6::Accepted
                        && (d <= o.posted_day || d > o.expires_day))
                    || (o.status == BarterStatusV6::Expired && d <= o.expires_day)
            }) {
                return false;
            }
        }
        self.engaged == engaged
    }
}
impl EconomyV6 {
    pub(super) fn validate_barter(
        &self,
        w: &WorldV3,
        latest: u32,
        raw: &mut [u64; 6],
        goods: &mut [u64; GOODS_COUNT],
    ) -> bool {
        self.barter
            .as_ref()
            .is_none_or(|b| b.validate(self, w, latest, raw, goods))
    }
}
impl WorldV3 {
    pub fn barter_offer_v6(&self, id: u64) -> Option<&BarterOfferV6> {
        self.economy_v6.as_ref()?.barter.as_ref()?.offers.get(&id)
    }
    pub fn barter_offers_v6(&self) -> impl Iterator<Item = &BarterOfferV6> {
        self.economy_v6
            .iter()
            .filter_map(|e| e.barter.as_ref())
            .flat_map(|b| b.offers.values())
    }
    pub(in crate::world_v3) fn barter_engaged_v10(&self, actor: u64) -> bool {
        self.economy_v6
            .as_ref()
            .and_then(|e| e.barter.as_ref())
            .is_some_and(|b| b.engaged.contains_key(&actor))
    }
    fn barter_actor(&self, id: u64) -> bool {
        self.entities.get(&id).is_some_and(|e| {
            e.life == Life::Alive && e.species == SpeciesId::Human && e.health >= 40
        }) && !self.minor_v5(id)
            && !self.cargo_active_v10(id)
    }
    fn barter_amount(&self, id: u64, a: BarterAssetV6) -> u32 {
        match a {
            BarterAssetV6::Raw(r) => self.entities[&id].inventory(r),
            BarterAssetV6::Good(g) => self.economy_v6.as_ref().unwrap().person(id)[g.index()],
        }
    }
    fn barter_safe(&self, id: u64, leg: BarterLegV6) -> bool {
        let count = self.barter_amount(id, leg.asset);
        let reserve = match leg.asset {
            BarterAssetV6::Raw(Resource::Food | Resource::Water) => 2,
            BarterAssetV6::Good(GoodV6::PotableWater)
                if self.entities[&id].inventory(Resource::Water) < 2 =>
            {
                1
            }
            _ => 0,
        };
        count >= leg.amount.saturating_add(reserve)
    }
    fn barter_vote(&self, id: u64, outgoing: BarterLegV6, incoming: BarterLegV6) -> bool {
        if !self.barter_actor(id) || !self.barter_safe(id, outgoing) {
            return false;
        }
        let resident = &self.entities[&id];
        let desire = match incoming.asset {
            BarterAssetV6::Raw(Resource::Food) if resident.inventory(Resource::Food) < 2 => {
                5 + u32::from(resident.hunger.min(3))
            }
            BarterAssetV6::Raw(Resource::Water) | BarterAssetV6::Good(GoodV6::PotableWater)
                if resident.inventory(Resource::Water) < 2 =>
            {
                5 + u32::from(resident.thirst.min(3))
            }
            BarterAssetV6::Raw(Resource::Medicine) if resident.medical.needs_treatment() => 6,
            _ if self.barter_amount(id, incoming.asset) == 0 => 4,
            _ if self.barter_amount(id, incoming.asset) < 3 => 3,
            _ => 1,
        };
        let cost = if self.barter_amount(id, outgoing.asset) - outgoing.amount < 2 {
            3
        } else {
            1
        };
        let cooperation = u32::from(resident.mind.personality().cooperation) / 40;
        desire * incoming.mass() + cooperation >= cost * outgoing.mass()
    }
    fn barter_change(&mut self, id: u64, leg: BarterLegV6, add: bool) {
        // All callers preflight ownership/capacity before the atomic transfer.
        let p = match leg.asset {
            BarterAssetV6::Raw(r) => &mut self.entities.get_mut(&id).unwrap().inventory[r.index()],
            BarterAssetV6::Good(g) => &mut self
                .economy_v6
                .as_mut()
                .unwrap()
                .personal
                .entry(id)
                .or_insert([0; GOODS_COUNT])[g.index()],
        };
        if add {
            *p += leg.amount
        } else {
            *p -= leg.amount;
        }
    }
    pub fn offer_barter_v6(
        &mut self,
        maker: u64,
        receiver: u64,
        offered: BarterLegV6,
        requested: BarterLegV6,
    ) -> Result<u64, V3Error> {
        self.ensure_boundary()?;
        let e = self.economy_v6.as_ref().ok_or(V3Error::Invalid)?;
        if maker == receiver
            || !self.barter_actor(maker)
            || !self.barter_actor(receiver)
            || self.entities[&maker].position != self.entities[&receiver].position
            || !offered.valid()
            || !requested.valid()
            || offered.asset == requested.asset
        {
            return Err(V3Error::Invalid);
        }
        if e.barter
            .as_ref()
            .is_some_and(|b| b.offers.len() >= BARTER_HISTORY_LIMIT)
        {
            return Err(V3Error::Capacity);
        }
        if e.barter
            .as_ref()
            .is_some_and(|b| b.engaged.contains_key(&maker) || b.engaged.contains_key(&receiver))
        {
            return Err(V3Error::Busy);
        }
        let accepted = self.barter_vote(maker, offered, requested)
            && requested.mass()
                <= self
                    .inventory_space_v6(maker)
                    .saturating_add(offered.mass());
        let id = e.barter.as_ref().map_or(1, |b| b.next);
        let expires = self.day.checked_add(BARTER_DAYS).ok_or(V3Error::Overflow)?;
        if accepted {
            self.barter_change(maker, offered, false);
        }
        let book = self
            .economy_v6
            .as_mut()
            .unwrap()
            .barter
            .get_or_insert_with(Default::default);
        book.next += 1;
        let status = if accepted {
            BarterStatusV6::Pending
        } else {
            BarterStatusV6::MakerRefused
        };
        book.offers.insert(
            id,
            BarterOfferV6 {
                id,
                maker,
                receiver,
                offered,
                requested,
                posted_day: self.day,
                expires_day: expires,
                resolved_day: (!accepted).then_some(self.day),
                status,
            },
        );
        if accepted {
            book.engaged.insert(maker, id);
            book.engaged.insert(receiver, id);
        }
        Ok(id)
    }
    fn resolve_barter(&mut self, id: u64, status: BarterStatusV6, day: u32) {
        let o = self.barter_offer_v6(id).unwrap().clone();
        debug_assert_eq!(o.status, BarterStatusV6::Pending);
        if status == BarterStatusV6::Accepted {
            self.barter_change(o.receiver, o.requested, false);
            self.barter_change(o.receiver, o.offered, true);
            self.barter_change(o.maker, o.requested, true);
        } else {
            self.barter_change(o.maker, o.offered, true);
        }
        let book = self.economy_v6.as_mut().unwrap().barter.as_mut().unwrap();
        book.engaged.remove(&o.maker);
        book.engaged.remove(&o.receiver);
        let record = book.offers.get_mut(&id).unwrap();
        record.status = status;
        record.resolved_day = Some(day);
    }
    pub fn cancel_barter_v6(&mut self, maker: u64, id: u64) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        let o = self.barter_offer_v6(id).ok_or(V3Error::Invalid)?;
        if o.maker != maker || o.status != BarterStatusV6::Pending {
            return Err(V3Error::Invalid);
        }
        self.resolve_barter(id, BarterStatusV6::Cancelled, self.day);
        Ok(())
    }
    pub(in crate::world_v3) fn barter_tick_v6(&mut self, actor: u64, day: u32) {
        let Some(book) = self.economy_v6.as_ref().and_then(|e| e.barter.as_ref()) else {
            return;
        };
        let Some(&id) = book.engaged.get(&actor) else {
            return;
        };
        let o = book.offers[&id].clone();
        let outcome = if day > o.expires_day {
            Some(BarterStatusV6::Expired)
        } else if self.entities[&o.maker].life != Life::Alive
            || self.entities[&o.receiver].life != Life::Alive
        {
            Some(BarterStatusV6::ParticipantEnded)
        } else if !self.barter_actor(o.maker) || !self.barter_actor(o.receiver) {
            Some(BarterStatusV6::Unavailable)
        } else if self.entities[&o.maker].position != self.entities[&o.receiver].position {
            Some(BarterStatusV6::Separated)
        } else if matches!(
            o.offered.asset,
            BarterAssetV6::Raw(Resource::Food | Resource::Water)
        ) && self.barter_amount(o.maker, o.offered.asset) < 2
        {
            Some(BarterStatusV6::MakerRefused)
        } else if actor == o.receiver {
            if self.entities[&actor].fatigue > 75 {
                return;
            }
            if !self.barter_safe(o.receiver, o.requested)
                || o.offered.mass()
                    > self
                        .inventory_space_v6(o.receiver)
                        .saturating_add(o.requested.mass())
                || o.requested.mass()
                    > self
                        .inventory_space_v6(o.maker)
                        .saturating_add(o.offered.mass())
            {
                Some(BarterStatusV6::Unavailable)
            } else if !self.barter_vote(o.receiver, o.requested, o.offered) {
                Some(BarterStatusV6::ReceiverRefused)
            } else {
                Some(BarterStatusV6::Accepted)
            }
        } else {
            None
        };
        if let Some(s) = outcome {
            self.resolve_barter(id, s, day);
        }
    }
    pub(in crate::world_v3) fn end_barter_v6(&mut self, actor: u64, day: u32) {
        let Some(id) = self
            .economy_v6
            .as_ref()
            .and_then(|e| e.barter.as_ref())
            .and_then(|b| b.engaged.get(&actor))
            .copied()
        else {
            return;
        };
        self.resolve_barter(id, BarterStatusV6::ParticipantEnded, day);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn leg(r: Resource, n: u32) -> BarterLegV6 {
        BarterLegV6 {
            asset: BarterAssetV6::Raw(r),
            amount: n,
        }
    }
    fn fixture(seed: u64) -> WorldV3 {
        let mut w = WorldV3::synthetic_region_v6(seed, 2).unwrap();
        w.gather(1, Resource::Wood, 5).unwrap();
        w.gather(2, Resource::Stone, 5).unwrap();
        w
    }
    #[test]
    fn actual_actor_consent_atomic_exchange_and_budget_replay() {
        let mut done = None;
        for seed in 1..=32 {
            let mut w = fixture(seed);
            let id = w
                .offer_barter_v6(1, 2, leg(Resource::Wood, 2), leg(Resource::Stone, 2))
                .unwrap();
            assert_eq!(
                w.barter_offer_v6(id).unwrap().status,
                BarterStatusV6::Pending
            );
            assert_eq!(w.entity(1).unwrap().inventory(Resource::Wood), 3);
            assert_eq!(w.inventory_space_v6(1), 95);
            let mut split = WorldV3::from_compact_v6(&w.to_compact_v6().unwrap()).unwrap();
            w.advance(1, u32::MAX).unwrap();
            let mut p = split.advance(1, 1).unwrap();
            while p.pending_days > 0 {
                split = WorldV3::from_json(&split.to_json().unwrap()).unwrap();
                p = split.advance(0, 3).unwrap();
            }
            assert_eq!(split.hash().unwrap(), w.hash().unwrap());
            assert!(w.valid());
            if w.barter_offer_v6(id).unwrap().status == BarterStatusV6::Accepted {
                done = Some(w);
                break;
            }
        }
        let w = done.expect("at least one actual deterministic same-cell voluntary trade");
        assert_eq!(w.entity(1).unwrap().inventory(Resource::Wood), 3);
        assert_eq!(w.entity(1).unwrap().inventory(Resource::Stone), 2);
        assert_eq!(w.entity(2).unwrap().inventory(Resource::Wood), 2);
        assert_eq!(w.entity(2).unwrap().inventory(Resource::Stone), 3);
        assert_eq!(w.gathered[Resource::Wood.index()], 5);
        assert_eq!(w.gathered[Resource::Stone.index()], 5);
    }
    #[test]
    fn cancellation_participant_end_and_corruption_preserve_reserved_property() {
        let mut w = fixture(7);
        let id = w
            .offer_barter_v6(1, 2, leg(Resource::Wood, 2), leg(Resource::Stone, 2))
            .unwrap();
        assert_eq!(
            w.offer_barter_v6(2, 1, leg(Resource::Stone, 1), leg(Resource::Wood, 1)),
            Err(V3Error::Busy)
        );
        let mut forged = w.clone();
        forged
            .economy_v6
            .as_mut()
            .unwrap()
            .barter
            .as_mut()
            .unwrap()
            .engaged
            .clear();
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
        w.cancel_barter_v6(1, id).unwrap();
        assert_eq!(w.entity(1).unwrap().inventory(Resource::Wood), 5);
        assert_eq!(
            w.barter_offer_v6(id).unwrap().status,
            BarterStatusV6::Cancelled
        );
        let next = w
            .offer_barter_v6(1, 2, leg(Resource::Wood, 2), leg(Resource::Stone, 2))
            .unwrap();
        assert!(next > id);
        w.retire_synthetic(2).unwrap();
        assert_eq!(w.entity(1).unwrap().inventory(Resource::Wood), 5);
        assert_eq!(
            w.barter_offer_v6(next).unwrap().status,
            BarterStatusV6::ParticipantEnded
        );
        assert!(w.valid());
    }
    #[test]
    fn refusal_capacity_and_expiry_are_not_transfers() {
        let mut w = fixture(7);
        let rejected = w
            .offer_barter_v6(1, 2, leg(Resource::Wood, 5), leg(Resource::Stone, 1))
            .unwrap();
        assert_eq!(
            w.barter_offer_v6(rejected).unwrap().status,
            BarterStatusV6::MakerRefused
        );
        assert_eq!(w.entity(1).unwrap().inventory(Resource::Wood), 5);
        w.gather(1, Resource::Wood, 5).unwrap();
        w.gather(2, Resource::Stone, 95).unwrap();
        let pending = w
            .offer_barter_v6(1, 2, leg(Resource::Wood, 4), leg(Resource::Stone, 1))
            .unwrap();
        assert_eq!(
            w.barter_offer_v6(pending).unwrap().status,
            BarterStatusV6::Pending
        );
        w.barter_tick_v6(2, 1);
        assert_eq!(
            w.barter_offer_v6(pending).unwrap().status,
            BarterStatusV6::Unavailable
        );
        assert_eq!(w.entity(1).unwrap().inventory(Resource::Wood), 10);
        assert_eq!(w.entity(2).unwrap().inventory(Resource::Stone), 100);
        let mut w = fixture(7);
        let id = w
            .offer_barter_v6(1, 2, leg(Resource::Wood, 2), leg(Resource::Stone, 2))
            .unwrap();
        w.entities.get_mut(&2).unwrap().fatigue = 100;
        w.barter_tick_v6(2, 1);
        assert_eq!(
            w.barter_offer_v6(id).unwrap().status,
            BarterStatusV6::Pending
        );
        w.barter_tick_v6(2, BARTER_DAYS + 1);
        assert_eq!(
            w.barter_offer_v6(id).unwrap().status,
            BarterStatusV6::Expired
        );
        assert_eq!(w.entity(1).unwrap().inventory(Resource::Wood), 5);
        assert_eq!(w.entity(2).unwrap().inventory(Resource::Stone), 5);
        // This directly exercises the future actor-step expiry branch; the
        // actual replay test above exercises committed day/cursor invariants.
    }
    #[test]
    fn optional_barter_does_not_change_unparticipating_v6_or_v5_bytes() {
        let old = WorldV3::canonical_v5(7).to_json().unwrap();
        let w = WorldV3::canonical_v6(7);
        let bytes = w.to_json().unwrap();
        assert!(!String::from_utf8_lossy(&bytes).contains("\"barter\""));
        assert_eq!(
            WorldV3::from_json(&bytes).unwrap().to_json().unwrap(),
            bytes
        );
        assert_eq!(WorldV3::from_json(&old).unwrap().to_json().unwrap(), old);
    }
}
