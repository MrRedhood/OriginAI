//! One opt-in ephemeral presentation observer. Records only committed
//! movement assignments in the actor step, never routes or inferred history.
use super::*;

pub(crate) const COMMITTED_MOVEMENT_V1_CELLS: usize = 13;

#[derive(Clone, Copy, Debug)]
pub(crate) struct CommittedMovementV1 {
    pub(crate) actor: u64,
    pub(crate) day: u32,
    pub(crate) count: usize,
    pub(crate) cells: [Position; COMMITTED_MOVEMENT_V1_CELLS],
}

impl CommittedMovementV1 {
    fn at(actor: u64, day: u32, start: Position) -> Self {
        let mut cells = [Position::ORIGIN; COMMITTED_MOVEMENT_V1_CELLS];
        cells[0] = start;
        Self {
            actor,
            day,
            count: 1,
            cells,
        }
    }

    /// Called only after the real position assignment has committed.
    /// Presentation overflow or a broken edge must never fail a world step.
    pub(super) fn record(&mut self, position: Position) {
        if self.count == 0
            || self.count >= COMMITTED_MOVEMENT_V1_CELLS
            || !position.valid()
            || position.distance(self.cells[self.count - 1]) != 1
        {
            self.count = 0;
            return;
        }
        self.cells[self.count] = position;
        self.count += 1;
    }
}

#[derive(Clone, Debug)]
pub(super) struct MovementObserverV1 {
    actor: u64,
    latest: Option<CommittedMovementV1>,
}

impl WorldV3 {
    /// Presentation subscription only. Disarm is always safe, including a
    /// pending day. Arm only at a completed idle boundary to avoid partial
    /// movement histories. Same-ID arm is idempotent.
    pub(crate) fn observe_movement_v1(&mut self, actor: u64) -> Result<(), V3Error> {
        if actor == 0 {
            self.movement_observer_v1 = None;
            return Ok(());
        }
        if self.pending_days != 0 || self.cursor.is_some() {
            return Err(V3Error::Busy);
        }
        if self.entity(actor).is_none_or(|e| e.life() != Life::Alive) {
            return Err(V3Error::Invalid);
        }
        if self
            .movement_observer_v1
            .as_ref()
            .is_none_or(|o| o.actor != actor)
        {
            self.movement_observer_v1 = Some(MovementObserverV1 {
                actor,
                latest: None,
            });
        }
        Ok(())
    }

    pub(super) fn begin_movement_observation_v1(
        &self,
        actor: u64,
        day: u32,
        start: Position,
    ) -> Option<CommittedMovementV1> {
        self.movement_observer_v1
            .as_ref()
            .filter(|o| o.actor == actor)
            .map(|_| CommittedMovementV1::at(actor, day, start))
    }

    pub(super) fn commit_movement_observation_v1(&mut self, trace: Option<CommittedMovementV1>) {
        if let Some(trace) = trace {
            if let Some(o) = self
                .movement_observer_v1
                .as_mut()
                .filter(|o| o.actor == trace.actor)
            {
                o.latest = (trace.count > 0).then_some(trace);
            }
        }
    }

    pub(super) fn discard_movement_observation_v1(&mut self, actor: u64) {
        if self
            .movement_observer_v1
            .as_ref()
            .is_some_and(|o| o.actor == actor)
        {
            self.movement_observer_v1 = None;
        }
    }

    /// Only the latest completed observed actor step, not historical replay.
    pub(crate) fn committed_movement_v1(
        &self,
        actor: u64,
    ) -> Result<&CommittedMovementV1, V3Error> {
        if self.pending_days != 0 || self.cursor.is_some() {
            return Err(V3Error::Busy);
        }
        let e = self
            .entity(actor)
            .filter(|e| e.life() == Life::Alive)
            .ok_or(V3Error::Invalid)?;
        let trace = self
            .movement_observer_v1
            .as_ref()
            .filter(|o| o.actor == actor)
            .and_then(|o| o.latest.as_ref())
            .filter(|t| {
                t.actor == actor
                    && t.day == self.day
                    && (1..=COMMITTED_MOVEMENT_V1_CELLS).contains(&t.count)
            })
            .ok_or(V3Error::Invalid)?;
        let occupied = &trace.cells[..trace.count];
        if occupied.last().copied() != Some(e.position())
            || occupied.iter().any(|p| !p.valid())
            || occupied.windows(2).any(|p| p[0].distance(p[1]) != 1)
        {
            return Err(V3Error::Invalid);
        }
        Ok(trace)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actual_observer_is_ephemeral_and_death_discards_it() {
        let mut observed = WorldV3::synthetic_region_v20(20261227, 5).unwrap();
        let mut control = observed.clone();
        observed.observe_movement_v1(1).unwrap();
        assert_eq!(observed.hash().unwrap(), control.hash().unwrap());
        assert!(observed.committed_movement_v1(1).is_err());
        // Internal life-state fixture, not a new player death command.
        observed.finish_life(1, Life::Dead).unwrap();
        control.finish_life(1, Life::Dead).unwrap();
        assert!(observed.movement_observer_v1.is_none());
        assert!(observed.committed_movement_v1(1).is_err());
        assert!(observed.observe_movement_v1(1).is_err());
        assert_eq!(observed.hash().unwrap(), control.hash().unwrap());
    }

    #[test]
    fn presentation_overflow_discards_only_trace() {
        let mut trace = CommittedMovementV1::at(1, 1, Position::ORIGIN);
        for x in 1..=12 {
            trace.record(Position { x, y: 0 });
        }
        assert_eq!(trace.count, COMMITTED_MOVEMENT_V1_CELLS);
        trace.record(Position { x: 13, y: 0 });
        assert_eq!(trace.count, 0);
        let mut broken = CommittedMovementV1::at(1, 1, Position::ORIGIN);
        broken.record(Position { x: 2, y: 1 });
        assert_eq!(broken.count, 0);
    }
}
