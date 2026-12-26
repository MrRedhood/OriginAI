//! Persistent local voluntary work. Tasks never own actor inventory; construction
//! uses existing settlement recipe reservations, supply work uses owned stock.
use super::*;
const TASK_LIMIT: usize = 20_000;
const LOCAL_LIMIT: usize = 8;
const WORKER_LIMIT: usize = 4;
const LEASE_DAYS: u32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskKindV4 {
    Build(StructureKind),
    Supply(Resource),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskStateV4 {
    Open,
    Completed,
    Cancelled,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkerPhase {
    Acquire,
    Deliver,
    Labor,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkerLease {
    pub actor: u64,
    pub task: u64,
    pub accepted_day: u32,
    pub expiry_day: u32,
    pub phase: WorkerPhase,
    pub failures: u8,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskV4 {
    pub id: u64,
    pub settlement: u64,
    pub kind: TaskKindV4,
    pub state: TaskStateV4,
    pub priority: u8,
    pub required: u32,
    pub progress: u32,
    pub posted_day: u32,
    pub workers: BTreeSet<u64>,
    pub refusals: u32,
    pub releases: u32,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskBoardV4 {
    next_id: u64,
    tasks: BTreeMap<u64, TaskV4>,
    local: BTreeMap<u64, BTreeSet<u64>>,
    leases: BTreeMap<u64, WorkerLease>,
}
impl Default for TaskBoardV4 {
    fn default() -> Self {
        Self {
            next_id: 1,
            tasks: BTreeMap::new(),
            local: BTreeMap::new(),
            leases: BTreeMap::new(),
        }
    }
}
impl TaskBoardV4 {
    fn can_add(&self, settlement: u64, kind: TaskKindV4) -> Result<(), V3Error> {
        if self.tasks.len() >= TASK_LIMIT
            || self
                .local
                .get(&settlement)
                .is_some_and(|s| s.len() >= LOCAL_LIMIT)
        {
            return Err(V3Error::Capacity);
        }
        if self
            .local
            .get(&settlement)
            .is_some_and(|s| s.iter().any(|id| self.tasks[id].kind == kind))
        {
            return Err(V3Error::Invalid);
        }
        self.next_id.checked_add(1).ok_or(V3Error::Overflow)?;
        Ok(())
    }
    fn add(
        &mut self,
        settlement: u64,
        kind: TaskKindV4,
        required: u32,
        progress: u32,
        priority: u8,
        day: u32,
    ) -> Result<u64, V3Error> {
        self.can_add(settlement, kind)?;
        if required == 0 || required > 1000 || progress >= required || priority > 100 {
            return Err(V3Error::Invalid);
        }
        let id = self.next_id;
        self.next_id += 1;
        self.tasks.insert(
            id,
            TaskV4 {
                id,
                settlement,
                kind,
                state: TaskStateV4::Open,
                priority,
                required,
                progress,
                posted_day: day,
                workers: BTreeSet::new(),
                refusals: 0,
                releases: 0,
            },
        );
        self.local.entry(settlement).or_default().insert(id);
        Ok(id)
    }
    fn release(&mut self, actor: u64) {
        if let Some(lease) = self.leases.remove(&actor) {
            let t = self.tasks.get_mut(&lease.task).expect("indexed task");
            t.workers.remove(&actor);
            t.releases = t.releases.saturating_add(1);
        }
    }
    fn close(&mut self, id: u64, status: TaskStateV4) {
        let workers: Vec<u64> = self.tasks[&id].workers.iter().copied().collect();
        for actor in workers {
            self.release(actor);
        }
        let t = self.tasks.get_mut(&id).expect("checked");
        t.state = status;
        if let Some(s) = self.local.get_mut(&t.settlement) {
            s.remove(&id);
            if s.is_empty() {
                self.local.remove(&t.settlement);
            }
        }
    }
    fn validate(&self, w: &WorldV3, latest: u32) -> bool {
        if self.tasks.len() > TASK_LIMIT || self.next_id != self.tasks.len() as u64 + 1 {
            return false;
        }
        let mut local = BTreeMap::<u64, BTreeSet<u64>>::new();
        let mut seen = BTreeSet::new();
        for (&id, t) in &self.tasks {
            let Some(s) = w.settlements.get(&t.settlement) else {
                return false;
            };
            if t.id != id
                || id == 0
                || id >= self.next_id
                || t.posted_day > latest
                || t.required == 0
                || t.required > 1000
                || t.progress > t.required
                || t.priority > 100
                || t.workers.len() > WORKER_LIMIT
            {
                return false;
            }
            if (t.state == TaskStateV4::Completed) != (t.progress == t.required)
                || t.state != TaskStateV4::Open && !t.workers.is_empty()
            {
                return false;
            }
            if t.state == TaskStateV4::Open {
                let ids = local.entry(t.settlement).or_default();
                if ids.len() >= LOCAL_LIMIT || ids.iter().any(|id| self.tasks[id].kind == t.kind) {
                    return false;
                }
                ids.insert(id);
                if let TaskKindV4::Build(kind) = t.kind {
                    if !s.project().is_some_and(|p| {
                        p.kind() == kind
                            && p.required_work() == t.required
                            && p.completed_work() == t.progress
                    }) {
                        return false;
                    }
                }
            }
            for actor in &t.workers {
                if !seen.insert(*actor)
                    || !w.entities.get(actor).is_some_and(|e| e.life == Life::Alive)
                    || w.memberships.get(actor) != Some(&t.settlement)
                {
                    return false;
                }
                let Some(l) = self.leases.get(actor) else {
                    return false;
                };
                if l.actor != *actor
                    || l.task != id
                    || l.accepted_day > latest
                    || l.expiry_day != l.accepted_day + LEASE_DAYS
                    || l.failures >= 2
                    || matches!(l.phase, WorkerPhase::Labor)
                        != matches!(t.kind, TaskKindV4::Build(_))
                {
                    return false;
                }
            }
        }
        local == self.local
            && seen.len() == self.leases.len()
            && w.settlements.values().all(|s| {
                s.project().is_none_or(|p| {
                    local.get(&s.id()).is_some_and(|ids| {
                        ids.iter()
                            .any(|id| self.tasks[id].kind == TaskKindV4::Build(p.kind()))
                    })
                })
            })
    }
}
impl WorldV3 {
    pub(super) fn highest_task_priority_v6(&self, settlement: u64) -> u8 {
        self.tasks_v4
            .as_ref()
            .and_then(|b| {
                b.local
                    .get(&settlement)
                    .map(|ids| ids.iter().map(|id| b.tasks[id].priority).max().unwrap_or(0))
            })
            .unwrap_or(0)
    }
    pub fn tasks_v4(&self) -> impl Iterator<Item = &TaskV4> {
        self.tasks_v4.iter().flat_map(|b| b.tasks.values())
    }
    /// At most LOCAL_LIMIT actual open tasks, stable priority/remaining/id order.
    pub(super) fn observed_supply_task_v18(&self, settlement: u64) -> Option<&TaskV4> {
        let b = self.tasks_v4.as_ref()?;
        b.local
            .get(&settlement)?
            .iter()
            .filter_map(|id| b.tasks.get(id))
            .filter(|t| {
                t.state == TaskStateV4::Open
                    && t.progress < t.required
                    && matches!(
                        t.kind,
                        TaskKindV4::Supply(Resource::Wood | Resource::Stone | Resource::Fiber)
                    )
            })
            .max_by_key(|t| (t.priority, t.required - t.progress, std::cmp::Reverse(t.id)))
    }
    /// Existing taskboard owns progress, worker leases and completion.
    /// Called after actual accepted cargo already entered real communal stock.
    pub(super) fn credit_supply_from_cargo_v18(
        &mut self,
        id: u64,
        settlement: u64,
        resource: Resource,
        amount: u32,
    ) -> u32 {
        let Some(b) = self.tasks_v4.as_mut() else {
            return 0;
        };
        let Some(t) = b.tasks.get_mut(&id) else {
            return 0;
        };
        if t.state != TaskStateV4::Open
            || t.settlement != settlement
            || t.kind != TaskKindV4::Supply(resource)
        {
            return 0;
        }
        let credit = amount.min(t.required - t.progress);
        t.progress += credit;
        if t.progress == t.required {
            b.close(id, TaskStateV4::Completed);
        }
        credit
    }
    pub fn task_v4(&self, id: u64) -> Option<&TaskV4> {
        self.tasks_v4.as_ref()?.tasks.get(&id)
    }
    pub fn worker_v4(&self, actor: u64) -> Option<&WorkerLease> {
        self.tasks_v4.as_ref()?.leases.get(&actor)
    }
    pub(super) fn init_tasks_v4(&self) -> Result<TaskBoardV4, V3Error> {
        let mut b = TaskBoardV4::default();
        for s in self.settlements.values() {
            if let Some(p) = s.project() {
                b.add(
                    s.id(),
                    TaskKindV4::Build(p.kind()),
                    p.required_work(),
                    p.completed_work(),
                    80,
                    self.day,
                )?;
            }
        }
        Ok(b)
    }
    pub(super) fn valid_tasks_v4(&self, latest: u32) -> bool {
        match &self.tasks_v4 {
            Some(b) => self.cognition_v4 && b.validate(self, latest),
            None => !self.cognition_v4,
        }
    }
    pub(super) fn can_post_build_v4(
        &self,
        settlement: u64,
        kind: StructureKind,
    ) -> Result<(), V3Error> {
        if let Some(b) = &self.tasks_v4 {
            b.can_add(settlement, TaskKindV4::Build(kind))?;
        }
        Ok(())
    }
    pub(super) fn posted_build_v4(
        &mut self,
        settlement: u64,
        kind: StructureKind,
        required: u32,
    ) -> Result<(), V3Error> {
        if let Some(b) = &mut self.tasks_v4 {
            b.add(
                settlement,
                TaskKindV4::Build(kind),
                required,
                0,
                80,
                self.day,
            )?;
        }
        Ok(())
    }
    pub(super) fn cancelled_build_v4(&mut self, settlement: u64, kind: StructureKind) {
        if let Some(b) = &mut self.tasks_v4 {
            let id = b.local.get(&settlement).and_then(|s| {
                s.iter()
                    .copied()
                    .find(|id| b.tasks[id].kind == TaskKindV4::Build(kind))
            });
            if let Some(id) = id {
                b.close(id, TaskStateV4::Cancelled);
            }
        }
    }
    pub(super) fn automatic_supply_v4(
        &mut self,
        settlement: u64,
        r: Resource,
        amount: u32,
        day: u32,
    ) -> bool {
        self.tasks_v4.as_mut().is_some_and(|b| {
            b.add(settlement, TaskKindV4::Supply(r), amount, 0, 85, day)
                .is_ok()
        })
    }
    pub fn post_supply_v4(
        &mut self,
        actor: u64,
        settlement: u64,
        r: Resource,
        amount: u32,
        priority: u8,
    ) -> Result<u64, V3Error> {
        self.ensure_boundary()?;
        if self.minor_v5(actor) || !self.member_at_v4(actor, settlement) {
            return Err(V3Error::Invalid);
        }
        self.tasks_v4.as_mut().ok_or(V3Error::Invalid)?.add(
            settlement,
            TaskKindV4::Supply(r),
            amount,
            0,
            priority,
            self.day,
        )
    }
    pub fn cancel_supply_v4(&mut self, actor: u64, id: u64) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        let t = self.task_v4(id).ok_or(V3Error::Invalid)?;
        if !matches!(t.kind, TaskKindV4::Supply(_))
            || t.state != TaskStateV4::Open
            || !self.member_at_v4(actor, t.settlement)
        {
            return Err(V3Error::Invalid);
        }
        self.tasks_v4
            .as_mut()
            .unwrap()
            .close(id, TaskStateV4::Cancelled);
        Ok(())
    }
    fn member_at_v4(&self, actor: u64, id: u64) -> bool {
        self.memberships.get(&actor) == Some(&id)
            && self.entities.get(&actor).is_some_and(|e| {
                e.life == Life::Alive
                    && self
                        .settlements
                        .get(&id)
                        .is_some_and(|s| e.position == s.position())
            })
    }
    pub(super) fn release_worker_v4(&mut self, actor: u64) {
        if let Some(b) = &mut self.tasks_v4 {
            b.release(actor);
        }
    }
    pub fn abandon_task_v4(&mut self, actor: u64) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.worker_v4(actor).is_none() {
            return Err(V3Error::Invalid);
        }
        self.release_worker_v4(actor);
        Ok(())
    }
    // Called after survival/movement, before actual labor. At most LOCAL_LIMIT
    // task candidates and one resource transaction per actor/day.
    pub(super) fn coordinate_work_v4(&mut self, actor: u64, day: u32) -> Result<bool, V3Error> {
        if self.tasks_v4.is_none() {
            return Ok(true);
        }
        let Some(&settlement) = self.memberships.get(&actor) else {
            return Ok(false);
        };
        let e = &self.entities[&actor];
        let wellbeing = e.life == Life::Alive
            && e.health >= 60
            && e.fatigue <= 70
            && e.hunger == 0
            && e.thirst == 0
            && e.medical.injury() < 50
            && e.medical.illness() < 50
            && self.member_at_v4(actor, settlement);
        let plan = e
            .cognition_v4()
            .and_then(|c| c.plan)
            .filter(|p| p.status == PlanStatus::Active)
            .map(|p| p.goal);
        let willingness = (u16::from(e.mind.personality().cooperation)
            + u16::from(e.mind.personality().ambition))
            / 2
            + self.culture_bonus_v7(actor, PracticeV7::ReciprocalAid);
        let b = self.tasks_v4.as_mut().unwrap();
        if b.leases.get(&actor).is_some_and(|l| {
            l.expiry_day <= day
                || !wellbeing
                || match b.tasks[&l.task].kind {
                    TaskKindV4::Build(_) => plan != Some(SpatialGoal::Contribute),
                    TaskKindV4::Supply(_) => {
                        !matches!(plan, Some(SpatialGoal::Supplies | SpatialGoal::Contribute))
                    }
                }
        }) {
            b.release(actor);
        }
        if !wellbeing {
            return Ok(false);
        }
        if !b.leases.contains_key(&actor) {
            let candidate = b.local.get(&settlement).and_then(|ids| {
                ids.iter()
                    .map(|id| &b.tasks[id])
                    .filter(|t| t.workers.len() < WORKER_LIMIT)
                    .filter(|t| match t.kind {
                        TaskKindV4::Build(_) => plan == Some(SpatialGoal::Contribute),
                        TaskKindV4::Supply(_) => {
                            matches!(plan, Some(SpatialGoal::Supplies | SpatialGoal::Contribute))
                        }
                    })
                    .max_by_key(|t| (t.priority, std::cmp::Reverse(t.id)))
                    .map(|t| t.id)
            });
            let Some(id) = candidate else {
                return Ok(false);
            };
            let t = b.tasks.get_mut(&id).unwrap();
            let roll = mix(self.seed ^ actor.rotate_left(17) ^ id ^ u64::from(day)) % 100;
            if roll >= u64::from(willingness).min(95) {
                t.refusals = t.refusals.saturating_add(1);
                return Ok(false);
            }
            let phase = if matches!(t.kind, TaskKindV4::Build(_)) {
                WorkerPhase::Labor
            } else {
                WorkerPhase::Acquire
            };
            b.leases.insert(
                actor,
                WorkerLease {
                    actor,
                    task: id,
                    accepted_day: day,
                    expiry_day: day + LEASE_DAYS,
                    phase,
                    failures: 0,
                },
            );
            t.workers.insert(actor);
        }
        let lease = b.leases[&actor];
        let task = &b.tasks[&lease.task];
        let r = match task.kind {
            TaskKindV4::Build(_) => return Ok(true),
            TaskKindV4::Supply(r) => r,
        };
        let floor = if matches!(r, Resource::Food | Resource::Water) {
            1
        } else {
            0
        };
        let mut ok = false;
        match lease.phase {
            WorkerPhase::Acquire => {
                let needed = if floor == 1 { 3 } else { 1 };
                let stock = self.entities[&actor].inventory(r);
                if stock >= needed {
                    ok = true;
                } else {
                    ok = self.gather_at_day(actor, r, needed - stock, day).is_ok();
                }
                // A personal reserve is not a delivery; retain if floor dominates.
                if ok && self.entities[&actor].inventory(r) >= needed {
                    self.tasks_v4
                        .as_mut()
                        .unwrap()
                        .leases
                        .get_mut(&actor)
                        .unwrap()
                        .phase = WorkerPhase::Deliver;
                }
            }
            WorkerPhase::Deliver => {
                if self.entities[&actor].inventory(r) > floor {
                    ok = self.deposit_owned_v4(actor, settlement, r, 1).is_ok();
                    if ok {
                        let b = self.tasks_v4.as_mut().unwrap();
                        let t = b.tasks.get_mut(&lease.task).unwrap();
                        t.progress += 1;
                        if t.progress == t.required {
                            b.close(lease.task, TaskStateV4::Completed);
                        } else {
                            b.leases.get_mut(&actor).unwrap().phase = WorkerPhase::Acquire;
                        }
                        self.complete_supply_plan_v4(actor, day);
                    }
                } else {
                    self.tasks_v4
                        .as_mut()
                        .unwrap()
                        .leases
                        .get_mut(&actor)
                        .unwrap()
                        .phase = WorkerPhase::Acquire;
                }
            }
            WorkerPhase::Labor => unreachable!("kind verified"),
        }
        let b = self.tasks_v4.as_mut().unwrap();
        if let Some(l) = b.leases.get_mut(&actor) {
            if ok {
                l.failures = 0;
            } else {
                l.failures += 1;
                if l.failures >= 2 {
                    b.release(actor);
                }
            }
        }
        Ok(false)
    }
    pub(super) fn has_supply_v4(&self, actor: u64) -> bool {
        self.memberships
            .get(&actor)
            .and_then(|id| {
                self.tasks_v4
                    .as_ref()
                    .and_then(|b| b.local.get(id).map(|ids| (b, ids)))
            })
            .is_some_and(|(b, ids)| {
                ids.iter()
                    .any(|id| matches!(b.tasks[id].kind, TaskKindV4::Supply(_)))
            })
    }
    pub(super) fn track_build_work_v4(&mut self, actor: u64, worked: bool) {
        if !worked {
            return;
        }
        let Some(b) = &mut self.tasks_v4 else {
            return;
        };
        let Some(lease) = b.leases.get(&actor).copied() else {
            return;
        };
        let t = b.tasks.get_mut(&lease.task).unwrap();
        if !matches!(t.kind, TaskKindV4::Build(_)) {
            return;
        }
        t.progress += 1;
        if t.progress == t.required {
            b.close(lease.task, TaskStateV4::Completed);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn camp() -> (WorldV3, u64) {
        let mut w = WorldV3::canonical_v4(7);
        let id = w.establish_settlement(1, "Camp").unwrap();
        for actor in 2..=5 {
            let _ = w.invite_member(id, actor).unwrap();
        }
        (w, id)
    }
    #[test]
    fn task_board_real_construction_resources_and_cancel_recovery() {
        let (mut w, camp) = camp();
        for (r, n) in [
            (Resource::Wood, 20),
            (Resource::Stone, 10),
            (Resource::Fiber, 4),
        ] {
            w.gather(1, r, n).unwrap();
            w.deposit(1, camp, r, n).unwrap();
        }
        w.propose_structure(1, camp, StructureKind::BasicShelter)
            .unwrap();
        let task = w.tasks_v4().next().unwrap().id;
        assert_eq!(w.task_v4(task).unwrap().required, 12);
        assert_eq!(w.settlement(camp).unwrap().stock(Resource::Wood), 10);
        w.advance(150, u32::MAX).unwrap();
        let t = w.task_v4(task).unwrap();
        assert_eq!(t.state, TaskStateV4::Completed);
        assert_eq!(t.progress, 12);
        assert!(t.workers.is_empty());
        assert!(w.settlement(camp).unwrap().has_shelter());
        assert_eq!(w.consumed[Resource::Wood.index()], 10);
        w.propose_structure(1, camp, StructureKind::BasicStorage)
            .unwrap();
        let next = w.tasks_v4().last().unwrap().id;
        w.cancel_structure(1, camp).unwrap();
        assert_eq!(w.task_v4(next).unwrap().state, TaskStateV4::Cancelled);
        assert_eq!(w.settlement(camp).unwrap().stock(Resource::Wood), 10);
        assert!(w.valid());
    }
    #[test]
    fn directed_task_priority_and_supply_phases_use_owned_ledger() {
        let (mut w, camp) = camp();
        let low = w.post_supply_v4(1, camp, Resource::Fiber, 3, 1).unwrap();
        let high = w.post_supply_v4(1, camp, Resource::Wood, 2, 100).unwrap();
        assert_ne!(low, high);
        assert_eq!(
            w.post_supply_v4(1, camp, Resource::Wood, 1, 90),
            Err(V3Error::Invalid)
        );
        // Canonical member's plan chooses practical supplies; run deterministic
        // actual daily scheduler and observe a delivery/owned-stock change.
        let before = w.gathered[Resource::Wood.index()];
        for _ in 0..120 {
            w.advance(1, u32::MAX).unwrap();
            assert!(w.valid());
            if w.task_v4(high).unwrap().state == TaskStateV4::Completed {
                break;
            }
        }
        let t = w.task_v4(high).unwrap();
        assert_eq!(t.state, TaskStateV4::Completed);
        assert_eq!(t.progress, 2);
        assert!(w.settlement(camp).unwrap().stock(Resource::Wood) >= 2);
        assert!(w.gathered[Resource::Wood.index()] >= before + 2);
        let raw = w.to_json().unwrap();
        let copy = WorldV3::from_json(&raw).unwrap();
        assert_eq!(copy.hash().unwrap(), w.hash().unwrap());
    }
    #[test]
    fn no_duplicate_worker_or_dead_worker_can_survive_snapshot() {
        // Isolate lease invariants using a matching entity and active task;
        // real lifecycle transition removes it even without a day boundary.
        let mut w = WorldV3::synthetic_region_v4(17, 4).unwrap();
        let camp = w.establish_settlement(1, "Camp").unwrap();
        let id = w.post_supply_v4(1, camp, Resource::Wood, 4, 80).unwrap();
        let other = w.post_supply_v4(1, camp, Resource::Stone, 4, 80).unwrap();
        let b = w.tasks_v4.as_mut().unwrap();
        b.tasks.get_mut(&id).unwrap().workers.insert(1);
        b.leases.insert(
            1,
            WorkerLease {
                actor: 1,
                task: id,
                accepted_day: 0,
                expiry_day: LEASE_DAYS,
                phase: WorkerPhase::Acquire,
                failures: 0,
            },
        );
        assert!(w.valid());
        let mut bad = w.clone();
        bad.tasks_v4
            .as_mut()
            .unwrap()
            .tasks
            .get_mut(&other)
            .unwrap()
            .workers
            .insert(1);
        assert!(WorldV3::from_json(&bad.to_json().unwrap()).is_err());
        w.retire_synthetic(1).unwrap();
        assert!(w.worker_v4(1).is_none());
        assert!(w.task_v4(id).unwrap().workers.is_empty());
        assert!(w.valid());
    }
    #[test]
    fn progressed_v3_project_migration_preserves_reservation_and_labor() {
        let mut w = WorldV3::canonical(7);
        let c = w.establish_settlement(1, "Camp").unwrap();
        for (r, n) in [
            (Resource::Wood, 10),
            (Resource::Stone, 4),
            (Resource::Fiber, 2),
        ] {
            w.gather(1, r, n).unwrap();
            w.deposit(1, c, r, n).unwrap();
        }
        w.propose_structure(1, c, StructureKind::BasicShelter)
            .unwrap();
        w.advance(3, u32::MAX).unwrap();
        let old = w.settlement(c).unwrap().project().unwrap().completed_work();
        let gathered = w.gathered;
        let consumed = w.consumed;
        w.enable_v4().unwrap();
        assert_eq!(w.tasks_v4().next().unwrap().progress, old);
        assert_eq!(w.gathered, gathered);
        assert_eq!(w.consumed, consumed);
        assert!(w.valid());
    }
}

#[cfg(test)]
mod integrity_tests {
    use super::*;
    #[test]
    fn forged_missing_active_construction_task_rejected() {
        let mut w = WorldV3::canonical_v4(7);
        let id = w.establish_settlement(1, "Camp").unwrap();
        for (r, n) in [
            (Resource::Wood, 10),
            (Resource::Stone, 4),
            (Resource::Fiber, 2),
        ] {
            w.gather(1, r, n).unwrap();
            w.deposit(1, id, r, n).unwrap();
        }
        w.propose_structure(1, id, StructureKind::BasicShelter)
            .unwrap();
        assert!(w.valid());
        let b = w.tasks_v4.as_mut().unwrap();
        b.tasks.clear();
        b.local.clear();
        b.next_id = 1;
        let rehashed = w.to_json().unwrap();
        assert!(WorldV3::from_json(&rehashed).is_err());
    }
}
