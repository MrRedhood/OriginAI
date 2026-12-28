//! Spatial-11 optional autonomous local settlement choices and persistent site
//! vacancy lifecycle. Reuses existing settlement membership/stock/structures;
//! no extra people, teleportation, forced departure, or erased historical site.
use super::settlements::MAX_SETTLEMENTS;
use super::*;
const VACANT_DAYS: u32 = 30;
const CHOICE_PERIOD: u32 = 7;
const FOUNDING_STOCK: u32 = 4;

fn days_to_review(actor: u64, day: u32) -> u32 {
    let period = u64::from(CHOICE_PERIOD);
    let phase = (actor % period + u64::from(day) % period) % period;
    // Today's review runs before gathering. A missed review costs a full cycle.
    CHOICE_PERIOD - phase as u32
}

fn reserve_target(actor: u64, day: u32) -> u32 {
    // One unit is eaten or drunk after gathering, including on this day.
    // Keep a short buffer for the second gather even when review is imminent.
    FOUNDING_STOCK + days_to_review(actor, day).max(3)
}

const MIN_SPACING: i32 = 4;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SettlementLifecycleV11 {
    Occupied,
    Vacant,
    Abandoned,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettlementLifecycleRecordV11 {
    // None for inherited sites whose original establishment date isn't known.
    pub founded_day: Option<u32>,
    pub autonomous_founder: bool,
    // For inherited empty sites this means observed empty since migration day.
    pub empty_since: Option<u32>,
    pub abandoned_since: Option<u32>,
    pub last_abandoned_day: Option<u32>,
    pub last_reoccupied_day: Option<u32>,
    pub abandonments: u32,
    pub reoccupations: u32,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettlementAutonomyV11 {
    enabled: bool,
    #[serde(default, skip_serializing_if = "cognition_v4::is_false")]
    camp_reserves: bool,
    sites: BTreeMap<u64, SettlementLifecycleRecordV11>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettlementLifecycleInfoV11 {
    pub settlement: u64,
    pub status: SettlementLifecycleV11,
    pub residents: u32,
    pub record: SettlementLifecycleRecordV11,
}
impl SettlementAutonomyV11 {
    fn valid(&self, w: &WorldV3, latest: u32) -> bool {
        if self.sites.len() > w.settlements.len()
            || (self.camp_reserves && (!self.enabled || w.spatial_version() != 20))
        {
            return false;
        }
        for (&id, r) in &self.sites {
            let Some(s) = w.settlements.get(&id) else {
                return false;
            };
            let empty = s.members().next().is_none();
            if r.empty_since.is_some() != empty
                || r.autonomous_founder && r.founded_day.is_none()
                || r.abandonments > latest / VACANT_DAYS
                || r.abandonments.checked_sub(r.reoccupations)
                    != Some(u32::from(r.abandoned_since.is_some()))
                || (r.abandonments > 0) != r.last_abandoned_day.is_some()
                || (r.reoccupations > 0) != r.last_reoccupied_day.is_some()
            {
                return false;
            }
            for date in [
                r.founded_day,
                r.empty_since,
                r.abandoned_since,
                r.last_abandoned_day,
                r.last_reoccupied_day,
            ]
            .into_iter()
            .flatten()
            {
                if date > latest || r.founded_day.is_some_and(|d| date < d) {
                    return false;
                }
            }
            if let Some(d) = r.abandoned_since {
                if !r
                    .empty_since
                    .is_some_and(|start| d >= start.saturating_add(VACANT_DAYS))
                    || r.last_abandoned_day != Some(d)
                    || r.last_reoccupied_day.is_some_and(|p| p > d)
                {
                    return false;
                }
            } else if r
                .last_abandoned_day
                .zip(r.last_reoccupied_day)
                .is_some_and(|(a, b)| a > b)
            {
                return false;
            }
        }
        // All observed empty sites must have an actual vacancy record. Occupied
        // legacy sites may have no record until a lifecycle transition occurs.
        w.settlements
            .iter()
            .all(|(id, s)| s.members().next().is_some() || self.sites.contains_key(id))
    }
}
impl WorldV3 {
    pub fn canonical_v11(seed: u64) -> Self {
        let mut w = Self::canonical_v10(seed);
        w.enable_v11().expect("new canonical boundary");
        w
    }
    pub fn synthetic_region_v11(seed: u64, count: usize) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_v10(seed, count)?;
        w.enable_v11()?;
        Ok(w)
    }
    pub fn synthetic_region_with_record_limit_v11(
        seed: u64,
        count: usize,
        limit: u32,
    ) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_with_record_limit_v10(seed, count, limit)?;
        w.enable_v11()?;
        Ok(w)
    }
    pub fn enable_v11(&mut self) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.spatial_version() != 10 {
            return Err(V3Error::Invalid);
        }
        let mut b = SettlementAutonomyV11::default();
        // Establish no fictional founding/abandonment date when importing.
        // Existing empty sites are observed empty now, not retroactively.
        for (&id, s) in &self.settlements {
            if s.members().next().is_none() {
                b.sites.insert(
                    id,
                    SettlementLifecycleRecordV11 {
                        empty_since: Some(self.day),
                        ..Default::default()
                    },
                );
            }
        }
        self.settlement_autonomy_v11 = Some(b);
        Ok(())
    }
    pub fn set_settlement_autonomy_v11(&mut self, enabled: bool) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        let b = self
            .settlement_autonomy_v11
            .as_mut()
            .ok_or(V3Error::Invalid)?;
        b.enabled = enabled;
        if !enabled {
            b.camp_reserves = false;
        }
        Ok(())
    }
    /// Permit a larger harvest only when the planner independently selects
    /// Supplies. No site, membership, resource, or NPC intent is assigned.
    pub fn set_camp_reserves(&mut self, enabled: bool) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.pending_days != 0 {
            return Err(V3Error::Busy);
        }
        if self.spatial_version() != 20 || (enabled && self.settlement_autonomy_v11() != Some(true))
        {
            return Err(V3Error::Invalid);
        }
        self.settlement_autonomy_v11
            .as_mut()
            .ok_or(V3Error::Invalid)?
            .camp_reserves = enabled;
        Ok(())
    }

    pub fn camp_reserves(&self) -> bool {
        self.settlement_autonomy_v11
            .as_ref()
            .is_some_and(|b| b.camp_reserves)
    }

    pub fn settlement_autonomy_v11(&self) -> Option<bool> {
        Some(self.settlement_autonomy_v11.as_ref()?.enabled)
    }
    pub fn settlement_lifecycle_v11(&self, id: u64) -> Option<SettlementLifecycleInfoV11> {
        let b = self.settlement_autonomy_v11.as_ref()?;
        let s = self.settlements.get(&id)?;
        let residents = s.members().count() as u32;
        let record = b.sites.get(&id).cloned().unwrap_or_default();
        let status = if residents > 0 {
            SettlementLifecycleV11::Occupied
        } else if record.abandoned_since.is_some() {
            SettlementLifecycleV11::Abandoned
        } else {
            SettlementLifecycleV11::Vacant
        };
        Some(SettlementLifecycleInfoV11 {
            settlement: id,
            status,
            residents,
            record,
        })
    }
    pub(super) fn validate_settlement_autonomy_v11(&self, latest: u32) -> bool {
        self.settlement_autonomy_v11
            .as_ref()
            .is_none_or(|b| self.cargo_v10.is_some() && b.valid(self, latest))
    }
    pub(super) fn record_settlement_founded_v11(&mut self, id: u64, day: u32, autonomous: bool) {
        if let Some(b) = &mut self.settlement_autonomy_v11 {
            b.sites.insert(
                id,
                SettlementLifecycleRecordV11 {
                    founded_day: Some(day),
                    autonomous_founder: autonomous,
                    ..Default::default()
                },
            );
        }
    }
    pub(super) fn record_settlement_vacant_v11(&mut self, id: u64, day: u32) {
        if let Some(b) = &mut self.settlement_autonomy_v11 {
            b.sites
                .entry(id)
                .or_default()
                .empty_since
                .get_or_insert(day);
        }
    }
    pub(super) fn record_settlement_occupied_v11(&mut self, id: u64, day: u32) {
        let Some(r) = self
            .settlement_autonomy_v11
            .as_mut()
            .and_then(|b| b.sites.get_mut(&id))
        else {
            return;
        };
        if r.abandoned_since.take().is_some() {
            r.reoccupations = r
                .reoccupations
                .checked_add(1)
                .expect("one reoccupation per 30-day abandonment");
            r.last_reoccupied_day = Some(day);
        }
        r.empty_since = None;
    }
    /// Called during existing persisted per-settlement phase, not a new global scan.
    pub(super) fn settlement_lifecycle_tick_v11(&mut self, id: u64, day: u32) {
        if self.settlement_autonomy_v11.is_none() {
            return;
        }
        if self.settlements[&id].members().next().is_some() {
            self.record_settlement_occupied_v11(id, day);
            return;
        }
        self.record_settlement_vacant_v11(id, day);
        let r = self
            .settlement_autonomy_v11
            .as_mut()
            .unwrap()
            .sites
            .get_mut(&id)
            .unwrap();
        if r.abandoned_since.is_none()
            && r.empty_since
                .is_some_and(|start| day >= start.saturating_add(VACANT_DAYS))
        {
            r.abandoned_since = Some(day);
            r.last_abandoned_day = Some(day);
            r.abandonments = r
                .abandonments
                .checked_add(1)
                .expect("bounded simulation days");
        }
    }
    fn camp_conditions(&self, a: &Entity, day: u32) -> bool {
        let pos = a.position;
        let known = [Resource::Food, Resource::Water].into_iter().all(|r| {
            a.mind.knowledge().iter().any(|f| {
                f.kind == FactKind::Resource(r)
                    && f.position.chunk() == pos.chunk()
                    && f.confidence >= 55
                    && day.saturating_sub(f.last_day) <= 30
            })
        });
        if !known {
            return false;
        }
        let terrain = terrain_for(self.seed, pos.chunk());
        let weather = weather_for(self.seed, pos.chunk(), day);
        matches!(
            terrain,
            Terrain::Plains | Terrain::Forest | Terrain::Hills | Terrain::Coast
        ) && !weather.drought
            && !weather.storm
            && weather.exposure_damage(false) < 4
    }

    // A voluntary camp reserve is a feasible local activity, not a forced
    // purpose or permission. The ordinary survival loop remains authoritative.
    fn can_prepare_camp(&self, actor: u64, day: u32) -> bool {
        let a = &self.entities[&actor];
        self.camp_reserves()
            && a.life == Life::Alive
            && a.species == SpeciesId::Human
            && !self.minor_v5(actor)
            && !self.memberships.contains_key(&actor)
            && a.destination.is_none()
            && !self.migrating_v4(actor)
            && !self.barter_engaged_v10(actor)
            && a.health >= 65
            && a.fatigue <= 60
            && a.hunger == 0
            && a.thirst == 0
            && !a.medical.needs_treatment()
            && self.camp_conditions(a, day)
    }

    // Visible reserve deficit for the native utility scorer. The personal
    // stock of the scarcer resource, not the sum of both inventories, matters.
    // Only already-known accessible local stock may motivate a camp reserve.
    // A healthy actor can still independently choose another activity.
    pub(super) fn camp_reserve_pressure(&self, actor: u64, day: u32) -> u8 {
        if !self.can_prepare_camp(actor, day) {
            return 0;
        }
        let a = &self.entities[&actor];
        let target = reserve_target(actor, day);
        let food = a.inventory(Resource::Food);
        let water = a.inventory(Resource::Water);
        let scarce = if water < food {
            Resource::Water
        } else {
            Resource::Food
        };
        let missing = target.saturating_sub(food.min(water));
        if missing == 0 || self.inventory_space_v6(actor) < 2 {
            return 0;
        }
        // Current modified chunk stocks come from real past harvests. A
        // conservative bound leaves a local buffer for daily subsistence and
        // the unchanged founding site's >=12 units per resource requirement.
        let Some(chunk) = self.chunks.get(&a.position.chunk().key()) else {
            return 0;
        };
        if chunk.available[scarce.index()] < u64::from(missing) + 12
            || chunk.available[Resource::Food.index()] < 12
            || chunk.available[Resource::Water.index()] < 12
        {
            return 0;
        }
        // Bounded preference bonus (0–100); strong when one reserve remains
        // nearly empty, diminishes as the actor approaches their target.
        (100 * missing / target) as u8
    }

    // Two alternating gathering days and a later site decision must be
    // possible after subsistence. Keep the current-cell reserve bounded.
    pub(super) fn supplies_batch(&self, actor: u64, r: Resource, day: u32) -> u32 {
        let a = &self.entities[&actor];
        if !self.can_prepare_camp(actor, day) {
            return 1;
        }
        reserve_target(actor, day)
            .saturating_sub(a.inventory(r))
            .min(self.inventory_space_v6(actor))
            .max(1)
    }

    /// Actual optional autonomous actor decision. Existing migration and
    /// diplomacy continue independently; no automatically assigned membership.
    /// Position and individual resource/knowledge are actual authoritative data.
    pub(super) fn consider_settlement_autonomy_v11(&mut self, actor: u64, day: u32) {
        if !self
            .settlement_autonomy_v11
            .as_ref()
            .is_some_and(|b| b.enabled)
            || days_to_review(actor, day) != CHOICE_PERIOD
            || self.memberships.contains_key(&actor)
            || self.migrating_v4(actor)
            || self.expedition_active_v8(actor)
            || self.cargo_active_v10(actor)
            || self.barter_engaged_v10(actor)
        {
            return;
        }
        let a = &self.entities[&actor];
        if a.life != Life::Alive
            || a.species != SpeciesId::Human
            || self.minor_v5(actor)
            || a.destination.is_some()
            || a.health < 35
            || a.fatigue > 75
        {
            return;
        }
        let pos = a.position;
        let p = a.mind.personality();
        // A local occupied settlement requires an actual adult host present at
        // the same cell who independently accepts. An abandoned (not briefly
        // vacant) site may be resettled by the willing visitor; no owner remains.
        if let Some(id) = self.spatial_index.settlement_at(pos) {
            let source_chance = (u64::from(p.cooperation) + u64::from(p.sociability)) / 2;
            if mix(self.seed ^ actor.rotate_left(17) ^ u64::from(day) ^ id) % 100 >= source_chance {
                return;
            }
            let occupied = self.settlements[&id].members().next().is_some();
            let permitted = if occupied {
                self.spatial_index.neighbor(pos, actor).is_some_and(|host| {
                    let h = &self.entities[&host];
                    self.memberships.get(&host) == Some(&id)
                        && h.life == Life::Alive
                        && h.species == SpeciesId::Human
                        && !self.minor_v5(host)
                        && h.health >= 40
                        && mix(self.seed
                            ^ host.rotate_left(21)
                            ^ actor.rotate_left(9)
                            ^ u64::from(day))
                            % 100
                            < u64::from(h.mind.personality().cooperation)
                })
            } else {
                self.settlement_autonomy_v11
                    .as_ref()
                    .and_then(|b| b.sites.get(&id))
                    .is_some_and(|r| r.abandoned_since.is_some())
            };
            if permitted {
                let _ = self.invite_member_at_v11(id, actor, day);
            }
            return;
        }
        // Founding an unsheltered new site is harder than joining: require
        // personal surplus, current local observations, usable terrain/weather,
        // and no existing site within a four-cell (400 m) Manhattan radius.
        if self.settlements.len() >= MAX_SETTLEMENTS
            || a.health < 65
            || a.fatigue > 60
            || a.hunger > 0
            || a.thirst > 0
            || a.inventory(Resource::Food) < FOUNDING_STOCK
            || a.inventory(Resource::Water) < FOUNDING_STOCK
        {
            return;
        }
        if !self.camp_conditions(a, day) {
            return;
        }
        for dx in -MIN_SPACING..=MIN_SPACING {
            for dy in -MIN_SPACING..=MIN_SPACING {
                if dx.abs() + dy.abs() > MIN_SPACING {
                    continue;
                }
                let check = Position {
                    x: pos.x + dx,
                    y: pos.y + dy,
                };
                if check.valid() && self.spatial_index.settlement_at(check).is_some() {
                    return;
                }
            }
        }
        // Bounded actual local stock check only for already-known resources.
        let chance =
            (u64::from(p.independence) + u64::from(p.ambition) + u64::from(p.patience)) / 3;
        if mix(self.seed
            ^ actor.rotate_left(25)
            ^ u64::from(day)
            ^ u64::from(pos.x as u32).rotate_left(7)
            ^ u64::from(pos.y as u32))
            % 100
            >= chance
        {
            return;
        }
        let Ok(chunk) = self.query_chunk(pos.chunk()) else {
            return;
        };
        if chunk.available[Resource::Food.index()] < 12
            || chunk.available[Resource::Water.index()] < 12
        {
            return;
        }
        let name = format!("Camp-{}", self.next_settlement_id);
        let _ = self.establish_settlement_at_v11(actor, &name, day, true);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fill(w: &mut WorldV3, id: u64) {
        for r in [Resource::Food, Resource::Water] {
            if w.entity(id)
                .is_some_and(|e| e.life() == Life::Alive && e.inventory(r) < 5)
            {
                let _ = w.gather(id, r, 8);
            }
        }
    }
    #[test]
    fn actual_autonomous_founding_requires_owned_resources_local_knowledge_and_real_consent() {
        for seed in 1..128 {
            let mut w = WorldV3::synthetic_region_v11(seed, 6).unwrap();
            assert_eq!(w.settlement_autonomy_v11(), Some(false));
            assert_eq!(w.settlements().count(), 0);
            let pos = w.entity(6).unwrap().position();
            // Actor6's ordinary scheduled day is day1; actual harvest records
            // local Food/Water knowledge and individually owned reserves.
            if w.gather(6, Resource::Food, 8).is_err() || w.gather(6, Resource::Water, 8).is_err() {
                continue;
            }
            let mut disabled = w.clone();
            disabled.advance(1, u32::MAX).unwrap();
            assert_eq!(disabled.settlements().count(), 0);
            w.set_settlement_autonomy_v11(true).unwrap();
            let mut replay = WorldV3::from_json(&w.to_json().unwrap()).unwrap();
            w.advance(1, u32::MAX).unwrap();
            replay.advance(1, 1).unwrap();
            replay.advance(0, u32::MAX).unwrap();
            assert_eq!(w.hash().unwrap(), replay.hash().unwrap());
            let Some(site) = w.memberships.get(&6).copied() else {
                continue;
            };
            let info = w.settlement_lifecycle_v11(site).unwrap();
            assert_eq!(w.settlements().count(), 1);
            assert_eq!(w.population_size(), 6);
            assert_eq!(w.settlement(site).unwrap().position(), pos);
            assert_eq!(info.status, SettlementLifecycleV11::Occupied);
            assert!(info.record.autonomous_founder);
            assert_eq!(info.record.founded_day, Some(1));
            assert_eq!(info.record.abandonments, 0);
            assert!(w.valid());
            return;
        }
        panic!("no actual autonomous founding fixture with eligible adult and known supplies");
    }
    #[test]
    fn co_located_join_needs_independent_visitor_and_actual_local_host_acceptance() {
        let (mut accepted, mut refused) = (false, false);
        for seed in 1..256 {
            let mut w = WorldV3::synthetic_region_v11(seed, 5).unwrap();
            let site = w.establish_settlement(1, "Host").unwrap();
            let Ok(visitor) = w.spawn_synthetic(SpeciesId::Human, 30, Position::ORIGIN) else {
                continue;
            };
            assert_eq!(visitor, 6);
            w.set_settlement_autonomy_v11(true).unwrap();
            fill(&mut w, 1);
            fill(&mut w, visitor);
            // Stop after actual actors 1..5 have run; actor6's decision next.
            w.advance(1, 5).unwrap();
            let a = w.entity(visitor).unwrap();
            let pos = a.position();
            let Some(host) = w.spatial_index.neighbor(pos, visitor) else {
                continue;
            };
            if w.spatial_index.settlement_at(pos) != Some(site)
                || w.memberships.get(&host) != Some(&site)
                || a.destination().is_some()
            {
                continue;
            }
            let p = a.mind().personality();
            let source_chance = (u64::from(p.cooperation) + u64::from(p.sociability)) / 2;
            if mix(w.seed ^ visitor.rotate_left(17) ^ 1 ^ site) % 100 >= source_chance {
                continue;
            }
            let h = w.entity(host).unwrap();
            let willing = h.health() >= 40
                && !w.minor_v5(host)
                && mix(w.seed ^ host.rotate_left(21) ^ visitor.rotate_left(9) ^ 1) % 100
                    < u64::from(h.mind().personality().cooperation);
            let invite_ok = mix(w.seed ^ visitor ^ 0x3f09_1e76_724d_8ae4) % 100 >= 20;
            if a.health() < 35 || a.fatigue() > 75 {
                continue;
            }
            w.advance(0, 1).unwrap();
            if willing && invite_ok {
                assert_eq!(w.memberships.get(&visitor), Some(&site));
                accepted = true;
            } else if !willing {
                assert!(!w.memberships.contains_key(&visitor));
                refused = true;
            }
            assert_eq!(w.settlements().count(), 1);
            assert!(w.valid());
            if accepted && refused {
                break;
            }
        }
        assert!(accepted, "no real local accepting host/visitor fixture");
        assert!(refused, "no real independent host refusal fixture");
    }
    #[test]
    fn actual_empty_site_becomes_abandoned_and_is_voluntarily_reoccupied_without_stock_or_id_loss()
    {
        for seed in 1..128 {
            let mut w = WorldV3::synthetic_region_v11(seed, 10).unwrap();
            let site = w.establish_settlement(1, "Original site").unwrap();
            if w.gather(1, Resource::Wood, 8).is_err() {
                continue;
            }
            w.deposit(1, site, Resource::Wood, 8).unwrap();
            w.leave_settlement(1).unwrap();
            assert_eq!(
                w.settlement_lifecycle_v11(site).unwrap().status,
                SettlementLifecycleV11::Vacant
            );
            assert_eq!(
                w.settlement_lifecycle_v11(site).unwrap().record.empty_since,
                Some(0)
            );
            for _ in 0..29 {
                let living: Vec<_> = w
                    .entities()
                    .filter(|e| e.life() == Life::Alive)
                    .map(Entity::id)
                    .collect();
                for actor in living {
                    fill(&mut w, actor);
                }
                w.advance(1, u32::MAX).unwrap();
                if w.game_over() {
                    break;
                }
            }
            if w.completed_day() != 29 || w.game_over() {
                continue;
            }
            assert_eq!(
                w.settlement_lifecycle_v11(site).unwrap().status,
                SettlementLifecycleV11::Vacant
            );
            w.advance(1, u32::MAX).unwrap();
            if w.completed_day() != 30 || w.game_over() {
                continue;
            }
            let abandoned = w.settlement_lifecycle_v11(site).unwrap();
            assert_eq!(abandoned.status, SettlementLifecycleV11::Abandoned);
            assert_eq!(abandoned.record.abandoned_since, Some(30));
            assert_eq!(abandoned.record.abandonments, 1);
            assert_eq!(w.settlement(site).unwrap().stock(Resource::Wood), 8);
            // Explicit synthetic test visitor (not canonical population mutation).
            // Actor11's normal consideration day is day31.
            let Ok(visitor) = w.spawn_synthetic(SpeciesId::Human, 30, Position::ORIGIN) else {
                continue;
            };
            if visitor != 11 {
                continue;
            }
            fill(&mut w, visitor);
            w.set_settlement_autonomy_v11(true).unwrap();
            let mut restored = WorldV3::from_json(&w.to_json().unwrap()).unwrap();
            w.advance(1, u32::MAX).unwrap();
            restored.advance(1, 1).unwrap();
            restored.advance(0, u32::MAX).unwrap();
            assert_eq!(w.hash().unwrap(), restored.hash().unwrap());
            if w.memberships.get(&visitor) != Some(&site) {
                continue;
            }
            let info = w.settlement_lifecycle_v11(site).unwrap();
            assert_eq!(info.status, SettlementLifecycleV11::Occupied);
            assert_eq!(info.record.founded_day, Some(0));
            assert!(!info.record.autonomous_founder);
            assert_eq!(info.record.abandonments, 1);
            assert_eq!(info.record.reoccupations, 1);
            assert_eq!(info.record.last_abandoned_day, Some(30));
            assert_eq!(info.record.last_reoccupied_day, Some(31));
            assert_eq!(w.settlement(site).unwrap().name(), "Original site");
            assert_eq!(w.settlement(site).unwrap().stock(Resource::Wood), 8);
            assert_eq!(
                w.settlements()
                    .filter(|s| s.position() == Position::ORIGIN)
                    .count(),
                1
            );
            assert!(w.valid());
            return;
        }
        panic!("no actual willing synthetic visitor reoccupation fixture");
    }
    #[test]
    fn inherited_empty_site_does_not_invent_prior_vacancy_or_founder_date() {
        let mut old = WorldV3::synthetic_region_v10(7, 4).unwrap();
        let site = old.establish_settlement(1, "Old site").unwrap();
        old.leave_settlement(1).unwrap();
        old.advance(5, u32::MAX).unwrap();
        let hash = old.hash().unwrap();
        let bytes = old.to_json().unwrap();
        old.enable_v11().unwrap();
        let r = old.settlement_lifecycle_v11(site).unwrap();
        assert_eq!(r.status, SettlementLifecycleV11::Vacant);
        assert_eq!(r.record.founded_day, None);
        assert_eq!(r.record.empty_since, Some(5));
        assert_eq!(r.record.abandonments, 0);
        assert_eq!(WorldV3::from_json(&bytes).unwrap().hash().unwrap(), hash);
        assert!(old.valid());
        let bad = old
            .settlement_autonomy_v11
            .as_mut()
            .unwrap()
            .sites
            .get_mut(&site)
            .unwrap();
        bad.abandonments = u32::MAX;
        assert!(!old.valid());
        assert!(WorldV3::from_json(&old.to_json().unwrap()).is_err());
    }
}

#[cfg(test)]
mod provisioning {
    use super::*;

    #[test]
    fn camp_preparation_is_opt_in_local_and_versioned() {
        let mut legacy = WorldV3::canonical_v19(1);
        legacy.set_settlement_autonomy_v11(true).unwrap();
        assert_eq!(legacy.set_camp_reserves(true), Err(V3Error::Invalid));
        legacy
            .settlement_autonomy_v11
            .as_mut()
            .unwrap()
            .camp_reserves = true;
        assert!(WorldV3::from_json(&legacy.to_json().unwrap()).is_err());

        let mut w = WorldV3::canonical_v20(1);
        let old = w.hash().unwrap();
        assert_eq!(w.set_camp_reserves(true), Err(V3Error::Invalid));
        w.set_settlement_autonomy_v11(true).unwrap();
        w.set_camp_reserves(true).unwrap();
        assert_eq!(w.supplies_batch(1, Resource::Food, 1), 1);
        assert_eq!(w.entity(1).unwrap().inventory(Resource::Food), 0);
        w.set_settlement_autonomy_v11(false).unwrap();
        assert!(!w.camp_reserves());
        assert_eq!(old, w.hash().unwrap());
    }

    #[test]
    fn provisioning_covers_the_next_review_for_every_phase() {
        for actor in [1, 6, 7, 12345, u64::MAX] {
            for day in 1..=CHOICE_PERIOD {
                let days = days_to_review(actor, day);
                assert!((1..=CHOICE_PERIOD).contains(&days));
                let review = u128::from(actor) + u128::from(day + days);
                assert!(review.is_multiple_of(u128::from(CHOICE_PERIOD)));
                let target = reserve_target(actor, day);
                assert!(target - days >= FOUNDING_STOCK);
                assert!(target <= FOUNDING_STOCK + CHOICE_PERIOD);
            }
        }
        assert_eq!(days_to_review(6, 1), 7);
        assert_eq!(days_to_review(6, 7), 1);
    }

    #[test]
    fn canonical_founders_prepare_and_establish_camp_without_starting_supplies() {
        for seed in [12345, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11] {
            let mut w = WorldV3::canonical_v20(seed);
            assert_eq!(w.get_living_humans(), 5);
            assert_eq!(w.settlements().count(), 0);
            assert!(w
                .entities()
                .all(|e| e.inventory(Resource::Food) == 0 && e.inventory(Resource::Water) == 0));
            w.set_settlement_autonomy_v11(true).unwrap();
            w.set_camp_reserves(true).unwrap();
            assert_eq!(w.camp_reserve_pressure(1, 0), 0);
            let mut split = w.clone();
            w.advance(30, u32::MAX).unwrap();
            assert!(w.settlements().count() > 0, "seed {seed}: no camp");
            assert!(w.settlements().all(|s| w
                .settlement_lifecycle_v11(s.id())
                .unwrap()
                .record
                .autonomous_founder));
            assert!(w.valid());
            split.advance(30, 3).unwrap();
            let mut replay = WorldV3::from_compact_v20(&split.to_compact_v20().unwrap()).unwrap();
            while replay.pending_days() > 0 {
                replay.advance(0, 31).unwrap();
            }
            assert_eq!(w.hash().unwrap(), replay.hash().unwrap(), "seed {seed}");
        }
    }

    #[test]
    fn camp_reserves_require_actual_unassisted_founding() {
        let mut w = WorldV3::synthetic_region_v20(12345, 1000).unwrap();
        w.set_settlement_autonomy_v11(true).unwrap();
        let mut control = w.clone();
        w.set_camp_reserves(true).unwrap();
        let mut split = w.clone();
        w.advance(30, u32::MAX).unwrap();
        control.advance(30, u32::MAX).unwrap();
        let sites = w.settlements().count();
        assert!(sites > control.settlements().count());
        assert!(w.settlements().all(|s| w
            .settlement_lifecycle_v11(s.id())
            .unwrap()
            .record
            .autonomous_founder));
        assert!(w.valid());
        split.advance(30, 1234).unwrap();
        assert_eq!(split.set_camp_reserves(false), Err(V3Error::Busy));
        let mut loaded = WorldV3::from_compact_v20(&split.to_compact_v20().unwrap()).unwrap();
        assert!(loaded.camp_reserves());
        while loaded.pending_days() > 0 {
            loaded.advance(0, 843).unwrap();
        }
        assert_eq!(w.hash().unwrap(), loaded.hash().unwrap());
    }
}
