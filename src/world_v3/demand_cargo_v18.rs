//! Optional demand-aware personal gift cargo, integrated with existing task
//! progress and original v10 ownership/route/receipt. No remote omniscience.
use super::*;
const CONTACT_LIMIT: usize = 20_000;
const LINK_LIMIT: usize = 20_000;
const CONTACT_MAX_AGE: u32 = 60;
const PERIOD: u64 = 7;
fn allowed(r: Resource) -> bool {
    matches!(r, Resource::Wood | Resource::Stone | Resource::Fiber)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskDemandV18 {
    pub observer: u64,
    pub peer: u64,
    pub source: u64,
    pub destination: u64,
    pub task: u64,
    pub resource: Resource,
    pub remaining: u32,
    pub priority: u8,
    pub observed_day: u32,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DemandCargoLinkV18 {
    pub cargo: u64,
    pub demand: TaskDemandV18,
    pub credited: u32,
    pub credited_day: Option<u32>,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DemandCargoV18 {
    started_day: u32,
    enabled: bool,
    pub(super) contacts: BTreeMap<u64, TaskDemandV18>,
    pub(super) links: BTreeMap<u64, DemandCargoLinkV18>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DemandCargoSummaryV18 {
    pub enabled: bool,
    pub contacts: u32,
    pub offers: u32,
    pub pending: u32,
    pub delivered: u32,
    pub credited: [u64; 6],
    pub closed_without_delivery: u32,
}
impl WorldV3 {
    pub fn enable_v18(&mut self) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.pending_days != 0 {
            return Err(V3Error::Busy);
        }
        if self.demand_cargo_v18.is_some() {
            return Ok(());
        }
        if self.spatial_version() != 17 {
            return Err(V3Error::Invalid);
        }
        self.demand_cargo_v18 = Some(DemandCargoV18 {
            started_day: self.day,
            enabled: false,
            contacts: BTreeMap::new(),
            links: BTreeMap::new(),
        });
        Ok(())
    }
    pub fn canonical_v18(seed: u64) -> Self {
        let mut w = Self::canonical_v17(seed);
        w.enable_v18().expect("arrival");
        w
    }
    pub fn synthetic_region_v18(seed: u64, count: usize) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_v17(seed, count)?;
        w.enable_v18()?;
        Ok(w)
    }
    pub fn synthetic_region_with_record_limit_v18(
        seed: u64,
        count: usize,
        limit: u32,
    ) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_with_record_limit_v17(seed, count, limit)?;
        w.enable_v18()?;
        Ok(w)
    }
    pub fn set_demand_cargo_v18(&mut self, enabled: bool) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.pending_days != 0 {
            return Err(V3Error::Busy);
        }
        self.demand_cargo_v18
            .as_mut()
            .ok_or(V3Error::Invalid)?
            .enabled = enabled;
        Ok(())
    }
    pub fn task_demand_v18(&self, actor: u64) -> Option<TaskDemandV18> {
        self.demand_cargo_v18
            .as_ref()?
            .contacts
            .get(&actor)
            .copied()
    }
    pub fn demand_cargo_link_v18(&self, cargo: u64) -> Option<&DemandCargoLinkV18> {
        self.demand_cargo_v18.as_ref()?.links.get(&cargo)
    }
    pub fn demand_cargo_summary_v18(&self) -> Option<DemandCargoSummaryV18> {
        let b = self.demand_cargo_v18.as_ref()?;
        let mut s = DemandCargoSummaryV18 {
            enabled: b.enabled,
            contacts: b.contacts.len() as u32,
            offers: b.links.len() as u32,
            pending: 0,
            delivered: 0,
            credited: [0; 6],
            closed_without_delivery: 0,
        };
        for l in b.links.values() {
            match self.cargo_v10(l.cargo).expect("validated link").status {
                CargoStatusV10::Outbound => s.pending += 1,
                CargoStatusV10::Delivered => s.delivered += 1,
                _ => s.closed_without_delivery += 1,
            }
            s.credited[l.demand.resource.index()] += u64::from(l.credited);
        }
        Some(s)
    }
    /// Actual cognition's co-located peer encounter. This reads only the
    /// destination's bounded local open-task list, not a global market.
    pub(super) fn remember_task_demand_v18(&mut self, actor: u64, peer: u64, day: u32) {
        let Some(b) = self.demand_cargo_v18.as_ref() else {
            return;
        };
        if !b.enabled || (!b.contacts.contains_key(&actor) && b.contacts.len() >= CONTACT_LIMIT) {
            return;
        }
        let (Some(&source), Some(&destination)) =
            (self.memberships.get(&actor), self.memberships.get(&peer))
        else {
            return;
        };
        let (a, p) = (&self.entities[&actor], &self.entities[&peer]);
        if actor == peer
            || source == destination
            || a.life != Life::Alive
            || p.life != Life::Alive
            || a.species != SpeciesId::Human
            || p.species != SpeciesId::Human
            || self.minor_v5(actor)
            || self.minor_v5(peer)
            || a.position != p.position
            || a.position != self.settlements[&destination].position()
            || !a
                .cognition_v4
                .as_ref()
                .is_some_and(|c| c.known_settlements.contains(&destination))
        {
            return;
        }
        let need = self.observed_supply_task_v18(destination).map(|t| {
            let TaskKindV4::Supply(resource) = t.kind else {
                unreachable!("supply only");
            };
            TaskDemandV18 {
                observer: actor,
                peer,
                source,
                destination,
                task: t.id,
                resource,
                remaining: t.required - t.progress,
                priority: t.priority,
                observed_day: day,
            }
        });
        let b = self.demand_cargo_v18.as_mut().expect("enabled");
        if let Some(d) = need {
            b.contacts.insert(actor, d);
        } else if b
            .contacts
            .get(&actor)
            .is_some_and(|d| d.destination == destination)
        {
            b.contacts.remove(&actor);
        }
    }
    /// Proposal uses only the actor's observed demand; current remote task,
    /// stock and recipient availability are deliberately not inspected here.
    pub(super) fn consider_demand_cargo_v18(
        &mut self,
        actor: u64,
        day: u32,
    ) -> Result<(), V3Error> {
        let Some(b) = self.demand_cargo_v18.as_ref() else {
            return Ok(());
        };
        if !b.enabled
            || b.links.len() >= LINK_LIMIT
            || !(u64::from(day) + actor).is_multiple_of(PERIOD)
            || self.cargo_active_v10(actor)
            || self.migrating_v4(actor)
            || self.expedition_active_v8(actor)
            || self.barter_engaged_v10(actor)
        {
            return Ok(());
        }
        let Some(d) = self.task_demand_v18(actor) else {
            return Ok(());
        };
        if d.observed_day >= day
            || day - d.observed_day > CONTACT_MAX_AGE
            || self.memberships.get(&actor) != Some(&d.source)
        {
            return Ok(());
        }
        let a = &self.entities[&actor];
        if a.position != self.settlements[&d.source].position()
            || a.destination.is_some()
            || self.minor_v5(actor)
            || a.health < 60
            || a.hunger > 0
            || a.thirst > 0
            || a.fatigue > 60
        {
            return Ok(());
        }
        let Some(c) = a.cognition_v4.as_ref() else {
            return Ok(());
        };
        if !c.known_settlements.contains(&d.destination)
            || !c
                .relationships
                .iter()
                .any(|r| r.peer == d.peer && r.trust >= 35 && r.familiarity > 0 && !r.death_known)
        {
            return Ok(());
        }
        let amount = d.remaining.min(4);
        if amount == 0 || a.inventory(d.resource) < amount + 4 {
            return Ok(());
        }
        let contact = CargoContactV10 {
            peer: d.peer,
            settlement: d.destination,
            observed_day: d.observed_day,
        };
        let job =
            match self.offer_cargo_at_v10(actor, d.peer, d.resource, amount, day, Some(contact)) {
                Ok(id) => id,
                Err(
                    V3Error::Busy
                    | V3Error::Invalid
                    | V3Error::Insufficient
                    | V3Error::Capacity
                    | V3Error::NoRoute,
                ) => return Ok(()),
                Err(e) => return Err(e),
            };
        self.demand_cargo_v18
            .as_mut()
            .expect("enabled")
            .links
            .insert(
                job,
                DemandCargoLinkV18 {
                    cargo: job,
                    demand: d,
                    credited: 0,
                    credited_day: None,
                },
            );
        Ok(())
    }
    /// Called solely after original v10 committed an accepted physical delivery.
    /// A canceled/completed/changed task gets no credit; actual gift stock and
    /// receiver's independent choice remain authoritative. Disabled policy
    /// suppresses new offers but still reconciles already-linked real deliveries.
    pub(super) fn reconcile_demand_delivery_v18(&mut self, id: u64, day: u32) {
        let Some(l) = self.demand_cargo_link_v18(id) else {
            return;
        };
        if l.credited_day.is_some() {
            return;
        }
        let d = l.demand;
        let j = self.cargo_v10(id).expect("linked original cargo");
        if j.status != CargoStatusV10::Delivered {
            return;
        }
        let amount = j.amount;
        let credited = self.credit_supply_from_cargo_v18(d.task, d.destination, d.resource, amount);
        let l = self
            .demand_cargo_v18
            .as_mut()
            .unwrap()
            .links
            .get_mut(&id)
            .unwrap();
        l.credited = credited;
        l.credited_day = Some(day);
    }
    fn valid_task_demand_v18(&self, d: TaskDemandV18, started: u32, latest: u32) -> bool {
        d.observer != d.peer
            && d.source != d.destination
            && self.settlements.contains_key(&d.source)
            && self.settlements.contains_key(&d.destination)
            && d.observed_day > started
            && d.observed_day <= latest
            && allowed(d.resource)
            && d.remaining > 0
            && self
                .entities
                .get(&d.observer)
                .is_some_and(|e| e.species == SpeciesId::Human && e.last_update >= d.observed_day)
            && self
                .entities
                .get(&d.peer)
                .is_some_and(|e| e.species == SpeciesId::Human)
            && self.task_v4(d.task).is_some_and(|t| {
                t.settlement == d.destination
                    && t.kind == TaskKindV4::Supply(d.resource)
                    && t.priority == d.priority
                    && t.posted_day <= d.observed_day
                    && d.remaining <= t.required
                    && t.progress <= t.required
                    && d.remaining >= t.required.saturating_sub(t.progress)
            })
    }
    pub(super) fn validate_demand_cargo_v18(&self, latest: u32) -> bool {
        let Some(b) = self.demand_cargo_v18.as_ref() else {
            return true;
        };
        if self.diffusion_v17.is_none()
            || b.started_day > self.day
            || b.contacts.len() > CONTACT_LIMIT
            || b.links.len() > LINK_LIMIT
        {
            return false;
        }
        if !b.contacts.iter().all(|(&id, d)| {
            id == d.observer && self.valid_task_demand_v18(*d, b.started_day, latest)
        }) {
            return false;
        }
        let mut credited_by_task = BTreeMap::<u64, u64>::new();
        for (&id, l) in &b.links {
            let Some(j) = self.cargo_v10(id) else {
                return false;
            };
            let d = l.demand;
            if l.cargo != id
                || !self.valid_task_demand_v18(d, b.started_day, latest)
                || j.actor != d.observer
                || j.receiver != d.peer
                || j.source != d.source
                || j.destination != d.destination
                || j.resource != d.resource
                || j.amount != d.remaining.min(4)
                || !j.autonomous
                || j.contact_day != Some(d.observed_day)
                || j.posted_day <= d.observed_day
                || l.credited > j.amount
            {
                return false;
            }
            if j.status == CargoStatusV10::Delivered {
                if l.credited_day != j.ended_day || l.credited_day.is_none() {
                    return false;
                }
            } else if l.credited != 0 || l.credited_day.is_some() {
                return false;
            }
            let total = credited_by_task.entry(d.task).or_default();
            *total += u64::from(l.credited);
            if *total > u64::from(self.task_v4(d.task).unwrap().progress) {
                return false;
            }
        }
        true
    }
}
