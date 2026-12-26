//! Bounded real personal gift cargo. No commercial transport, transfer of
//! communal stock, forced worker, or free materials. Cargo is an actor-owned
//! reservation physically traveling with its carrier, not an instant shipment.
use super::*;
const LIMIT: usize = 20_000;
const MAX_DAYS: u32 = 30;
const CONTACT_LIMIT: usize = 20_000;
const CONTACT_MAX_AGE: u32 = 60;
const AUTO_PERIOD: u32 = 7;
fn disabled(v: &bool) -> bool {
    !*v
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CargoContactV10 {
    pub peer: u64,
    pub settlement: u64,
    pub observed_day: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CargoStatusV10 {
    CarrierRefused,
    Outbound,
    Delivered,
    ReceiverRefused,
    DestinationFull,
    Abandoned,
    ParticipantEnded,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CargoV10 {
    pub id: u64,
    pub actor: u64,
    pub receiver: u64,
    pub source: u64,
    pub destination: u64,
    pub resource: Resource,
    pub amount: u32,
    pub posted_day: u32,
    pub route_steps: u32,
    pub consent: TravelReply,
    pub status: CargoStatusV10,
    pub ended_day: Option<u32>,
    #[serde(default, skip_serializing_if = "disabled")]
    pub autonomous: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact_day: Option<u32>,
    pub end_position: Option<Position>,
    pub receiver_present: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CargoBookV10 {
    next: u64,
    jobs: BTreeMap<u64, CargoV10>,
    active: BTreeMap<u64, u64>,
    delivered: [u64; 6],
    #[serde(default, skip_serializing_if = "disabled")]
    autonomy: bool,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    contacts: BTreeMap<u64, CargoContactV10>,
    last_offer: BTreeMap<u64, u32>,
}
impl Default for CargoBookV10 {
    fn default() -> Self {
        Self {
            next: 1,
            jobs: BTreeMap::new(),
            active: BTreeMap::new(),
            delivered: [0; 6],
            autonomy: false,
            contacts: BTreeMap::new(),
            last_offer: BTreeMap::new(),
        }
    }
}
fn allowed(r: Resource) -> bool {
    matches!(r, Resource::Wood | Resource::Stone | Resource::Fiber)
}
impl CargoBookV10 {
    fn valid(&self, w: &WorldV3, latest: u32, raw: &mut [u64; 6]) -> bool {
        if self.jobs.len() > LIMIT
            || self.next != self.jobs.len() as u64 + 1
            || self.contacts.len() > CONTACT_LIMIT
        {
            return false;
        }
        if self.contacts.iter().any(|(&actor, c)| {
            actor == c.peer
                || !w
                    .entities
                    .get(&actor)
                    .is_some_and(|a| a.species == SpeciesId::Human)
                || !w
                    .entities
                    .get(&c.peer)
                    .is_some_and(|a| a.species == SpeciesId::Human)
                || !w.settlements.contains_key(&c.settlement)
                || c.observed_day == 0
                || c.observed_day > latest
        }) {
            return false;
        }
        let mut active = BTreeMap::new();
        let mut delivered = [0u64; 6];
        let mut last_offer = BTreeMap::new();
        for (&id, j) in &self.jobs {
            let (Some(a), Some(b), Some(origin), Some(dest)) = (
                w.entities.get(&j.actor),
                w.entities.get(&j.receiver),
                w.settlements.get(&j.source),
                w.settlements.get(&j.destination),
            ) else {
                return false;
            };
            if id == 0
                || id != j.id
                || id >= self.next
                || j.actor == j.receiver
                || j.source == j.destination
                || a.species != SpeciesId::Human
                || b.species != SpeciesId::Human
                || !allowed(j.resource)
                || !(1..=20).contains(&j.amount)
                || j.posted_day > latest
                || j.autonomous != j.contact_day.is_some()
                || j.contact_day.is_some_and(|d| {
                    d == 0 || d > j.posted_day || j.posted_day - d > CONTACT_MAX_AGE
                })
                || j.route_steps == 0
                || j.route_steps > 96
                || origin.position().distance(dest.position()) > 32
                || j.route_steps < origin.position().distance(dest.position())
                || (j.consent == TravelReply::Accepted)
                    == (j.status == CargoStatusV10::CarrierRefused)
                || j.ended_day.is_some_and(|d| d < j.posted_day || d > latest)
                || j.end_position.is_some_and(|p| !p.valid())
                || (j.ended_day.is_some() != j.end_position.is_some())
            {
                return false;
            }
            if last_offer
                .insert(j.actor, j.posted_day)
                .is_some_and(|previous| previous >= j.posted_day)
            {
                return false;
            }
            if j.status == CargoStatusV10::Outbound {
                if j.ended_day.is_some()
                    || j.receiver_present
                    || a.life != Life::Alive
                    || w.minor_v5(j.actor)
                    || w.memberships.get(&j.actor) != Some(&j.source)
                    || w.migrating_v4(j.actor)
                    || w.expedition_active_v8(j.actor)
                    || w.barter_engaged_v10(j.actor)
                    || active.insert(j.actor, id).is_some()
                    || u64::from(a.total()) + u64::from(j.amount) > u64::from(INVENTORY_CAPACITY)
                {
                    return false;
                }
                let i = j.resource.index();
                let Some(n) = raw[i].checked_add(u64::from(j.amount)) else {
                    return false;
                };
                raw[i] = n;
            } else {
                if j.ended_day.is_none() {
                    return false;
                }
                match j.status {
                    CargoStatusV10::CarrierRefused
                        if j.ended_day != Some(j.posted_day)
                            || j.end_position != Some(origin.position())
                            || j.receiver_present =>
                    {
                        return false
                    }
                    CargoStatusV10::Delivered
                    | CargoStatusV10::ReceiverRefused
                    | CargoStatusV10::DestinationFull
                        if !j.receiver_present
                            || j.end_position != Some(dest.position())
                            || j.ended_day == Some(j.posted_day) =>
                    {
                        return false
                    }
                    CargoStatusV10::Abandoned | CargoStatusV10::ParticipantEnded
                        if j.receiver_present =>
                    {
                        return false
                    }
                    _ => {}
                }
                if j.status == CargoStatusV10::Delivered {
                    let i = j.resource.index();
                    let Some(n) = delivered[i].checked_add(u64::from(j.amount)) else {
                        return false;
                    };
                    delivered[i] = n;
                }
            }
        }
        self.active == active && self.delivered == delivered && self.last_offer == last_offer
    }
}
impl WorldV3 {
    pub fn cargo_v10(&self, id: u64) -> Option<&CargoV10> {
        self.cargo_v10.as_ref()?.jobs.get(&id)
    }
    pub fn cargos_v10(&self) -> impl Iterator<Item = &CargoV10> {
        self.cargo_v10.iter().flat_map(|b| b.jobs.values())
    }
    pub fn cargo_delivered_v10(&self) -> Option<[u64; 6]> {
        Some(self.cargo_v10.as_ref()?.delivered)
    }
    pub fn cargo_active_v10(&self, actor: u64) -> bool {
        self.cargo_v10
            .as_ref()
            .is_some_and(|b| b.active.contains_key(&actor))
    }
    pub(super) fn cargo_mass_v10(&self, actor: u64) -> u32 {
        self.cargo_v10
            .as_ref()
            .and_then(|b| b.active.get(&actor).and_then(|id| b.jobs.get(id)))
            .map_or(0, |j| j.amount)
    }
    pub(super) fn validate_cargo_v10(&self, latest: u32, raw: &mut [u64; 6]) -> bool {
        self.cargo_v10
            .as_ref()
            .is_none_or(|s| self.resilience_v9.is_some() && s.valid(self, latest, raw))
    }
    pub fn offer_cargo_v10(
        &mut self,
        actor: u64,
        receiver: u64,
        resource: Resource,
        amount: u32,
    ) -> Result<u64, V3Error> {
        self.ensure_boundary()?;
        self.offer_cargo_at_v10(actor, receiver, resource, amount, self.day, None)
    }
    pub(super) fn offer_cargo_at_v10(
        &mut self,
        actor: u64,
        receiver: u64,
        resource: Resource,
        amount: u32,
        day: u32,
        remembered_destination: Option<CargoContactV10>,
    ) -> Result<u64, V3Error> {
        let book = self.cargo_v10.as_ref().ok_or(V3Error::Invalid)?;
        if book.last_offer.get(&actor).is_some_and(|d| *d >= day) {
            return Err(V3Error::Busy);
        }
        if book.jobs.len() >= LIMIT {
            return Err(V3Error::Capacity);
        }
        if actor == receiver || !allowed(resource) || !(1..=20).contains(&amount) {
            return Err(V3Error::Invalid);
        }
        if self.cargo_active_v10(actor)
            || self.migrating_v4(actor)
            || self.expedition_active_v8(actor)
            || self.barter_engaged_v10(actor)
        {
            return Err(V3Error::Busy);
        }
        let a = self.entities.get(&actor).ok_or(V3Error::Invalid)?;
        let b = self.entities.get(&receiver).ok_or(V3Error::Invalid)?;
        let source = *self.memberships.get(&actor).ok_or(V3Error::Invalid)?;
        let destination = if let Some(c) = remembered_destination {
            if c.peer != receiver {
                return Err(V3Error::Invalid);
            }
            c.settlement
        } else {
            *self.memberships.get(&receiver).ok_or(V3Error::Invalid)?
        };
        let origin = self.settlements[&source].position();
        let target = self
            .settlements
            .get(&destination)
            .ok_or(V3Error::Invalid)?
            .position();
        if source == destination
            || a.life != Life::Alive
            || a.species != SpeciesId::Human
            || b.species != SpeciesId::Human
            || self.minor_v5(actor)
            || a.position != origin
            || a.destination.is_some()
            || remembered_destination.is_none()
                && (b.life != Life::Alive || self.minor_v5(receiver) || b.position != target)
            || !(1..=32).contains(&origin.distance(target))
            || a.health < 60
            || a.fatigue > 60
            || a.hunger > 0
            || a.thirst > 0
        {
            return Err(V3Error::Invalid);
        }
        if a.inventory(resource) < amount {
            return Err(V3Error::Insufficient);
        }
        let steps = self.route(origin, target)?.len() as u32;
        let supply = steps.div_ceil(4) + 3;
        if a.inventory(Resource::Food) < supply || a.inventory(Resource::Water) < supply {
            return Err(V3Error::Insufficient);
        }
        let id = book.next;
        let gift_willing =
            mix(self.seed ^ actor.rotate_left(23) ^ receiver.rotate_left(9) ^ u64::from(day)) % 100
                < u64::from(a.mind.personality().cooperation);
        let consent = if gift_willing {
            self.offer_destination_at_v8(actor, target, day)?
        } else {
            TravelReply::RefusedPreference
        };
        let accepted = consent == TravelReply::Accepted;
        if accepted {
            self.release_worker_v4(actor);
            self.release_processing_worker_v6(actor);
            self.entities.get_mut(&actor).unwrap().inventory[resource.index()] -= amount;
            if let Some(c) = self.entities.get_mut(&actor).unwrap().cognition_v4.as_mut() {
                if let Some(plan) = &mut c.plan {
                    if plan.status == PlanStatus::Active {
                        plan.status = PlanStatus::Postponed;
                        plan.evaluated_day = day;
                        c.last_interrupted = Some(*plan);
                    }
                }
            }
        }
        let book = self.cargo_v10.as_mut().unwrap();
        book.next += 1;
        book.last_offer.insert(actor, day);
        book.jobs.insert(
            id,
            CargoV10 {
                id,
                actor,
                receiver,
                source,
                destination,
                resource,
                amount,
                posted_day: day,
                route_steps: steps,
                consent,
                autonomous: remembered_destination.is_some(),
                contact_day: remembered_destination.map(|c| c.observed_day),
                status: if accepted {
                    CargoStatusV10::Outbound
                } else {
                    CargoStatusV10::CarrierRefused
                },
                ended_day: (!accepted).then_some(day),
                end_position: (!accepted).then_some(origin),
                receiver_present: false,
            },
        );
        if accepted {
            book.active.insert(actor, id);
        }
        Ok(id)
    }
    fn finish_cargo_v10(
        &mut self,
        id: u64,
        status: CargoStatusV10,
        day: u32,
    ) -> Result<(), V3Error> {
        let j = self.cargo_v10(id).ok_or(V3Error::Invalid)?.clone();
        if j.status != CargoStatusV10::Outbound {
            return Err(V3Error::Invalid);
        }
        let pos = self.entities[&j.actor].position;
        let i = j.resource.index();
        if status == CargoStatusV10::Delivered {
            let d = self
                .settlements
                .get(&j.destination)
                .ok_or(V3Error::Invalid)?;
            if pos != d.position() {
                return Err(V3Error::Invalid);
            }
            let space = self
                .deposit_capacity_v6(j.destination)
                .saturating_sub(self.raw_storage_used_v6(j.destination))
                .saturating_sub(self.economy_storage_mass_v6(j.destination));
            if j.amount > space {
                return Err(V3Error::Capacity);
            }
            let mut raw = [0; 6];
            raw[i] = j.amount;
            let total = self.cargo_v10.as_ref().unwrap().delivered[i]
                .checked_add(u64::from(j.amount))
                .ok_or(V3Error::Overflow)?;
            self.return_raw_v6(j.destination, raw)?;
            self.cargo_v10.as_mut().unwrap().delivered[i] = total;
        } else {
            let a = self.entities.get_mut(&j.actor).unwrap();
            a.inventory[i] = a.inventory[i]
                .checked_add(j.amount)
                .ok_or(V3Error::Overflow)?;
        }
        let book = self.cargo_v10.as_mut().unwrap();
        book.active.remove(&j.actor);
        let m = book.jobs.get_mut(&id).unwrap();
        m.status = status;
        m.ended_day = Some(day);
        m.end_position = Some(pos);
        m.receiver_present = matches!(
            status,
            CargoStatusV10::Delivered
                | CargoStatusV10::ReceiverRefused
                | CargoStatusV10::DestinationFull
        );
        let a = self.entities.get_mut(&j.actor).unwrap();
        a.destination = None;
        a.route.clear();
        if status == CargoStatusV10::Delivered {
            self.reconcile_demand_delivery_v18(id, day);
        }
        Ok(())
    }
    pub fn cancel_cargo_v10(&mut self, actor: u64) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        let id = *self
            .cargo_v10
            .as_ref()
            .and_then(|b| b.active.get(&actor))
            .ok_or(V3Error::Invalid)?;
        self.finish_cargo_v10(id, CargoStatusV10::Abandoned, self.day)
    }
    pub(super) fn cargo_membership_ended_v10(&mut self, actor: u64, day: u32) {
        if let Some(id) = self
            .cargo_v10
            .as_ref()
            .and_then(|b| b.active.get(&actor))
            .copied()
        {
            let status = if self.entities[&actor].life == Life::Alive {
                CargoStatusV10::Abandoned
            } else {
                CargoStatusV10::ParticipantEnded
            };
            self.finish_cargo_v10(id, status, day)
                .expect("pre-reserved cargo restoration invariant");
        }
    }
    pub(super) fn prepare_cargo_v10(
        &mut self,
        actor: u64,
        day: u32,
        missing: Option<Resource>,
    ) -> Result<(), V3Error> {
        let Some(id) = self
            .cargo_v10
            .as_ref()
            .and_then(|s| s.active.get(&actor))
            .copied()
        else {
            return Ok(());
        };
        let j = self.cargo_v10(id).unwrap().clone();
        let a = &self.entities[&actor];
        let target = self.settlements[&j.destination].position();
        let local = weather_for(self.seed, a.position.chunk(), day);
        if day > j.posted_day.saturating_add(MAX_DAYS)
            || a.health < 45
            || a.fatigue > 85
            || a.medical.injury() >= 60
            || a.medical.illness() >= 60
            || matches!(missing, Some(Resource::Food | Resource::Water))
            || local.storm && local.exposure_damage(false) >= 4
        {
            return self.finish_cargo_v10(id, CargoStatusV10::Abandoned, day);
        }
        if a.position != target && a.destination != Some(target) {
            match self.route(a.position, target) {
                Ok(route) => {
                    let a = self.entities.get_mut(&actor).unwrap();
                    a.destination = route.back().copied();
                    a.route = route;
                }
                Err(V3Error::NoRoute) => {
                    self.finish_cargo_v10(id, CargoStatusV10::Abandoned, day)?
                }
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
    pub(super) fn cargo_after_move_v10(&mut self, actor: u64, day: u32) -> Result<bool, V3Error> {
        let Some(id) = self
            .cargo_v10
            .as_ref()
            .and_then(|s| s.active.get(&actor))
            .copied()
        else {
            return Ok(false);
        };
        let j = self.cargo_v10(id).unwrap().clone();
        let target = self.settlements[&j.destination].position();
        if day <= j.posted_day || self.entities[&actor].position != target {
            return Ok(false);
        }
        let receiver = &self.entities[&j.receiver];
        if receiver.life != Life::Alive
            || self.memberships.get(&j.receiver) != Some(&j.destination)
            || receiver.position != target
            || self.minor_v5(j.receiver)
        {
            self.finish_cargo_v10(id, CargoStatusV10::Abandoned, day)?;
            return Ok(false);
        }
        // No remote consent, or deterministic guaranteed receipt: independent
        // receiver's social disposition decides only during physical contact.
        let chance = u64::from(receiver.mind.personality().cooperation);
        let willing = receiver.health >= 40
            && mix(self.seed
                ^ j.receiver.rotate_left(17)
                ^ j.actor.rotate_left(7)
                ^ u64::from(day))
                % 100
                < chance;
        let space = self
            .deposit_capacity_v6(j.destination)
            .saturating_sub(self.raw_storage_used_v6(j.destination))
            .saturating_sub(self.economy_storage_mass_v6(j.destination));
        let status = if !willing {
            CargoStatusV10::ReceiverRefused
        } else if j.amount > space {
            CargoStatusV10::DestinationFull
        } else {
            CargoStatusV10::Delivered
        };
        self.finish_cargo_v10(id, status, day)?;
        Ok(status == CargoStatusV10::Delivered)
    }
}

impl WorldV3 {
    /// New worlds default disabled; enabling does not issue any forced proposal.
    pub fn set_cargo_autonomy_v10(&mut self, enabled: bool) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        self.cargo_v10.as_mut().ok_or(V3Error::Invalid)?.autonomy = enabled;
        Ok(())
    }
    pub fn cargo_autonomy_v10(&self) -> Option<(bool, u32)> {
        let b = self.cargo_v10.as_ref()?;
        Some((b.autonomy, b.contacts.len() as u32))
    }
    pub fn cargo_contact_v10(&self, actor: u64) -> Option<CargoContactV10> {
        self.cargo_v10.as_ref()?.contacts.get(&actor).copied()
    }
    /// Only called by actual tick's co-located social observation. No whole actor
    /// or settlement search, and no knowledge of remote stock or current presence.
    pub(super) fn remember_cargo_contact_v10(&mut self, actor: u64, peer: u64, day: u32) {
        let Some(book) = &self.cargo_v10 else {
            return;
        };
        if !book.autonomy
            || (book.contacts.len() >= CONTACT_LIMIT && !book.contacts.contains_key(&actor))
        {
            return;
        }
        let (Some(&source), Some(&destination)) =
            (self.memberships.get(&actor), self.memberships.get(&peer))
        else {
            return;
        };
        let (a, b) = (&self.entities[&actor], &self.entities[&peer]);
        if source == destination
            || a.position != b.position
            || a.position != self.settlements[&destination].position()
            || a.species != SpeciesId::Human
            || b.species != SpeciesId::Human
            || self.minor_v5(actor)
            || self.minor_v5(peer)
            || !a
                .cognition_v4
                .as_ref()
                .is_some_and(|c| c.known_settlements.contains(&destination))
        {
            return;
        }
        self.cargo_v10.as_mut().unwrap().contacts.insert(
            actor,
            CargoContactV10 {
                peer,
                settlement: destination,
                observed_day: day,
            },
        );
    }
    /// At most one remembered recipient checked per due actor. Material already
    /// owned, actual origin position, ordinary survival/consent still required.
    pub(super) fn consider_cargo_v10(&mut self, actor: u64, day: u32) {
        let Some(book) = &self.cargo_v10 else {
            return;
        };
        if !book.autonomy
            || book.jobs.len() >= LIMIT
            || !(u64::from(day) + actor).is_multiple_of(u64::from(AUTO_PERIOD))
            || book
                .last_offer
                .get(&actor)
                .is_some_and(|d| day < d.saturating_add(AUTO_PERIOD))
            || self.cargo_active_v10(actor)
            || self.migrating_v4(actor)
            || self.expedition_active_v8(actor)
            || self.barter_engaged_v10(actor)
        {
            return;
        }
        let Some(contact) = book.contacts.get(&actor).copied() else {
            return;
        };
        if day.saturating_sub(contact.observed_day) > CONTACT_MAX_AGE {
            return;
        }
        let Some(&source) = self.memberships.get(&actor) else {
            return;
        };
        let a = &self.entities[&actor];
        if source == contact.settlement
            || a.position != self.settlements[&source].position()
            || a.destination.is_some()
            || self.minor_v5(actor)
            || a.health < 60
            || a.hunger > 0
            || a.thirst > 0
            || a.fatigue > 60
        {
            return;
        }
        let Some(c) = a.cognition_v4.as_ref() else {
            return;
        };
        if !c.known_settlements.contains(&contact.settlement)
            || !c.relationships.iter().any(|r| {
                r.peer == contact.peer && r.trust >= 35 && r.familiarity > 0 && !r.death_known
            })
        {
            return;
        }
        let Some(resource) = [Resource::Wood, Resource::Stone, Resource::Fiber]
            .into_iter()
            .filter(|r| a.inventory(*r) >= 8)
            .max_by_key(|r| (a.inventory(*r), std::cmp::Reverse(r.index())))
        else {
            return;
        };
        let _ = self.offer_cargo_at_v10(actor, contact.peer, resource, 4, day, Some(contact));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture(seed: u64) -> Option<(WorldV3, u64, u64, u64)> {
        let mut w = WorldV3::synthetic_region_v10(seed, 1).ok()?;
        let source = w.establish_settlement(1, "Source").ok()?;
        let receiver = w
            .spawn_synthetic(SpeciesId::Human, 30, Position { x: 1, y: 0 })
            .ok()?;
        let dest = w.establish_settlement(receiver, "Destination").ok()?;
        for (r, n) in [
            (Resource::Wood, 8),
            (Resource::Food, 8),
            (Resource::Water, 8),
        ] {
            w.gather(1, r, n).ok()?;
        }
        for r in [Resource::Food, Resource::Water] {
            w.gather(receiver, r, 8).ok()?;
        }
        Some((w, source, dest, receiver))
    }
    fn accepted_fixture() -> (WorldV3, u64, u64, u64) {
        for seed in 1..128 {
            let Some((mut w, source, dest, receiver)) = fixture(seed) else {
                continue;
            };
            let Ok(job) = w.offer_cargo_v10(1, receiver, Resource::Wood, 8) else {
                continue;
            };
            if w.cargo_v10(job).unwrap().status == CargoStatusV10::Outbound {
                return (w, source, dest, job);
            }
        }
        panic!("no consenting carrier fixture");
    }
    #[test]
    fn physical_owned_cargo_delivers_only_after_independent_local_receipt() {
        let mut success = None;
        let mut refusal = None;
        for seed in 1..256 {
            let Some((mut w, source, dest, receiver)) = fixture(seed) else {
                continue;
            };
            let Ok(job) = w.offer_cargo_v10(1, receiver, Resource::Wood, 8) else {
                continue;
            };
            if w.cargo_v10(job).unwrap().status != CargoStatusV10::Outbound {
                continue;
            }
            assert_eq!(
                w.entity(1).unwrap().position(),
                w.settlement(source).unwrap().position()
            );
            assert_eq!(w.entity(1).unwrap().inventory(Resource::Wood), 0);
            assert_eq!(w.settlement(dest).unwrap().stock(Resource::Wood), 0);
            assert_eq!(w.cargo_mass_v10(1), 8);
            assert!(w.valid());
            let mut resume = WorldV3::from_json(&w.to_json().unwrap()).unwrap();
            w.advance(1, u32::MAX).unwrap();
            resume.advance(1, 1).unwrap();
            resume.advance(0, u32::MAX).unwrap();
            assert_eq!(w.hash().unwrap(), resume.hash().unwrap());
            let j = w.cargo_v10(job).unwrap();
            match j.status {
                CargoStatusV10::Delivered => {
                    assert!(
                        j.receiver_present
                            && j.ended_day == Some(1)
                            && j.end_position == Some(w.settlement(dest).unwrap().position())
                    );
                    assert_eq!(w.settlement(dest).unwrap().stock(Resource::Wood), 8);
                    assert_eq!(w.entity(1).unwrap().inventory(Resource::Wood), 0);
                    assert_eq!(w.cargo_delivered_v10().unwrap()[Resource::Wood.index()], 8);
                    assert_eq!(w.cargo_mass_v10(1), 0);
                    assert!(w.valid());
                    success = Some(seed);
                }
                CargoStatusV10::ReceiverRefused => {
                    assert!(j.receiver_present);
                    assert_eq!(w.settlement(dest).unwrap().stock(Resource::Wood), 0);
                    assert_eq!(w.entity(1).unwrap().inventory(Resource::Wood), 8);
                    assert_eq!(w.cargo_mass_v10(1), 0);
                    assert!(w.valid());
                    refusal = Some(seed);
                }
                _ => {}
            }
            if success.is_some() && refusal.is_some() {
                break;
            }
        }
        assert!(success.is_some(), "no actual successful receipt");
        assert!(refusal.is_some(), "no independent receiver refusal");
    }
    #[test]
    fn cargo_cancellation_and_retirement_restore_owned_goods_at_actual_position() {
        let (mut w, source, dest, job) = accepted_fixture();
        assert_eq!(w.cargo_mass_v10(1), 8);
        assert_eq!(w.inventory_space_v6(1), 76);
        assert_eq!(
            w.request_destination(1, Position { x: 2, y: 0 }),
            Err(V3Error::Busy)
        );
        let mut retired = w.clone();
        let pos = retired.entity(1).unwrap().position();
        retired.retire_synthetic(1).unwrap();
        assert_eq!(
            retired.cargo_v10(job).unwrap().status,
            CargoStatusV10::ParticipantEnded
        );
        assert_eq!(retired.cargo_v10(job).unwrap().end_position, Some(pos));
        assert_eq!(retired.entity(1).unwrap().inventory(Resource::Wood), 8);
        assert_eq!(retired.settlement(source).unwrap().stock(Resource::Wood), 0);
        assert_eq!(retired.settlement(dest).unwrap().stock(Resource::Wood), 0);
        assert_eq!(retired.cargo_mass_v10(1), 0);
        assert!(retired.valid());
        let pos = w.entity(1).unwrap().position();
        w.cancel_cargo_v10(1).unwrap();
        assert_eq!(w.cargo_v10(job).unwrap().status, CargoStatusV10::Abandoned);
        assert_eq!(w.entity(1).unwrap().position(), pos);
        assert_eq!(w.entity(1).unwrap().inventory(Resource::Wood), 8);
        assert_eq!(w.inventory_space_v6(1), 76);
        assert!(w.valid());
        assert_eq!(
            w.hash().unwrap(),
            WorldV3::from_json(&w.to_json().unwrap())
                .unwrap()
                .hash()
                .unwrap()
        );
    }
    #[test]
    fn cargo_forged_reservation_or_delivery_history_is_rejected() {
        let (mut w, _, _, job) = accepted_fixture();
        w.cargo_v10
            .as_mut()
            .unwrap()
            .jobs
            .get_mut(&job)
            .unwrap()
            .amount += 1;
        assert!(!w.valid());
        assert!(WorldV3::from_json(&w.to_json().unwrap()).is_err());
        let (mut w, _, _, _) = accepted_fixture();
        w.cargo_v10.as_mut().unwrap().delivered[Resource::Wood.index()] += 1;
        assert!(!w.valid());
    }
    #[test]
    fn cargo_moves_over_multiple_days_and_cancel_restores_only_at_remote_location() {
        for seed in 1..256 {
            let mut w = WorldV3::synthetic_region_v10(seed, 1).unwrap();
            let source = w.establish_settlement(1, "Home").unwrap();
            let target = Position { x: 16, y: 0 };
            let Ok(peer) = w.spawn_synthetic(SpeciesId::Human, 30, target) else {
                continue;
            };
            let dest = w.establish_settlement(peer, "Remote").unwrap();
            let mut ok = true;
            for (r, n) in [
                (Resource::Wood, 8),
                (Resource::Food, 12),
                (Resource::Water, 12),
            ] {
                if w.gather(1, r, n).is_err() {
                    ok = false;
                    break;
                }
            }
            if !ok {
                continue;
            }
            let Ok(job) = w.offer_cargo_v10(1, peer, Resource::Wood, 8) else {
                continue;
            };
            if w.cargo_v10(job).unwrap().status != CargoStatusV10::Outbound {
                continue;
            }
            w.advance(1, u32::MAX).unwrap();
            let pos = w.entity(1).unwrap().position();
            if w.cargo_v10(job).unwrap().status != CargoStatusV10::Outbound
                || pos == Position::ORIGIN
            {
                continue;
            }
            assert_ne!(pos, target);
            assert!(pos.distance(Position::ORIGIN) < 16);
            assert_eq!(w.settlement(dest).unwrap().stock(Resource::Wood), 0);
            assert_eq!(w.entity(1).unwrap().inventory(Resource::Wood), 0);
            assert_eq!(w.cargo_mass_v10(1), 8);
            let mut restored = WorldV3::from_json(&w.to_json().unwrap()).unwrap();
            restored.cancel_cargo_v10(1).unwrap();
            assert_eq!(restored.entity(1).unwrap().position(), pos);
            assert_eq!(restored.entity(1).unwrap().inventory(Resource::Wood), 8);
            assert_eq!(
                restored.settlement(source).unwrap().stock(Resource::Wood),
                0
            );
            assert_eq!(restored.settlement(dest).unwrap().stock(Resource::Wood), 0);
            assert!(restored.valid());
            return;
        }
        panic!("no actual multi-day cargo fixture");
    }
    #[test]
    fn destination_capacity_failure_is_not_misreported_as_receiver_refusal() {
        for seed in 1..256 {
            let Some((mut w, _, dest, peer)) = fixture(seed) else {
                continue;
            };
            let mut ok = true;
            for n in [80, 20] {
                if w.gather(peer, Resource::Stone, n).is_err()
                    || w.deposit(peer, dest, Resource::Stone, n).is_err()
                {
                    ok = false;
                    break;
                }
            }
            if !ok {
                continue;
            }
            let Ok(job) = w.offer_cargo_v10(1, peer, Resource::Wood, 8) else {
                continue;
            };
            if w.cargo_v10(job).unwrap().status != CargoStatusV10::Outbound {
                continue;
            }
            w.advance(1, u32::MAX).unwrap();
            if w.cargo_v10(job).unwrap().status != CargoStatusV10::DestinationFull {
                continue;
            }
            assert!(w.cargo_v10(job).unwrap().receiver_present);
            assert_eq!(w.entity(1).unwrap().inventory(Resource::Wood), 8);
            assert_eq!(w.settlement(dest).unwrap().stock(Resource::Wood), 0);
            assert_eq!(w.settlement(dest).unwrap().stock(Resource::Stone), 100);
            assert_eq!(w.cargo_delivered_v10().unwrap()[Resource::Wood.index()], 0);
            assert!(w.valid());
            return;
        }
        panic!("no actual capacity failure fixture with a willing receiver");
    }
}

#[cfg(test)]
mod autonomy_tests {
    use super::*;
    fn fill(w: &mut WorldV3, id: u64) {
        for r in [Resource::Food, Resource::Water] {
            if w.entity(id)
                .is_some_and(|a| a.life() == Life::Alive && a.inventory(r) < 10)
            {
                let _ = w.gather(id, r, 8);
            }
        }
    }
    #[test]
    fn actual_social_visit_enables_bounded_autonomous_gift_without_manual_offer() {
        for seed in 1..256 {
            let mut w = WorldV3::synthetic_region_v10(seed, 1).unwrap();
            let source = w.establish_settlement(1, "Home").unwrap();
            let target = Position { x: 1, y: 0 };
            let Ok(peer) = w.spawn_synthetic(SpeciesId::Human, 30, target) else {
                continue;
            };
            let dest = w.establish_settlement(peer, "Neighbor").unwrap();
            assert_eq!(w.cargo_autonomy_v10(), Some((false, 0)));
            w.set_cargo_autonomy_v10(true).unwrap();
            fill(&mut w, 1);
            fill(&mut w, peer);
            if w.gather(1, Resource::Wood, 12).is_err() {
                continue;
            }
            // Actual visits and physical social events, not injected social links.
            // The source is strategically routed there and back solely to set up
            // a real acquaintance in this fixture; no cargo offer is called.
            for _ in 0..5 {
                if w.entity(1).unwrap().life() != Life::Alive
                    || w.entity(peer).unwrap().life() != Life::Alive
                {
                    break;
                }
                if w.cargo_contact_v10(1)
                    .is_some_and(|c| c.peer == peer && c.settlement == dest)
                {
                    break;
                }
                let _ = w.request_destination(1, target);
                let _ = w.request_destination(peer, target);
                fill(&mut w, 1);
                fill(&mut w, peer);
                w.advance(1, u32::MAX).unwrap();
            }
            let Some(contact) = w.cargo_contact_v10(1) else {
                continue;
            };
            if contact.peer != peer || contact.settlement != dest {
                continue;
            }
            assert!(contact.observed_day > 0);
            assert!(w
                .entity(1)
                .unwrap()
                .cognition_v4()
                .unwrap()
                .relationships
                .iter()
                .any(|r| r.peer == peer && r.familiarity > 0));
            for _ in 0..29 {
                if w.entity(1).unwrap().life() != Life::Alive
                    || w.entity(peer).unwrap().life() != Life::Alive
                {
                    break;
                }
                if !w.cargo_active_v10(1) {
                    let _ = w.request_destination(1, Position::ORIGIN);
                }
                if !w.cargo_active_v10(peer) {
                    let _ = w.request_destination(peer, target);
                }
                fill(&mut w, 1);
                fill(&mut w, peer);
                if !w.cargo_active_v10(1)
                    && w.entity(1).unwrap().position() == Position::ORIGIN
                    && w.entity(1).unwrap().inventory(Resource::Wood) < 8
                {
                    let _ = w.gather(1, Resource::Wood, 8);
                }
                let mut replay = WorldV3::from_json(&w.to_json().unwrap()).unwrap();
                w.advance(1, u32::MAX).unwrap();
                replay.advance(1, 1).unwrap();
                replay.advance(0, u32::MAX).unwrap();
                assert_eq!(w.hash().unwrap(), replay.hash().unwrap());
                let j = w.cargos_v10().find(|j| {
                    j.actor == 1
                        && j.source == source
                        && j.destination == dest
                        && j.autonomous
                        && j.status == CargoStatusV10::Delivered
                });
                if let Some(j) = j {
                    assert_eq!(j.receiver, peer);
                    assert!(j
                        .contact_day
                        .is_some_and(|day| day > 0 && day <= j.posted_day));
                    assert!(
                        j.receiver_present && j.ended_day.is_some_and(|day| day > j.posted_day)
                    );
                    assert_eq!(j.amount, 4);
                    assert_eq!(j.resource, Resource::Wood);
                    assert!(w.settlement(dest).unwrap().stock(Resource::Wood) >= 4);
                    assert!(w.valid());
                    return;
                }
            }
        }
        panic!("no genuine autonomous gift following actual foreign settlement visit");
    }
    #[test]
    fn no_remote_contact_when_disabled_and_same_day_proposals_do_not_fill_history() {
        for seed in 1..128 {
            let mut w = WorldV3::synthetic_region_v10(seed, 1).unwrap();
            let _ = w.establish_settlement(1, "Home").unwrap();
            let Ok(peer) = w.spawn_synthetic(SpeciesId::Human, 30, Position { x: 1, y: 0 }) else {
                continue;
            };
            let _ = w.establish_settlement(peer, "Neighbor").unwrap();
            fill(&mut w, 1);
            fill(&mut w, peer);
            if w.gather(1, Resource::Wood, 8).is_err() {
                continue;
            }
            assert_eq!(w.cargo_autonomy_v10(), Some((false, 0)));
            let Ok(job) = w.offer_cargo_v10(1, peer, Resource::Wood, 4) else {
                continue;
            };
            assert!(!w.cargo_v10(job).unwrap().autonomous);
            if w.cargo_active_v10(1) {
                w.cancel_cargo_v10(1).unwrap();
            }
            assert_eq!(
                w.offer_cargo_v10(1, peer, Resource::Wood, 4),
                Err(V3Error::Busy)
            );
            assert_eq!(w.cargos_v10().count(), 1);
            assert_eq!(w.cargo_autonomy_v10(), Some((false, 0)));
            assert!(w.valid());
            return;
        }
        panic!("no real proposal fixture");
    }
    // Insert in cargo_v10.rs autonomy_tests (uses existing real fill helper).
    fn pending_demand_v18(seed: u64, required: u32) -> Option<(WorldV3, u64, u64, u64, u64)> {
        let mut w = WorldV3::synthetic_region_v18(seed, 1).ok()?;
        let source = w.establish_settlement(1, "Home").ok()?;
        let target = Position { x: 1, y: 0 };
        let peer = w.spawn_synthetic(SpeciesId::Human, 30, target).ok()?;
        let dest = w.establish_settlement(peer, "Neighbor").ok()?;
        let task = w
            .post_supply_v4(peer, dest, Resource::Wood, required, 100)
            .ok()?;
        w.set_demand_cargo_v18(true).ok()?;
        assert!(
            w.task_demand_v18(1).is_none(),
            "remote task alone is not known"
        );
        assert_eq!(w.cargo_autonomy_v10(), Some((false, 0)));
        fill(&mut w, 1);
        fill(&mut w, peer);
        w.gather(1, Resource::Wood, 12).ok()?;
        // Larger owned Stone surplus must not replace the observed Wood need.
        w.gather(1, Resource::Stone, 20).ok()?;
        for _ in 0..5 {
            if w.entity(1)?.life() != Life::Alive || w.entity(peer)?.life() != Life::Alive {
                return None;
            }
            if w.task_demand_v18(1).is_some() {
                break;
            }
            // Controlled real travel via the existing accepted-route primitive,
            // not injected acquaintance or remote knowledge.
            let _ = w.request_destination(1, target);
            let _ = w.request_destination(peer, target);
            fill(&mut w, 1);
            fill(&mut w, peer);
            w.advance(1, u32::MAX).ok()?;
        }
        let d = w.task_demand_v18(1)?;
        if d.peer != peer || d.destination != dest || d.task != task || d.resource != Resource::Wood
        {
            return None;
        }
        assert!(d.observed_day > 0);
        for _ in 0..29 {
            if w.entity(1)?.life() != Life::Alive || w.entity(peer)?.life() != Life::Alive {
                return None;
            }
            if !w.cargo_active_v10(1) {
                let _ = w.request_destination(1, Position::ORIGIN);
            }
            if !w.cargo_active_v10(peer) {
                let _ = w.request_destination(peer, target);
            }
            fill(&mut w, 1);
            fill(&mut w, peer);
            if !w.cargo_active_v10(1)
                && w.entity(1)?.position() == Position::ORIGIN
                && w.entity(1)?.inventory(Resource::Wood) < 8
            {
                let _ = w.gather(1, Resource::Wood, 8);
            }
            // Same-posted-day delivery is prohibited by original v10; a
            // genuine new outbound reservation persists at this day boundary.
            w.advance(1, u32::MAX).ok()?;
            let pending = w
                .cargos_v10()
                .find(|j| {
                    j.actor == 1
                        && j.source == source
                        && j.destination == dest
                        && j.status == CargoStatusV10::Outbound
                        && w.demand_cargo_link_v18(j.id).is_some()
                })
                .map(|j| j.id);
            if let Some(job) = pending {
                return Some((w, source, dest, task, job));
            }
        }
        None
    }
    fn finish_demand_v18(w: &mut WorldV3, job: u64) -> Option<CargoStatusV10> {
        for _ in 0..32 {
            let j = w.cargo_v10(job)?;
            if j.status != CargoStatusV10::Outbound {
                return Some(j.status);
            }
            w.advance(1, u32::MAX).ok()?;
        }
        Some(w.cargo_v10(job)?.status)
    }
    fn delivering_demand_v18(required: u32, complete: bool) -> (WorldV3, u64, u64, u64, u64) {
        for seed in 1..=256 {
            let Some((w, source, dest, task, job)) = pending_demand_v18(seed, required) else {
                continue;
            };
            if w.task_v4(task).unwrap().state != TaskStateV4::Open {
                continue;
            }
            let j = w.cargo_v10(job).unwrap();
            if !complete
                && w.entity(j.receiver).unwrap().position()
                    != w.settlement(dest).unwrap().position()
            {
                continue;
            }
            let mut probe = w.clone();
            if finish_demand_v18(&mut probe, job) != Some(CargoStatusV10::Delivered) {
                continue;
            }
            let link = probe.demand_cargo_link_v18(job).unwrap();
            if link.credited == 0
                || complete && probe.task_v4(task).unwrap().state != TaskStateV4::Completed
            {
                continue;
            }
            if !complete {
                let mut canceled = w.clone();
                if canceled.cancel_supply_v4(j.receiver, task).is_err() {
                    continue;
                }
                canceled.set_demand_cargo_v18(false).unwrap();
                if finish_demand_v18(&mut canceled, job) != Some(CargoStatusV10::Delivered) {
                    continue;
                }
            }
            return (w, source, dest, task, job);
        }
        panic!("no real delivering observed demand fixture");
    }
    #[test]
    fn demand_cargo_v18_actual_observed_supply_delivery_and_completion() {
        let (mut w, source, dest, task, job) = delivering_demand_v18(4, true);
        let d = w.demand_cargo_link_v18(job).unwrap().demand;
        let j = w.cargo_v10(job).unwrap().clone();
        assert_eq!(d.source, source);
        assert_eq!(d.destination, dest);
        assert_eq!(d.task, task);
        assert_eq!(j.resource, Resource::Wood);
        assert_eq!(j.amount, d.remaining.min(4));
        assert!(j.autonomous && j.posted_day > d.observed_day);
        assert_eq!(w.demand_cargo_link_v18(job).unwrap().credited, 0);
        assert!(w.demand_cargo_link_v18(job).unwrap().credited_day.is_none());
        let before_progress = w.task_v4(task).unwrap().progress;
        let before_stock = w.settlement(dest).unwrap().stock(Resource::Wood);
        let before_delivery = w.cargo_delivered_v10().unwrap()[Resource::Wood.index()];
        let start = w.day;
        let initial = w.clone();
        struct Temp(std::path::PathBuf);
        impl Drop for Temp {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let dir = Temp(
            std::env::temp_dir().join(format!("originai-demand-checkpoint-{}", std::process::id())),
        );
        std::fs::create_dir(&dir.0).unwrap();
        initial.save_checkpoint_v18(&dir.0).unwrap();
        assert_eq!(
            finish_demand_v18(&mut w, job),
            Some(CargoStatusV10::Delivered)
        );
        let actual = w.demand_cargo_link_v18(job).unwrap();
        assert!(actual.credited > 0 && actual.credited <= j.amount);
        assert_eq!(actual.credited_day, w.cargo_v10(job).unwrap().ended_day);
        let t = w.task_v4(task).unwrap();
        assert_eq!(t.state, TaskStateV4::Completed);
        assert_eq!(t.progress, t.required);
        assert!(t.workers.is_empty());
        assert!(t.progress >= before_progress + actual.credited);
        assert!(w
            .entities()
            .all(|e| w.worker_v4(e.id()).is_none_or(|l| l.task != task)));
        assert!(w.settlement(dest).unwrap().stock(Resource::Wood) >= before_stock + j.amount);
        assert_eq!(
            w.cargo_delivered_v10().unwrap()[Resource::Wood.index()],
            before_delivery + u64::from(j.amount)
        );
        let save = w.save_checkpoint_v18(&dir.0).unwrap();
        assert_eq!(
            WorldV3::load_checkpoint_v18(&dir.0)
                .unwrap()
                .0
                .hash()
                .unwrap(),
            w.hash().unwrap()
        );
        let slots = ["checkpoint-a.oai19d", "checkpoint-b.oai19d"];
        std::fs::write(dir.0.join(slots[save.slot as usize]), b"damaged").unwrap();
        let (prior, report) = WorldV3::load_checkpoint_v18(&dir.0).unwrap();
        assert!(report.invalid_peer);
        assert_eq!(prior.hash().unwrap(), initial.hash().unwrap());
        assert_eq!(
            prior.cargo_v10(job).unwrap().status,
            CargoStatusV10::Outbound
        );
        assert_eq!(prior.demand_cargo_link_v18(job).unwrap().credited, 0);
        let mut split = WorldV3::from_compact_v18(&initial.to_compact_v18().unwrap()).unwrap();
        let mut p = split.advance(w.day - start, 1).unwrap();
        while p.pending_days > 0 {
            split = WorldV3::from_compact_v18(&split.to_compact_v18().unwrap()).unwrap();
            p = split.advance(0, 7).unwrap();
        }
        assert_eq!(w.hash().unwrap(), split.hash().unwrap());
        let mut forged = w.clone();
        forged
            .demand_cargo_v18
            .as_mut()
            .unwrap()
            .links
            .get_mut(&job)
            .unwrap()
            .credited = j.amount + 1;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
        let mut forged = w.clone();
        forged
            .demand_cargo_v18
            .as_mut()
            .unwrap()
            .links
            .get_mut(&job)
            .unwrap()
            .demand
            .task = 999999;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
    }
    #[test]
    fn demand_cargo_v18_canceled_task_and_canceled_cargo_do_not_credit() {
        let (mut w, _, dest, task, job) = delivering_demand_v18(20, false);
        let j = w.cargo_v10(job).unwrap().clone();
        let mut canceled = w.clone();
        let owned = canceled.entity(j.actor).unwrap().inventory(j.resource);
        canceled.cancel_cargo_v10(j.actor).unwrap();
        assert_eq!(
            canceled.entity(j.actor).unwrap().inventory(j.resource),
            owned + j.amount
        );
        assert_eq!(
            canceled.cargo_v10(job).unwrap().status,
            CargoStatusV10::Abandoned
        );
        assert_eq!(canceled.demand_cargo_link_v18(job).unwrap().credited, 0);
        assert!(canceled
            .demand_cargo_link_v18(job)
            .unwrap()
            .credited_day
            .is_none());
        assert!(canceled.valid());
        // Receiver remains actual destination member; cancel only its own task.
        assert_eq!(
            w.entity(j.receiver).unwrap().position(),
            w.settlement(dest).unwrap().position()
        );
        w.cancel_supply_v4(j.receiver, task).unwrap();
        let progress = w.task_v4(task).unwrap().progress;
        let before = w.settlement(dest).unwrap().stock(j.resource);
        w.set_demand_cargo_v18(false).unwrap();
        assert_eq!(
            finish_demand_v18(&mut w, job),
            Some(CargoStatusV10::Delivered)
        );
        let l = w.demand_cargo_link_v18(job).unwrap();
        assert_eq!(l.credited, 0);
        assert!(l.credited_day.is_some());
        assert_eq!(w.task_v4(task).unwrap().state, TaskStateV4::Cancelled);
        assert_eq!(w.task_v4(task).unwrap().progress, progress);
        assert!(w.settlement(dest).unwrap().stock(j.resource) >= before + j.amount);
        assert!(w.valid());
    }
    #[test]
    fn demand_cargo_v18_actual_full_or_refused_does_not_credit_and_old_domain() {
        let mut refused = false;
        let mut full = false;
        for seed in 1..=256 {
            let Some((mut w, _, dest, task, job)) = pending_demand_v18(seed, 20) else {
                continue;
            };
            let j = w.cargo_v10(job).unwrap().clone();
            let prior = w.cargo_delivered_v10().unwrap()[Resource::Wood.index()];
            let mut ordinary = w.clone();
            if finish_demand_v18(&mut ordinary, job) == Some(CargoStatusV10::ReceiverRefused) {
                assert_eq!(ordinary.demand_cargo_link_v18(job).unwrap().credited, 0);
                assert!(ordinary
                    .demand_cargo_link_v18(job)
                    .unwrap()
                    .credited_day
                    .is_none());
                assert_eq!(
                    ordinary.cargo_delivered_v10().unwrap()[Resource::Wood.index()],
                    prior
                );
                refused = true;
            }
            if !full
                && w.entity(j.receiver).unwrap().position()
                    == w.settlement(dest).unwrap().position()
            {
                // Fill actual free storage using normal owned gathering/deposit.
                let s = w.settlement(dest).unwrap();
                let used = [
                    Resource::Food,
                    Resource::Water,
                    Resource::Wood,
                    Resource::Stone,
                    Resource::Fiber,
                    Resource::Medicine,
                ]
                .into_iter()
                .map(|r| s.stock(r))
                .sum::<u32>();
                let mut left = s.capacity() - used;
                let mut ok = true;
                while left > 0 {
                    let n = left.min(8);
                    if w.gather(j.receiver, Resource::Stone, n)
                        .and_then(|_| w.deposit(j.receiver, dest, Resource::Stone, n))
                        .is_err()
                    {
                        ok = false;
                        break;
                    }
                    left -= n;
                }
                if ok && finish_demand_v18(&mut w, job) == Some(CargoStatusV10::DestinationFull) {
                    assert_eq!(w.demand_cargo_link_v18(job).unwrap().credited, 0);
                    assert!(w.demand_cargo_link_v18(job).unwrap().credited_day.is_none());
                    assert_eq!(
                        w.cargo_delivered_v10().unwrap()[Resource::Wood.index()],
                        prior
                    );
                    assert_eq!(
                        w.task_v4(task).unwrap().kind,
                        TaskKindV4::Supply(Resource::Wood)
                    );
                    assert!(w.valid());
                    full = true;
                }
            }
            if refused && full {
                break;
            }
        }
        assert!(
            refused && full,
            "actual independent refusal and full destination fixtures"
        );
        let mut old = WorldV3::synthetic_region_v17(7, 1).unwrap();
        old.advance(2, u32::MAX).unwrap();
        let raw = old.to_compact_v17().unwrap();
        let hash = old.hash().unwrap();
        let (mut x, receipt) = migrate_to_v18(&raw).unwrap();
        assert_eq!(receipt.source_hash, hash);
        assert_eq!(old.to_compact_v17().unwrap(), raw);
        assert_eq!(
            WorldV3::from_compact_v17(&raw).unwrap().hash().unwrap(),
            hash
        );
        assert!(WorldV3::from_compact_v17(&x.to_compact_v18().unwrap()).is_err());
        assert!(!x.demand_cargo_summary_v18().unwrap().enabled);
        x.advance(2, 1).unwrap();
        assert_eq!(x.set_demand_cargo_v18(true), Err(V3Error::Busy));
    }
}
