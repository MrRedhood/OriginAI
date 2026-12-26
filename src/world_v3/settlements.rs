//! Settlement extension for the independent v3 world.
//! All stock reservations live in Rust; no actor is forced to work.
use super::*;

pub(super) const MAX_SETTLEMENTS: usize = 10_000;
const BASE_STORAGE: u32 = 100;
pub(super) const BUILT_STORAGE: u32 = 500;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StructureKind {
    BasicShelter,
    BasicStorage,
}
impl StructureKind {
    pub(super) fn recipe(self) -> [u32; 6] {
        // Game balancing only, not engineering materials.
        match self {
            Self::BasicShelter => [0, 0, 10, 4, 2, 0],
            Self::BasicStorage => [0, 0, 8, 6, 2, 0],
        }
    }
    fn labor(self) -> u32 {
        match self {
            Self::BasicShelter => 12,
            Self::BasicStorage => 8,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Construction {
    kind: StructureKind,
    reserved: [u32; 6],
    completed_work: u32,
    required_work: u32,
    accepted_work: u64,
    refused_work: u64,
}
impl Construction {
    pub fn kind(&self) -> StructureKind {
        self.kind
    }
    pub fn completed_work(&self) -> u32 {
        self.completed_work
    }
    pub fn required_work(&self) -> u32 {
        self.required_work
    }
    pub fn accepted_work(&self) -> u64 {
        self.accepted_work
    }
    pub fn refused_work(&self) -> u64 {
        self.refused_work
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settlement {
    id: u64,
    name: String,
    founder: u64,
    position: Position,
    members: BTreeSet<u64>,
    stock: [u32; 6],
    shelter: bool,
    storage: bool,
    project: Option<Construction>,
}
impl Settlement {
    pub fn id(&self) -> u64 {
        self.id
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn position(&self) -> Position {
        self.position
    }
    pub fn members(&self) -> impl Iterator<Item = u64> + '_ {
        self.members.iter().copied()
    }
    pub fn stock(&self, r: Resource) -> u32 {
        self.stock[r.index()]
    }
    pub fn has_shelter(&self) -> bool {
        self.shelter
    }
    pub fn has_storage(&self) -> bool {
        self.storage
    }
    pub fn project(&self) -> Option<&Construction> {
        self.project.as_ref()
    }
    pub fn capacity(&self) -> u32 {
        if self.storage {
            BUILT_STORAGE
        } else {
            BASE_STORAGE
        }
    }
    fn used(&self) -> u32 {
        self.stock.iter().sum::<u32>()
            + self.project.as_ref().map_or(0, |p| p.reserved.iter().sum())
    }
    fn total_resource(&self, i: usize) -> u64 {
        u64::from(self.stock[i])
            + self
                .project
                .as_ref()
                .map_or(0, |p| u64::from(p.reserved[i]))
    }
}

impl WorldV3 {
    pub fn settlement(&self, id: u64) -> Option<&Settlement> {
        self.settlements.get(&id)
    }
    pub fn settlements(&self) -> impl Iterator<Item = &Settlement> {
        self.settlements.values()
    }

    /// Actor chooses location and establishes one settlement. The initiating actor
    /// consents by definition; no other actor is enrolled automatically.
    pub fn establish_settlement(&mut self, actor: u64, name: &str) -> Result<u64, V3Error> {
        self.ensure_boundary()?;
        self.establish_settlement_at_v11(actor, name, self.day, false)
    }
    pub(super) fn establish_settlement_at_v11(
        &mut self,
        actor: u64,
        name: &str,
        day: u32,
        autonomous: bool,
    ) -> Result<u64, V3Error> {
        let e = self.entities.get(&actor).ok_or(V3Error::Invalid)?;
        if e.life != Life::Alive
            || e.species != SpeciesId::Human
            || self.memberships.contains_key(&actor)
            || self.migrating_v4(actor)
            || self.minor_v5(actor)
            || name.is_empty()
            || name.len() > 80
        {
            return Err(V3Error::Invalid);
        }
        if self.settlements.len() >= MAX_SETTLEMENTS {
            return Err(V3Error::Capacity);
        }
        let pos = e.position;
        if self.spatial_index.settlement_at(pos).is_some() {
            return Err(V3Error::Invalid);
        }
        let next = self
            .next_settlement_id
            .checked_add(1)
            .ok_or(V3Error::Overflow)?;
        let id = self.next_settlement_id;
        let settlement = Settlement {
            id,
            name: name.to_owned(),
            founder: actor,
            position: pos,
            members: BTreeSet::from([actor]),
            stock: [0; 6],
            shelter: false,
            storage: false,
            project: None,
        };
        self.settlements.insert(id, settlement);
        self.spatial_index.add_settlement(id, pos);
        self.memberships.insert(actor, id);
        self.next_settlement_id = next;
        self.record_settlement_founded_v11(id, day, autonomous);
        Ok(id)
    }

    pub(super) fn admit_newborn_v5(&mut self, child: u64, settlement: u64) {
        // Caller has prevalidated mother's membership and actual physical cell.
        self.settlements
            .get_mut(&settlement)
            .expect("birth settlement")
            .members
            .insert(child);
        self.memberships.insert(child, settlement);
        let day = self.cursor.as_ref().map_or(self.day, |c| c.day);
        self.record_settlement_occupied_v11(settlement, day);
    }
    /// A migrant already consented to relocation and is admitted to an open
    /// settlement only after physically arriving; no remote membership transfer.
    pub(super) fn admit_migrant_v4(&mut self, actor: u64, settlement: u64) -> Result<(), V3Error> {
        let e = self.entities.get(&actor).ok_or(V3Error::Invalid)?;
        let s = self.settlements.get(&settlement).ok_or(V3Error::Invalid)?;
        if e.life != Life::Alive
            || e.position != s.position
            || self.memberships.contains_key(&actor)
        {
            return Err(V3Error::Invalid);
        }
        self.settlements
            .get_mut(&settlement)
            .unwrap()
            .members
            .insert(actor);
        self.memberships.insert(actor, settlement);
        let day = self.cursor.as_ref().map_or(self.day, |c| c.day);
        self.record_settlement_occupied_v11(settlement, day);
        Ok(())
    }
    /// Offer membership. The actor can refuse based on current well-being and a
    /// deterministic disposition derived from the world seed and entity ID.
    /// An ordinary refusal is Ok(false), not an API error, and changes no state.
    pub fn invite_member(&mut self, settlement: u64, actor: u64) -> Result<bool, V3Error> {
        self.ensure_boundary()?;
        self.invite_member_at_v11(settlement, actor, self.day)
    }
    pub(super) fn invite_member_at_v11(
        &mut self,
        settlement: u64,
        actor: u64,
        day: u32,
    ) -> Result<bool, V3Error> {
        let e = self.entities.get(&actor).ok_or(V3Error::Invalid)?;
        let s = self.settlements.get(&settlement).ok_or(V3Error::Invalid)?;
        if e.life != Life::Alive
            || e.species != SpeciesId::Human
            || e.position != s.position
            || self.memberships.contains_key(&actor)
            || self.migrating_v4(actor)
            || self.minor_v5(actor)
        {
            return Err(V3Error::Invalid);
        }
        let disposition = mix(self.seed ^ actor ^ 0x3f09_1e76_724d_8ae4) % 100;
        if e.health < 35 || e.fatigue > 75 || disposition < 20 {
            return Ok(false);
        }
        self.settlements
            .get_mut(&settlement)
            .expect("checked settlement")
            .members
            .insert(actor);
        self.memberships.insert(actor, settlement);
        self.record_settlement_occupied_v11(settlement, day);
        Ok(true)
    }

    /// Explicitly leaving preserves individually owned supplies.
    pub fn leave_settlement(&mut self, actor: u64) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if !self.memberships.contains_key(&actor) {
            return Err(V3Error::Invalid);
        }
        self.remove_membership(actor);
        Ok(())
    }

    // Call at every non-Alive lifecycle transition, even in a partial day.
    pub(super) fn remove_membership(&mut self, actor: u64) {
        self.release_processing_worker_v6(actor);
        self.release_worker_v4(actor);
        if let Some(id) = self.memberships.remove(&actor) {
            let day = if self
                .entities
                .get(&actor)
                .is_some_and(|e| e.life == Life::Guardian)
            {
                self.day + 1
            } else {
                self.cursor.as_ref().map_or(self.day, |c| c.day)
            };
            self.expedition_membership_ended_v8(actor, day);
            self.cargo_membership_ended_v10(actor, day);
            self.council_departure_v7(actor, id, day);
            if let Some(s) = self.settlements.get_mut(&id) {
                s.members.remove(&actor);
                if s.members.is_empty() {
                    self.record_settlement_vacant_v11(id, day);
                }
            }
        }
    }

    fn member_at(&self, actor: u64, settlement: u64) -> bool {
        let Some(e) = self.entities.get(&actor) else {
            return false;
        };
        self.memberships.get(&actor) == Some(&settlement)
            && e.life == Life::Alive
            && self
                .settlements
                .get(&settlement)
                .is_some_and(|s| s.position == e.position)
    }

    /// Actor gives their own material to communal storage. Deposits do not assign
    /// ownership over the rest of the actor's inventory.
    pub fn deposit(
        &mut self,
        actor: u64,
        settlement: u64,
        resource: Resource,
        amount: u32,
    ) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        self.deposit_owned_v4(actor, settlement, resource, amount)
    }
    pub(super) fn deposit_owned_v4(
        &mut self,
        actor: u64,
        settlement: u64,
        resource: Resource,
        amount: u32,
    ) -> Result<(), V3Error> {
        if amount == 0 || !self.member_at(actor, settlement) {
            return Err(V3Error::Invalid);
        }
        let i = resource.index();
        let a = &self.entities[&actor];
        let s = &self.settlements[&settlement];
        if a.inventory[i] < amount {
            return Err(V3Error::Insufficient);
        }
        if amount
            > self
                .deposit_capacity_v6(settlement)
                .saturating_sub(s.used())
                .saturating_sub(self.economy_storage_mass_v6(settlement))
        {
            return Err(V3Error::Capacity);
        }
        self.entities
            .get_mut(&actor)
            .expect("checked actor")
            .inventory[i] -= amount;
        self.settlements
            .get_mut(&settlement)
            .expect("checked settlement")
            .stock[i] += amount;
        Ok(())
    }

    /// Explicit membership access rule; reserved stock cannot be withdrawn.
    pub fn withdraw(
        &mut self,
        actor: u64,
        settlement: u64,
        resource: Resource,
        amount: u32,
    ) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        self.withdraw_owned_v15(actor, settlement, resource, amount)
    }
    pub(super) fn withdraw_owned_v15(
        &mut self,
        actor: u64,
        settlement: u64,
        resource: Resource,
        amount: u32,
    ) -> Result<(), V3Error> {
        if amount == 0 || !self.member_at(actor, settlement) {
            return Err(V3Error::Invalid);
        }
        let i = resource.index();
        let s = &self.settlements[&settlement];
        if s.stock[i] < amount {
            return Err(V3Error::Insufficient);
        }
        if amount > self.inventory_space_v6(actor) {
            return Err(V3Error::Capacity);
        }
        self.settlements
            .get_mut(&settlement)
            .expect("checked settlement")
            .stock[i] -= amount;
        self.entities
            .get_mut(&actor)
            .expect("checked actor")
            .inventory[i] += amount;
        Ok(())
    }

    pub(super) fn raw_storage_used_v6(&self, id: u64) -> u32 {
        self.settlements.get(&id).map_or(0, Settlement::used)
    }
    pub(super) fn reserve_raw_v6(&mut self, id: u64, raw: [u32; 6]) -> Result<(), V3Error> {
        let s = self.settlements.get_mut(&id).ok_or(V3Error::Invalid)?;
        if (0..6).any(|i| s.stock[i] < raw[i]) {
            return Err(V3Error::Insufficient);
        }
        for (i, v) in raw.into_iter().enumerate() {
            s.stock[i] -= v;
        }
        Ok(())
    }
    pub(super) fn return_raw_v6(&mut self, id: u64, raw: [u32; 6]) -> Result<(), V3Error> {
        let s = self.settlements.get_mut(&id).ok_or(V3Error::Invalid)?;
        for (i, v) in raw.into_iter().enumerate() {
            s.stock[i] = s.stock[i].checked_add(v).ok_or(V3Error::Overflow)?;
        }
        Ok(())
    }
    pub(super) fn spoil_raw_v6(
        &mut self,
        id: u64,
        r: Resource,
        amount: u32,
    ) -> Result<(), V3Error> {
        let s = self.settlements.get_mut(&id).ok_or(V3Error::Invalid)?;
        let i = r.index();
        if s.stock[i] < amount {
            return Err(V3Error::Insufficient);
        }
        let total = self.consumed[i]
            .checked_add(u64::from(amount))
            .ok_or(V3Error::Overflow)?;
        s.stock[i] -= amount;
        self.consumed[i] = total;
        Ok(())
    }
    /// Reserve the full material recipe before offering construction to workers.
    /// Nothing is constructed by issuing this directive.
    pub fn propose_structure(
        &mut self,
        actor: u64,
        settlement: u64,
        kind: StructureKind,
    ) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.minor_v5(actor) || !self.member_at(actor, settlement) {
            return Err(V3Error::Invalid);
        }
        self.can_post_build_v4(settlement, kind)?;
        let s = self
            .settlements
            .get_mut(&settlement)
            .expect("checked settlement");
        if s.project.is_some()
            || match kind {
                StructureKind::BasicShelter => s.shelter,
                StructureKind::BasicStorage => s.storage,
            }
        {
            return Err(V3Error::Invalid);
        }
        let recipe = kind.recipe();
        if (0..6).any(|i| s.stock[i] < recipe[i]) {
            return Err(V3Error::Insufficient);
        }
        for (stock, amount) in s.stock.iter_mut().zip(recipe) {
            *stock -= amount;
        }
        s.project = Some(Construction {
            kind,
            reserved: recipe,
            completed_work: 0,
            required_work: kind.labor(),
            accepted_work: 0,
            refused_work: 0,
        });
        self.posted_build_v4(settlement, kind, kind.labor())?;
        Ok(())
    }

    /// Abandoning an incomplete project releases its reservation, without
    /// recovering already expended labor.
    pub fn cancel_structure(&mut self, actor: u64, settlement: u64) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if !self.member_at(actor, settlement) {
            return Err(V3Error::Invalid);
        }
        let s = self
            .settlements
            .get_mut(&settlement)
            .expect("checked settlement");
        let p = s.project.take().ok_or(V3Error::Invalid)?;
        for (stock, amount) in s.stock.iter_mut().zip(p.reserved) {
            *stock += amount;
        }
        self.cancelled_build_v4(settlement, p.kind);
        Ok(())
    }

    pub(super) fn sheltered(&self, actor: u64) -> bool {
        self.memberships
            .get(&actor)
            .is_some_and(|&id| self.member_at(actor, id) && self.usable_shelter_v6(id))
    }

    /// Offer one labor action during a normal actor step. Ill, hungry, thirsty,
    /// distant or exhausted actors decline without losing supplies or agency.
    pub(super) fn construction_work(&mut self, actor: u64, day: u32) -> Result<bool, V3Error> {
        let Some(&id) = self.memberships.get(&actor) else {
            return Ok(false);
        };
        if !self.member_at(actor, id) || self.settlements[&id].project.is_none() {
            return Ok(false);
        }
        let e = &self.entities[&actor];
        // Provisional deterministic cooperation disposition; later use v2 Mind's
        // real personality and goal evaluation once dynamic cognition is connected.
        let disposition = if self.cognition_v4 {
            let p = e.mind.personality();
            u64::from((u16::from(p.cooperation) + u16::from(p.ambition)) / 2)
        } else {
            mix(self.seed ^ actor ^ 0x9a0d_7721_2b7c_18e3) % 100
        };
        let decision = mix(self.seed ^ actor.rotate_left(20) ^ u64::from(day)) % 100;
        let goal_allows = !self.cognition_v4
            || e.cognition_v4().and_then(|c| c.plan).is_some_and(|p| {
                p.goal == SpatialGoal::Contribute && p.status == PlanStatus::Active
            });
        let accepts = goal_allows
            && e.health >= 60
            && e.fatigue <= 70
            && e.hunger == 0
            && e.thirst == 0
            && e.medical.injury() < 50
            && e.medical.illness() < 50
            && decision < 45 + disposition / 2;
        let p = self.settlements[&id]
            .project
            .as_ref()
            .expect("checked project");
        if !accepts {
            let refusals = p.refused_work.checked_add(1).ok_or(V3Error::Overflow)?;
            self.settlements
                .get_mut(&id)
                .expect("checked settlement")
                .project
                .as_mut()
                .expect("checked project")
                .refused_work = refusals;
            return Ok(false);
        }
        let completed = p.completed_work + 1;
        let accepted = p.accepted_work.checked_add(1).ok_or(V3Error::Overflow)?;
        let done = completed == p.required_work;
        let mut consumed = self.consumed;
        if done {
            for (i, &amount) in p.reserved.iter().enumerate() {
                consumed[i] = consumed[i]
                    .checked_add(u64::from(amount))
                    .ok_or(V3Error::Overflow)?;
            }
        }
        let e = self.entities.get_mut(&actor).expect("checked actor");
        e.fatigue = e.fatigue.saturating_add(8).min(100);
        let s = self.settlements.get_mut(&id).expect("checked settlement");
        if done {
            let finished = s.project.take().expect("checked project");
            match finished.kind {
                StructureKind::BasicShelter => s.shelter = true,
                StructureKind::BasicStorage => s.storage = true,
            }
            self.consumed = consumed;
            self.record_built_v6(id, finished.kind, finished.reserved, day);
        } else {
            let p = s.project.as_mut().expect("checked project");
            p.completed_work = completed;
            p.accepted_work = accepted;
        }
        Ok(true)
    }

    pub(super) fn remove_structure_v6(
        &mut self,
        id: u64,
        kind: StructureKind,
    ) -> Result<(), V3Error> {
        let s = self.settlements.get_mut(&id).ok_or(V3Error::Invalid)?;
        match kind {
            StructureKind::BasicShelter if s.shelter => s.shelter = false,
            StructureKind::BasicStorage if s.storage => s.storage = false,
            _ => return Err(V3Error::Invalid),
        }
        Ok(())
    }
    /// Add settlement stock/reservations to world conservation and verify every live
    /// membership mapping, bounded storage, project recipe, and monotonic settlement ID.
    pub(super) fn validate_settlements(&self, inventories: &mut [u64; 6]) -> bool {
        if self.next_settlement_id != self.settlements.len() as u64 + 1 {
            return false;
        }
        if self.next_settlement_id == 0
            || self.settlements.len() > MAX_SETTLEMENTS
            || self
                .settlements
                .last_key_value()
                .map_or(self.next_settlement_id != 1, |(id, _)| {
                    id.checked_add(1) != Some(self.next_settlement_id)
                })
        {
            return false;
        }
        let mut members = BTreeMap::new();
        let mut positions = BTreeSet::new();
        for (&id, s) in &self.settlements {
            if id == 0
                || s.id != id
                || s.name.is_empty()
                || s.name.len() > 80
                || !positions.insert(s.position)
                || !s.position.valid()
                || terrain_for(self.seed, s.position.chunk())
                    .travel_cost()
                    .is_none()
                || !self.entities.contains_key(&s.founder)
            {
                return false;
            }
            if s.stock.iter().map(|&v| u64::from(v)).sum::<u64>()
                + s.project
                    .as_ref()
                    .map_or(0u64, |p| p.reserved.iter().map(|&v| u64::from(v)).sum())
                > u64::from(s.capacity())
            {
                return false;
            }
            if let Some(p) = &s.project {
                if p.reserved != p.kind.recipe()
                    || p.required_work != p.kind.labor()
                    || p.completed_work >= p.required_work
                    || p.accepted_work != u64::from(p.completed_work)
                    || match p.kind {
                        StructureKind::BasicShelter => s.shelter,
                        StructureKind::BasicStorage => s.storage,
                    }
                {
                    return false;
                }
            }
            for &m in &s.members {
                if members.insert(m, id).is_some()
                    || !self
                        .entities
                        .get(&m)
                        .is_some_and(|e| e.life == Life::Alive && e.species == SpeciesId::Human)
                {
                    return false;
                }
            }
            for (i, slot) in inventories.iter_mut().enumerate() {
                let Some(v) = slot.checked_add(s.total_resource(i)) else {
                    return false;
                };
                *slot = v;
            }
        }
        members == self.memberships
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn real_reservation_labor_and_resume() {
        let mut w = WorldV3::canonical(8);
        let id = w.establish_settlement(1, "Camp").unwrap();
        assert_eq!(w.settlement(id).unwrap().members().collect::<Vec<_>>(), [1]);
        for (resource, amount) in [
            (Resource::Wood, 10),
            (Resource::Stone, 4),
            (Resource::Fiber, 2),
        ] {
            w.gather(1, resource, amount).unwrap();
            w.deposit(1, id, resource, amount).unwrap();
        }
        w.propose_structure(1, id, StructureKind::BasicShelter)
            .unwrap();
        assert_eq!(
            w.withdraw(1, id, Resource::Wood, 1),
            Err(V3Error::Insufficient)
        );
        assert!(!w.settlement(id).unwrap().has_shelter());
        w.advance(1, u32::MAX).unwrap();
        assert!(!w.settlement(id).unwrap().has_shelter());
        let mut resumed = WorldV3::from_json(&w.to_json().unwrap()).unwrap();
        resumed.advance(80, u32::MAX).unwrap();
        assert!(resumed.settlement(id).unwrap().has_shelter());
        assert_eq!(resumed.settlement(id).unwrap().stock(Resource::Wood), 0);
        assert!(resumed.valid());
    }
    #[test]
    fn cancellation_does_not_duplicate_reserved_stock() {
        let mut w = WorldV3::canonical(9);
        let id = w.establish_settlement(1, "Camp").unwrap();
        let before = w.hash().unwrap();
        assert_eq!(
            w.propose_structure(1, id, StructureKind::BasicStorage),
            Err(V3Error::Insufficient)
        );
        assert_eq!(w.hash().unwrap(), before);
        for (r, n) in [
            (Resource::Wood, 8),
            (Resource::Stone, 6),
            (Resource::Fiber, 2),
        ] {
            w.gather(1, r, n).unwrap();
            w.deposit(1, id, r, n).unwrap();
        }
        w.propose_structure(1, id, StructureKind::BasicStorage)
            .unwrap();
        w.cancel_structure(1, id).unwrap();
        assert_eq!(w.settlement(id).unwrap().stock(Resource::Wood), 8);
        assert!(w.valid());
    }
}
