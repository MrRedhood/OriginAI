//! Deterministic local environment for OriginAI model v3.
//! All values are game-balancing parameters, not scientific/climatological claims.
use crate::world_v3::{terrain_for, ChunkCoord, Terrain, CHUNK_SIDE, WORLD_LIMIT};
use serde::{Deserialize, Serialize};

const DAYS_PER_YEAR: i32 = 365;
const WEATHER_PERIOD: u32 = 16;
const DROUGHT_PERIOD_DAYS: u32 = WEATHER_PERIOD * 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Weather {
    pub temperature_deci_c: i16,
    pub rainfall_mm: u16,
    pub wind_kmh: u16,
    pub drought: bool,
    pub storm: bool,
    pub heat_exposure: u8,
    pub cold_exposure: u8,
}

fn mix(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

fn regional(seed: u64, chunk: ChunkCoord) -> u64 {
    let region = ChunkCoord {
        x: chunk.x.div_euclid(5),
        y: chunk.y.div_euclid(5),
    };
    mix(seed ^ region.key() ^ 0x1776_6355_8cc1_ab4f)
}

fn drought_pattern(seed: u64, c: ChunkCoord, terrain: Terrain) -> (u32, u32) {
    let phase = (regional(seed, c) % u64::from(DROUGHT_PERIOD_DAYS)) as u32;
    let span = match terrain {
        Terrain::Desert => WEATHER_PERIOD * 4,
        Terrain::Plains | Terrain::Hills | Terrain::Mountains => WEATHER_PERIOD,
        Terrain::Forest | Terrain::Coast => WEATHER_PERIOD / 2,
        Terrain::Rivers | Terrain::Lakes | Terrain::Wetlands => WEATHER_PERIOD / 4,
        Terrain::Unmapped => 0,
    };
    (phase, span)
}
fn dry_prefix(day_exclusive: u32, phase: u32, span: u32) -> u64 {
    // Count dry days among [0, day_exclusive) using a phased periodic pulse.
    // O(1), no scanning inactive days and no dependence on refresh order.
    fn prefix(n: u64, span: u64) -> u64 {
        let period = u64::from(DROUGHT_PERIOD_DAYS);
        n / period * span + (n % period).min(span)
    }
    let p = u64::from(phase);
    prefix(u64::from(day_exclusive) + p, u64::from(span)) - prefix(p, u64::from(span))
}
pub fn drought_days(seed: u64, c: ChunkCoord, start_inclusive: u32, end_exclusive: u32) -> u64 {
    drought_days_for_terrain(
        seed,
        c,
        terrain_for(seed, c),
        start_inclusive,
        end_exclusive,
    )
}
pub(crate) fn drought_days_for_terrain(
    seed: u64,
    c: ChunkCoord,
    terrain: Terrain,
    start_inclusive: u32,
    end_exclusive: u32,
) -> u64 {
    if end_exclusive <= start_inclusive {
        return 0;
    }
    let (phase, span) = drought_pattern(seed, c, terrain);
    dry_prefix(end_exclusive, phase, span) - dry_prefix(start_inclusive, phase, span)
}

/// Weather generated on demand for each region/day; local terrain modifies exposure.
/// Days begin at 1 during simulation. Day 0 is also queryable.
pub fn weather_for(seed: u64, c: ChunkCoord, day: u32) -> Weather {
    weather_for_terrain(seed, c, day, terrain_for(seed, c))
}
pub(crate) fn weather_for_terrain(seed: u64, c: ChunkCoord, day: u32, terrain: Terrain) -> Weather {
    let region = regional(seed, c);
    let local_day = mix(region ^ u64::from(day) ^ 0x1104_2c7d_71bd_9ba8);
    let (phase, span) = drought_pattern(seed, c, terrain);
    let drought =
        (u64::from(day) + u64::from(phase)) % u64::from(DROUGHT_PERIOD_DAYS) < u64::from(span);
    // Simplified equatorial-to-polar latitudinal gradient with a hemispheric shift.
    let max_chunk = WORLD_LIMIT / CHUNK_SIDE;
    let latitude = c.y.unsigned_abs().min(max_chunk as u32);
    let polar = (latitude as i64 * 420 / i64::from(max_chunk)) as i32;
    let offset = if c.y < 0 { 182 } else { 0 };
    let d = ((day % DAYS_PER_YEAR as u32) as i32 + offset).rem_euclid(DAYS_PER_YEAR);
    let triangular = 182 - (d - 182).abs();
    let seasonal = (triangular - 91) * (40 + polar / 2) / 91;
    let terrain_delta = match terrain {
        Terrain::Mountains => -90,
        Terrain::Hills => -25,
        Terrain::Desert => 90,
        Terrain::Forest => -15,
        Terrain::Wetlands => -12,
        _ => 0,
    };
    let daily = (local_day % 57) as i32 - 28;
    let temp = (260 - polar + seasonal + terrain_delta + daily + if drought { 24 } else { 0 })
        .clamp(-750, 650) as i16;
    let storm = !drought && (local_day >> 8).is_multiple_of(37);
    let rainfall_mm = if drought {
        0
    } else if storm {
        30 + ((local_day >> 16) % 51) as u16
    } else {
        match terrain {
            Terrain::Desert => ((local_day >> 21) % 4) as u16,
            Terrain::Forest | Terrain::Wetlands | Terrain::Coast => ((local_day >> 21) % 14) as u16,
            _ => ((local_day >> 21) % 9) as u16,
        }
    };
    let wind_kmh = if storm {
        55 + ((local_day >> 32) % 41) as u16
    } else {
        3 + ((local_day >> 32) % 25) as u16
    };
    let heat = ((i32::from(temp) - 315).max(0) / 5).min(100) as u8;
    let cold = ((40 - i32::from(temp)).max(0) / 5).min(100) as u8;
    Weather {
        temperature_deci_c: temp,
        rainfall_mm,
        wind_kmh,
        drought,
        storm,
        heat_exposure: heat,
        cold_exposure: cold,
    }
}

impl Weather {
    pub fn travel_penalty(self) -> u8 {
        u8::from(self.storm) * 2
            + u8::from(self.heat_exposure >= 20 || self.cold_exposure >= 20)
            + u8::from(self.rainfall_mm >= 35)
    }
    pub fn exposure_damage(self, sheltered: bool) -> u8 {
        let exposure = self.heat_exposure.max(self.cold_exposure) / 20;
        let danger = exposure.saturating_add(u8::from(self.storm) * 2);
        if sheltered {
            danger / 3
        } else {
            danger
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_weather_is_seeded_spatial_and_seasonal() {
        let a = ChunkCoord { x: -50, y: 1000 };
        let b = ChunkCoord { x: 90, y: 450_000 };
        assert_eq!(weather_for(42, a, 80), weather_for(42, a, 80));
        assert_ne!(weather_for(42, a, 80), weather_for(42, b, 80));
        assert_ne!(weather_for(42, a, 80), weather_for(42, a, 260));
        assert_ne!(weather_for(42, a, 80), weather_for(43, a, 80));
    }
    #[test]
    fn dryness_prefix_matches_exact_days_without_refresh_order() {
        for seed in [0, 7, 41, u64::MAX] {
            let c = ChunkCoord { x: -15, y: 60 };
            let actual = (1..=365)
                .filter(|&d| weather_for(seed, c, d).drought)
                .count() as u64;
            assert_eq!(drought_days(seed, c, 1, 366), actual);
            assert_eq!(
                drought_days(seed, c, 1, 366),
                drought_days(seed, c, 1, 25) + drought_days(seed, c, 25, 366)
            );
        }
    }
    #[test]
    fn storms_and_temperature_affect_costs() {
        let severe = Weather {
            temperature_deci_c: 455,
            rainfall_mm: 75,
            wind_kmh: 90,
            drought: false,
            storm: true,
            heat_exposure: 28,
            cold_exposure: 0,
        };
        assert_eq!(severe.travel_penalty(), 4);
        assert!(severe.exposure_damage(false) > severe.exposure_damage(true));
    }
}
