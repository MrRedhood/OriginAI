//! Read-only exact JSON byte attribution and bounded compact preflight.
//! Sizes describe serialized values, not heap allocation or Android RSS.
use super::*;
use serde::Serialize;
use std::io::{self, Write};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompactPreflightV9 {
    Fits(CompactMetricsV4),
    RawLimit,
    CompressedLimit,
    OtherLimit,
    EncodingFailure,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FootprintV9 {
    pub total_records: u32,
    pub living_records: u32,
    pub ready_births: u32,
    pub record_limit: u32,
    pub raw_limit: u64,
    pub compact_limit: u64,
    pub full_snapshot_json_bytes: u64,
    // Exact JSON bytes of the named value, including its local punctuation.
    // Excludes top-level key and separators; not individually additive to full.
    pub entity_map_bytes: u64,
    pub living_entity_value_bytes: u64,
    pub historical_entity_value_bytes: u64,
    pub living_index_bytes: u64,
    pub chunk_map_bytes: u64,
    pub settlement_map_bytes: u64,
    pub membership_map_bytes: u64,
    pub cognition_tasks_bytes: u64,
    pub aggregation_bytes: u64,
    pub human_profiles_bytes: u64,
    pub pregnancies_bytes: u64,
    pub economy_bytes: u64,
    pub governance_bytes: u64,
    pub science_bytes: u64,
    pub transport_bytes: u64,
    pub resilience_bytes: u64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FootprintV10 {
    pub base: FootprintV9,
    pub cargo_book_bytes: u64,
    pub record_budget_bytes: u64,
    pub living_limit: u32,
    pub lifetime_reserve_opted_in: bool,
}
pub type CompactPreflightV10 = CompactPreflightV9;
#[derive(Default)]
struct CountSink(u64);
impl Write for CountSink {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        self.0 = self
            .0
            .checked_add(b.len() as u64)
            .ok_or_else(|| io::Error::other("JSON byte count overflow"))?;
        Ok(b.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
fn measure(value: &impl Serialize) -> Result<u64, V3Error> {
    let mut sink = CountSink::default();
    serde_json::to_writer(&mut sink, value).map_err(|_| V3Error::BadSave)?;
    Ok(sink.0)
}
fn optional<T: Serialize>(value: &Option<T>) -> Result<u64, V3Error> {
    value.as_ref().map_or(Ok(0), measure)
}
impl WorldV3 {
    /// O(records + serialized state), for benchmark/debug use; no state mutation,
    /// retained JSON or automatic execution on each simulation tick.
    pub fn footprint_v9(&self) -> Result<FootprintV9, V3Error> {
        self.footprint_for_version(9)
    }
    pub fn footprint_v10(&self) -> Result<FootprintV10, V3Error> {
        let base = self.footprint_for_version(10)?;
        let budget = self.record_capacity_v10();
        Ok(FootprintV10 {
            base,
            cargo_book_bytes: optional(&self.cargo_v10)?,
            record_budget_bytes: optional(&self.record_budget_v10)?,
            living_limit: budget.living_limit,
            lifetime_reserve_opted_in: budget.opted_in,
        })
    }
    fn footprint_for_version(&self, version: u32) -> Result<FootprintV9, V3Error> {
        if self.spatial_version() != version {
            return Err(V3Error::Invalid);
        }
        let mut living_entity_value_bytes = 0u64;
        let mut historical_entity_value_bytes = 0u64;
        for e in self.entities.values() {
            let n = measure(e)?;
            let total = if e.life() == Life::Alive {
                &mut living_entity_value_bytes
            } else {
                &mut historical_entity_value_bytes
            };
            *total = total.checked_add(n).ok_or(V3Error::Overflow)?;
        }
        let ready_births = self
            .pregnancies_v5()
            .filter(|p| p.status == PregnancyStatusV5::Ready)
            .count();
        Ok(FootprintV9 {
            total_records: self.population_size() as u32,
            living_records: self.get_living_entities() as u32,
            ready_births: ready_births as u32,
            record_limit: self.lifetime_record_limit_v10() as u32,
            raw_limit: MAX_RAW_COMPACT_BYTES_V4,
            compact_limit: MAX_COMPACT_BYTES_V4 as u64,
            full_snapshot_json_bytes: measure(&SnapshotV3Ref {
                version,
                state: self,
                hash: self.hash()?,
            })?,
            entity_map_bytes: measure(&self.entities)?,
            living_entity_value_bytes,
            historical_entity_value_bytes,
            living_index_bytes: measure(&self.living)?,
            chunk_map_bytes: measure(&self.chunks)?,
            settlement_map_bytes: measure(&self.settlements)?,
            membership_map_bytes: measure(&self.memberships)?,
            cognition_tasks_bytes: optional(&self.tasks_v4)?,
            aggregation_bytes: optional(&self.aggregation_v4)?,
            human_profiles_bytes: optional(&self.humans_v5)?,
            pregnancies_bytes: optional(&self.pregnancy_v5)?,
            economy_bytes: optional(&self.economy_v6)?,
            governance_bytes: optional(&self.governance_v7)?,
            science_bytes: optional(&self.science_v8)?,
            transport_bytes: optional(&self.transport_v8)?,
            resilience_bytes: optional(&self.resilience_v9)?,
        })
    }
    /// Actual compact writer run into discard sink, preserving the exact codec,
    /// bounds and canonical state; does not allocate a retained compressed blob.
    pub fn compact_preflight_v9(&self) -> Result<CompactPreflightV9, V3Error> {
        self.compact_preflight_for_version(9)
    }
    pub fn compact_preflight_v10(&self) -> Result<CompactPreflightV10, V3Error> {
        self.compact_preflight_for_version(10)
    }
    fn compact_preflight_for_version(&self, version: u32) -> Result<CompactPreflightV9, V3Error> {
        if self.spatial_version() != version {
            return Err(V3Error::Invalid);
        }
        let mut sink = io::sink();
        let written = match version {
            9 => self.write_compact_v9(&mut sink),
            10 => self.write_compact_v10(&mut sink),
            _ => return Err(V3Error::Invalid),
        };
        Ok(match written {
            Ok(m) => CompactPreflightV9::Fits(m),
            Err(e) if e.kind() == io::ErrorKind::FileTooLarge => {
                let message = e.to_string();
                if message.starts_with("compact raw") {
                    CompactPreflightV9::RawLimit
                } else if message.starts_with("compact compressed") {
                    CompactPreflightV9::CompressedLimit
                } else {
                    CompactPreflightV9::OtherLimit
                }
            }
            Err(_) => CompactPreflightV9::EncodingFailure,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn footprint_exact_snapshot_counts_historical_records_and_does_not_mutate_world() {
        let mut w = WorldV3::synthetic_region_v9(7, 5).unwrap();
        w.retire_synthetic(1).unwrap();
        w.advance(3, u32::MAX).unwrap();
        let hash = w.hash().unwrap();
        let bytes = w.to_json().unwrap();
        let f = w.footprint_v9().unwrap();
        assert_eq!(f.total_records, 5);
        assert_eq!(f.living_records, 4);
        assert_eq!(f.ready_births, 0);
        assert!(f.historical_entity_value_bytes > 0 && f.living_entity_value_bytes > 0);
        assert!(f.entity_map_bytes > f.living_entity_value_bytes + f.historical_entity_value_bytes);
        assert_eq!(f.full_snapshot_json_bytes, bytes.len() as u64);
        assert!(f.human_profiles_bytes > 0 && f.pregnancies_bytes > 0 && f.resilience_bytes > 0);
        let CompactPreflightV9::Fits(metrics) = w.compact_preflight_v9().unwrap() else {
            panic!("small fixture fits")
        };
        assert_eq!(metrics.raw_bytes, bytes.len() as u64);
        assert_eq!(
            metrics.container_bytes,
            w.to_compact_v9().unwrap().len() as u64
        );
        assert_eq!(hash, w.hash().unwrap());
    }
}

#[cfg(test)]
mod v10_tests {
    use super::*;
    #[test]
    fn v10_exact_footprint_reports_explicit_synthetic_reserve_and_codec_bytes() {
        let mut w = WorldV3::synthetic_region_with_record_limit_v10(7, 5, 110_000).unwrap();
        w.advance(1, u32::MAX).unwrap();
        let h = w.hash().unwrap();
        let f = w.footprint_v10().unwrap();
        let bytes = w.to_json().unwrap();
        assert_eq!(f.base.full_snapshot_json_bytes, bytes.len() as u64);
        assert_eq!(f.base.record_limit, 110_000);
        assert_eq!(f.living_limit, 100_000);
        assert!(f.lifetime_reserve_opted_in && f.cargo_book_bytes > 0 && f.record_budget_bytes > 0);
        let CompactPreflightV10::Fits(m) = w.compact_preflight_v10().unwrap() else {
            panic!("small fixture fits")
        };
        assert_eq!(m.raw_bytes, bytes.len() as u64);
        assert_eq!(m.container_bytes, w.to_compact_v10().unwrap().len() as u64);
        assert_eq!(h, w.hash().unwrap());
    }
}
