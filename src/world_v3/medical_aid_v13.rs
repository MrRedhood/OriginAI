//! Fictional game simulation only. Voluntary adult-to-adult local assistance
//! uses one already-owned abstract Medicine and the existing treatment update.
//! No clinical parameters, diagnosis, professional licensing or minor consent.
use super::*;
const RETAINED_EVENTS: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MedicalAidEventV13 {
    pub id: u64,
    pub day: u32,
    pub donor: u64,
    pub patient: u64,
    pub position: Position,
    pub donor_before: u32,
    pub injury_before: u8,
    pub illness_before: u8,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MedicalDonorV13 {
    pub donated: u64,
    pub last_day: u32,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MedicalAidV13 {
    started_day: u32,
    baseline_consumed: u64,
    total: u64,
    pub(super) donors: BTreeMap<u64, MedicalDonorV13>,
    pub(super) recent: VecDeque<MedicalAidEventV13>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MedicalAidSummaryV13 {
    pub total: u64,
    pub donors: u32,
    pub oldest_event: u64,
    pub newest_event: u64,
    pub retained: u32,
}
pub(super) struct PreparedMedicalAidV13 {
    event: MedicalAidEventV13,
    donor: MedicalDonorV13,
}
impl WorldV3 {
    pub fn enable_v13(&mut self) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.pending_days != 0 {
            return Err(V3Error::Busy);
        }
        if self.medical_aid_v13.is_some() {
            return Ok(());
        }
        if self.spatial_version() != 12 {
            return Err(V3Error::Invalid);
        }
        self.medical_aid_v13 = Some(MedicalAidV13 {
            started_day: self.day,
            baseline_consumed: self.consumed[Resource::Medicine.index()],
            total: 0,
            donors: BTreeMap::new(),
            recent: VecDeque::new(),
        });
        Ok(())
    }
    pub fn canonical_v13(seed: u64) -> Self {
        let mut w = Self::canonical_v12(seed);
        w.enable_v13().expect("arrival");
        w
    }
    pub fn synthetic_region_v13(seed: u64, count: usize) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_v12(seed, count)?;
        w.enable_v13()?;
        Ok(w)
    }
    pub fn synthetic_region_with_record_limit_v13(
        seed: u64,
        count: usize,
        limit: u32,
    ) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_with_record_limit_v12(seed, count, limit)?;
        w.enable_v13()?;
        Ok(w)
    }
    pub fn medical_aid_summary_v13(&self) -> Option<MedicalAidSummaryV13> {
        let b = self.medical_aid_v13.as_ref()?;
        Some(MedicalAidSummaryV13 {
            total: b.total,
            donors: b.donors.len() as u32,
            oldest_event: b.recent.front().map_or(0, |e| e.id),
            newest_event: b.recent.back().map_or(0, |e| e.id),
            retained: b.recent.len() as u32,
        })
    }
    pub fn medical_aid_event_v13(&self, id: u64) -> Option<&MedicalAidEventV13> {
        let b = self.medical_aid_v13.as_ref()?;
        let offset = id.checked_sub(b.recent.front()?.id)?;
        b.recent.get(usize::try_from(offset).ok()?)
    }
    pub fn medical_donor_v13(&self, id: u64) -> Option<MedicalDonorV13> {
        self.medical_aid_v13.as_ref()?.donors.get(&id).copied()
    }
    fn eligible_patient_v13(&self, patient: u64, day: u32) -> bool {
        let Some(b) = &self.medical_aid_v13 else {
            return false;
        };
        day > b.started_day
            && self.entities.get(&patient).is_some_and(|p| {
                p.life == Life::Alive
                    && p.species == SpeciesId::Human
                    && p.age_years >= 18
                    && p.health > 0
                    && p.medical.needs_treatment()
                    && p.inventory(Resource::Medicine) == 0
            })
            && self.inventory_space_v6(patient) > 0
    }
    // Independently computed willingness; no order can overwrite either
    // outcome. Values are personality-based game parameters, not medicine.
    fn relationship_trust_v13(&self, actor: u64, peer: u64) -> u8 {
        self.entities[&actor]
            .cognition_v4()
            .and_then(|c| c.relationships.iter().find(|r| r.peer == peer))
            .map_or(
                self.entities[&actor].mind.personality().trust_disposition,
                |r| r.trust,
            )
    }
    fn willingness_v13(&self, patient: u64, donor: u64, day: u32) -> (bool, bool) {
        let p = self.entities[&patient].mind.personality();
        let d = self.entities[&donor].mind.personality();
        let patient_trust = u16::from(self.relationship_trust_v13(patient, donor));
        let donor_trust = u16::from(self.relationship_trust_v13(donor, patient));
        let patient_score =
            (patient_trust + u16::from(p.sociability) + u16::from(100 - p.independence)) / 3;
        let patient_score = (patient_score + 15).min(95);
        let donor_score = (u16::from(d.empathy) + u16::from(d.cooperation) + donor_trust) / 3;
        let p_roll = mix(self.seed
            ^ patient.rotate_left(11)
            ^ donor.rotate_left(37)
            ^ u64::from(day)
            ^ 0x75a0_a2c7_e342_2f01)
            % 100;
        let d_roll = mix(self.seed
            ^ donor.rotate_left(7)
            ^ patient.rotate_left(41)
            ^ u64::from(day)
            ^ 0xb5da_d89c_123a_7711)
            % 100;
        (
            p_roll < u64::from(patient_score),
            d_roll < u64::from(donor_score.min(95)),
        )
    }
    fn eligible_donor_v13(&self, patient: u64, donor: u64, day: u32) -> bool {
        let Some(b) = &self.medical_aid_v13 else {
            return false;
        };
        patient != donor
            && self.entities.get(&donor).is_some_and(|d| {
                d.life == Life::Alive
                    && d.species == SpeciesId::Human
                    && d.age_years >= 18
                    && d.position == self.entities[&patient].position
                    && d.health >= 60
                    && d.hunger == 0
                    && d.thirst == 0
                    && d.fatigue <= 70
                    && !d.medical.needs_treatment()
                    && d.inventory(Resource::Medicine) >= 2
            })
            && b.donors.get(&donor).is_none_or(|r| r.last_day < day)
    }
    pub(super) fn choose_medical_aid_v13(&self, patient: u64, day: u32) -> Option<u64> {
        if !self.eligible_patient_v13(patient, day) {
            return None;
        }
        let p = self.entities[&patient].position;
        let pivot =
            1 + mix(self.seed ^ patient.rotate_left(19) ^ u64::from(day) ^ 0x4950_4d03_d5ac_1efa)
                % self.next_id;
        self.spatial_index
            .family_candidates(p, patient, pivot)
            .into_iter()
            .find(|&donor| {
                self.eligible_donor_v13(patient, donor, day)
                    && self.willingness_v13(patient, donor, day) == (true, true)
            })
    }
    // Pure preflight immediately before treatment. No persistent reservation
    // and no donor stock mutation if an intervening decision changed conditions.
    pub(super) fn prepare_medical_aid_v13(
        &self,
        patient: u64,
        donor: u64,
        day: u32,
    ) -> Result<Option<PreparedMedicalAidV13>, V3Error> {
        if !self.eligible_patient_v13(patient, day)
            || !self.eligible_donor_v13(patient, donor, day)
            || self.willingness_v13(patient, donor, day) != (true, true)
        {
            return Ok(None);
        }
        let b = self.medical_aid_v13.as_ref().unwrap();
        let id = b.total.checked_add(1).ok_or(V3Error::Overflow)?;
        let donated = b
            .donors
            .get(&donor)
            .map_or(0, |r| r.donated)
            .checked_add(1)
            .ok_or(V3Error::Overflow)?;
        self.consumed[Resource::Medicine.index()]
            .checked_add(1)
            .ok_or(V3Error::Overflow)?;
        let p = &self.entities[&patient];
        let d = &self.entities[&donor];
        Ok(Some(PreparedMedicalAidV13 {
            event: MedicalAidEventV13 {
                id,
                day,
                donor,
                patient,
                position: p.position,
                donor_before: d.inventory(Resource::Medicine),
                injury_before: p.medical.injury(),
                illness_before: p.medical.illness(),
            },
            donor: MedicalDonorV13 {
                donated,
                last_day: day,
            },
        }))
    }
    /// The caller has already computed an existing HealthState treatment
    /// result and checked consumption. Transfer one owned unit immediately
    /// and consume it in this same handoff; the caller already checked the
    /// total and computed the health update. No event is recorded before
    /// the actual consumption ledger is committed. Social effects follow.
    pub(super) fn commit_medical_aid_v13(
        &mut self,
        p: PreparedMedicalAidV13,
        consumed_after: u64,
    ) -> MedicalAidEventV13 {
        let e = p.event;
        let i = Resource::Medicine.index();
        self.entities
            .get_mut(&e.donor)
            .expect("prepared donor")
            .inventory[i] -= 1;
        let patient = self.entities.get_mut(&e.patient).expect("prepared patient");
        patient.inventory[i] += 1;
        patient.inventory[i] -= 1;
        self.consumed[i] = consumed_after;
        let b = self.medical_aid_v13.as_mut().expect("prepared book");
        b.total = e.id;
        b.donors.insert(e.donor, p.donor);
        if b.recent.len() == RETAINED_EVENTS {
            b.recent.pop_front();
        }
        b.recent.push_back(e);
        e
    }
    pub(super) fn validate_medical_aid_v13(&self, latest: u32) -> bool {
        let Some(b) = &self.medical_aid_v13 else {
            return true;
        };
        if self.inundation_v12.is_none()
            || b.started_day > self.day
            || b.donors.len() > self.entities.len()
            || self.consumed[Resource::Medicine.index()]
                .checked_sub(b.baseline_consumed)
                .is_none_or(|n| n < b.total)
            || b.recent.len() != b.total.min(RETAINED_EVENTS as u64) as usize
        {
            return false;
        }
        let mut sum = 0u64;
        for (&actor, r) in &b.donors {
            if self
                .entities
                .get(&actor)
                .is_none_or(|e| e.species != SpeciesId::Human || e.age_years < 18)
                || r.last_day <= b.started_day
                || r.last_day > latest
                || r.donated == 0
                || r.donated > u64::from(r.last_day - b.started_day)
            {
                return false;
            }
            let Some(next) = sum.checked_add(r.donated) else {
                return false;
            };
            sum = next;
        }
        if sum != b.total {
            return false;
        }
        let mut donor_days = BTreeSet::new();
        let mut patient_days = BTreeSet::new();
        let mut previous_day = b.started_day;
        let mut retained_by_donor: BTreeMap<u64, (u64, u32)> = BTreeMap::new();
        for (n, event) in b.recent.iter().enumerate() {
            if event.id != b.total - b.recent.len() as u64 + 1 + n as u64
                || event.day <= b.started_day
                || event.day < previous_day
                || event.day > latest
                || event.donor == event.patient
                || !event.position.valid()
                || self
                    .terrain_at(event.position.chunk())
                    .travel_cost()
                    .is_none()
                || !(2..=INVENTORY_CAPACITY).contains(&event.donor_before)
                || event.injury_before > 100
                || event.illness_before > 100
                || event.injury_before.max(event.illness_before) < 24
                || self.entities.get(&event.patient).is_none_or(|e| {
                    e.species != SpeciesId::Human
                        || e.age_years < 18
                        || e.last_update < event.day
                        || (e.last_update == event.day && !e.medical.last_effects().medicine_used)
                })
                || self
                    .entities
                    .get(&event.donor)
                    .is_none_or(|d| d.life != Life::Alive && d.last_update < event.day)
                || b.donors
                    .get(&event.donor)
                    .is_none_or(|r| r.last_day < event.day)
                || !donor_days.insert((event.donor, event.day))
                || !patient_days.insert((event.patient, event.day))
            {
                return false;
            }
            let retained = retained_by_donor.entry(event.donor).or_default();
            retained.0 += 1;
            retained.1 = event.day;
            previous_day = event.day;
        }
        let full_history = b.total <= RETAINED_EVENTS as u64;
        for (&id, r) in &b.donors {
            if let Some(&(count, last_day)) = retained_by_donor.get(&id) {
                if r.last_day != last_day
                    || r.donated < count
                    || (full_history && r.donated != count)
                {
                    return false;
                }
            } else if full_history || b.recent.front().is_none_or(|e| r.last_day > e.day) {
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
    fn medical_aid_upgrade_requires_empty_pending_queue_and_completed_boundary() {
        let mut old = WorldV3::synthetic_region_v12(7, 4).unwrap();
        let p = old.advance(2, 0).unwrap();
        assert_eq!(p.pending_days, 2);
        assert!(old.cursor.is_none());
        let hash = old.hash().unwrap();
        assert_eq!(old.enable_v13(), Err(V3Error::Busy));
        assert_eq!(old.hash().unwrap(), hash);
        assert!(matches!(
            migrate_to_v13(&old.to_compact_v12().unwrap()),
            Err(MigrationV13Error::UnsafeBoundary)
        ));
        old.advance(0, u32::MAX).unwrap();
        assert_eq!(old.pending_days(), 0);
        old.enable_v13().unwrap();
        assert!(old.valid());
    }
    #[test]
    fn medical_aid_activation_cannot_claim_uncompleted_cursor_day() {
        let mut w = WorldV3::synthetic_region_v13(7, 4).unwrap();
        let p = w.advance(1, 1).unwrap();
        assert_eq!(p.in_progress_day, Some(1));
        assert_eq!(w.completed_day(), 0);
        w.medical_aid_v13.as_mut().unwrap().started_day = 1;
        assert!(WorldV3::from_json(&w.to_json().unwrap()).is_err());
    }
}
