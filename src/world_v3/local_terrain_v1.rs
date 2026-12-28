//! Opt-in, immutable bounded native terrain source from a trusted local
//! OriginFall sampler. No network/callbacks, no physical resource transfer.
//! Class acceptance attests sampled native cell centres, not unsampled
//! subcell river crossings or real-world traversability.
use super::*;

pub const MAX_LOCAL_TERRAIN_CHUNKS: usize = 9;
const EXPANDED_CHUNKS: usize = 25;
pub const MAX_LOCAL_TERRAIN_BYTES: usize = 256 * 1024;
const PER_CHUNK: usize = (CHUNK_SIDE * CHUNK_SIDE) as usize;
const MAX_RADIUS: i32 = 1280;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocalTerrainChunkV1 {
    pub x: i32,
    pub y: i32,
    /// Row-major y,x over the 32×32 native cell centres.
    /// code = water*16 + biome (OriginFall exact enum).
    pub samples: Vec<u8>,
    pub classification: Terrain,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocalTerrainContractV1 {
    pub schema: u32,
    pub native_seed_u64: String,
    pub planet_seed: String,
    pub atlas_sha256: String,
    pub environment_sha256: String,
    pub generator_revision: u32,
    pub environment_revision: u32,
    pub flora_revision: u32,
    pub flora_contract: String,
    pub latitude_prad: i64,
    pub longitude_prad: i64,
    pub radius_cells: i32,
    pub sample_day: u32,
    /// Strictly lexicographically ordered: at most nine schema-1 or exactly 25 schema-2 chunks.
    pub chunks: Vec<LocalTerrainChunkV1>,
    /// Schema 2 only: exact schema-1 receipt identity. Omitted from v1 bytes.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present_parent"
    )]
    pub parent_sha256: Option<String>,
}

// Absence is the legacy encoding; explicit null was never a valid v1 field.
fn present_parent<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    String::deserialize(d).map(Some)
}

/// Deliberate semantic crosswalk of only conservative obvious class families.
/// Ocean/saline/mixed/unsupported never become native freshwater stock.
fn sample_class(code: u8) -> Option<Terrain> {
    let (water, biome) = (code / 16, code % 16);
    if biome > 14 || water > 4 {
        return None;
    }
    Some(match water {
        0 => match biome {
            1..=3 => Terrain::Forest,
            4 => Terrain::Plains, // dry grassland: same coarse balancing family
            6 => Terrain::Desert,
            9 => Terrain::Mountains,
            11 => Terrain::Wetlands,
            12 => Terrain::Coast,
            _ => Terrain::Unmapped,
        },
        1 => Terrain::Rivers,
        2 if biome == 14 => Terrain::Lakes,
        // No native salt/ocean stock/traversal model. Never alias them.
        2..=4 => Terrain::Unmapped,
        _ => unreachable!(),
    })
}
fn classification(samples: &[u8]) -> Option<Terrain> {
    if samples.len() != PER_CHUNK {
        return None;
    }
    let first = sample_class(samples[0])?;
    let mut homogeneous = true;
    for &s in samples {
        homogeneous &= sample_class(s)? == first;
    }
    Some(if homogeneous {
        first
    } else {
        Terrain::Unmapped
    })
}
fn hash_text(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
impl LocalTerrainContractV1 {
    pub fn parse(bytes: &[u8]) -> Result<Self, V3Error> {
        Self::parse_schema(bytes, 1)
    }
    pub fn parse_expansion_v2(bytes: &[u8]) -> Result<Self, V3Error> {
        Self::parse_schema(bytes, 2)
    }
    fn parse_schema(bytes: &[u8], schema: u32) -> Result<Self, V3Error> {
        if bytes.is_empty() || bytes.len() > MAX_LOCAL_TERRAIN_BYTES {
            return Err(V3Error::Capacity);
        }
        let c: Self = serde_json::from_slice(bytes).map_err(|_| V3Error::Invalid)?;
        let seed = c
            .native_seed_u64
            .parse::<u64>()
            .map_err(|_| V3Error::Invalid)?;
        if c.schema != schema || !c.valid(seed) {
            return Err(V3Error::Invalid);
        }
        Ok(c)
    }
    pub(super) fn valid(&self, seed: u64) -> bool {
        if !matches!(self.schema, 1 | 2)
            || self.native_seed_u64 != seed.to_string()
            || !self
                .planet_seed
                .parse::<i64>()
                .is_ok_and(|s| s.to_string() == self.planet_seed)
            || !hash_text(&self.atlas_sha256)
            || !hash_text(&self.environment_sha256)
            || self.generator_revision != 1
            || self.environment_revision != 1
            || self.flora_revision > 2
            || (self.flora_revision == 0 && !self.flora_contract.is_empty())
            || (self.flora_revision > 0 && !hash_text(&self.flora_contract))
            || self.sample_day != 0
            || self.latitude_prad.unsigned_abs() >= 1_570_796_316_794
            || !(-3_141_592_653_589..=3_141_592_653_589).contains(&self.longitude_prad)
            || !(1..=MAX_RADIUS).contains(&self.radius_cells)
            || self.chunks.is_empty()
            || (self.schema == 1
                && (self.parent_sha256.is_some() || self.chunks.len() > MAX_LOCAL_TERRAIN_CHUNKS))
            || (self.schema == 2
                && (self.chunks.len() != EXPANDED_CHUNKS
                    || self.radius_cells != 192
                    || !self.parent_sha256.as_deref().is_some_and(hash_text)))
        {
            return false;
        }
        let radius2 = i64::from(self.radius_cells).pow(2);
        let mut prior = None;
        for c in &self.chunks {
            let pos = ChunkCoord { x: c.x, y: c.y };
            if !pos.valid()
                || prior.is_some_and(|p| p >= pos)
                || classification(&c.samples) != Some(c.classification)
            {
                return false;
            }
            prior = Some(pos);
            // Every sampled centre lies in the same bounded immutable frame.
            for x in [
                i64::from(c.x) * i64::from(CHUNK_SIDE),
                i64::from(c.x) * i64::from(CHUNK_SIDE) + 31,
            ] {
                for y in [
                    i64::from(c.y) * i64::from(CHUNK_SIDE),
                    i64::from(c.y) * i64::from(CHUNK_SIDE) + 31,
                ] {
                    if x * x + y * y > radius2 {
                        return false;
                    }
                }
            }
        }
        if self.schema == 2 {
            // One exact 5×5 chart; never fill omitted, mixed or unsupported cells.
            if self
                .chunks
                .iter()
                .zip((-2..=2).flat_map(|x| (-2..=2).map(move |y| (x, y))))
                .any(|(c, (x, y))| (c.x, c.y) != (x, y))
            {
                return false;
            }
            let parent = self.parent_v1();
            if !parent.full_dry_v1()
                || !parent.valid(seed)
                || parent.source_hash().ok().as_ref() != self.parent_sha256.as_ref()
                || !self.chunks.iter().any(|c| {
                    ((c.x.abs() == 2 && c.y.abs() <= 1) || (c.y.abs() == 2 && c.x.abs() <= 1))
                        && c.classification.travel_cost().is_some()
                })
            {
                return false;
            }
        }
        // Canonical arrival remains five founders at zero, never relocate.
        self.terrain(Position::ORIGIN.chunk())
            .travel_cost()
            .is_some()
    }
    fn full_dry_v1(&self) -> bool {
        self.schema == 1
            && self.radius_cells == 128
            && self.chunks.len() == MAX_LOCAL_TERRAIN_CHUNKS
            && self
                .chunks
                .iter()
                .zip((-1..=1).flat_map(|x| (-1..=1).map(move |y| (x, y))))
                .all(|(c, (x, y))| {
                    (c.x, c.y) == (x, y)
                        && matches!(c.classification, Terrain::Forest | Terrain::Plains)
                })
    }
    fn parent_v1(&self) -> Self {
        let mut parent = self.clone();
        parent.schema = 1;
        parent.radius_cells = 128;
        parent.parent_sha256 = None;
        parent.chunks.retain(|c| c.x.abs() <= 1 && c.y.abs() <= 1);
        parent
    }
    pub fn terrain(&self, coord: ChunkCoord) -> Terrain {
        self.chunks
            .binary_search_by_key(&coord, |c| ChunkCoord { x: c.x, y: c.y })
            .ok()
            .map_or(Terrain::Unmapped, |i| self.chunks[i].classification)
    }
    pub fn source_hash(&self) -> Result<String, V3Error> {
        snapshot_io::hash_serializable(self)
    }
}
pub(super) fn terrain_from(
    seed: u64,
    local: Option<&LocalTerrainContractV1>,
    c: ChunkCoord,
) -> Terrain {
    local.map_or_else(|| terrain_for(seed, c), |source| source.terrain(c))
}
impl WorldV3 {
    pub(super) fn terrain_at(&self, c: ChunkCoord) -> Terrain {
        terrain_from(self.seed, self.local_terrain_v1.as_ref(), c)
    }
    pub(super) fn weather_chunk(&self, c: ChunkCoord, day: u32) -> Weather {
        crate::environment_v3::weather_for_terrain(self.seed, c, day, self.terrain_at(c))
    }
    /// Additive v20 production configuration. No change to default
    /// canonical_v20. Only the explicit schema-2 append may expand it.
    pub fn canonical_local_terrain_v1(contract: LocalTerrainContractV1) -> Result<Self, V3Error> {
        let seed = contract
            .native_seed_u64
            .parse::<u64>()
            .map_err(|_| V3Error::Invalid)?;
        if contract.schema != 1 || !contract.valid(seed) {
            return Err(V3Error::Invalid);
        }
        let mut world = Self::canonical_v20(seed);
        world.local_terrain_v1 = Some(contract);
        world.unload_cached_chunks();
        world.clear_route_cache();
        if !world.valid() {
            return Err(V3Error::BadSave);
        }
        Ok(world)
    }
    /// One explicit idle expansion of the original chart. No resource or
    /// entity mutations; the existing nine raw receipts must match exactly.
    pub fn extend_local_terrain_v2(
        &mut self,
        prior_digest: &str,
        candidate: LocalTerrainContractV1,
    ) -> Result<(), V3Error> {
        if self.pending_days != 0 || self.cursor.is_some() {
            return Err(V3Error::Busy);
        }
        let old = self.local_terrain_v1.as_ref().ok_or(V3Error::Invalid)?;
        if !old.full_dry_v1()
            || !hash_text(prior_digest)
            || old.source_hash()? != prior_digest
            || candidate.schema != 2
            || candidate.parent_sha256.as_deref() != Some(prior_digest)
            || !candidate.valid(self.seed)
            || &candidate.parent_v1() != old
        {
            return Err(V3Error::Invalid);
        }
        let old = self.local_terrain_v1.replace(candidate);
        if !self.valid() {
            self.local_terrain_v1 = old;
            return Err(V3Error::BadSave);
        }
        self.unload_cached_chunks();
        self.clear_route_cache();
        Ok(())
    }
    pub fn local_terrain_contract_v1(&self) -> Option<&LocalTerrainContractV1> {
        self.local_terrain_v1.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const ACTUAL: &[u8] = include_bytes!("../../tests/fixtures/local_terrain_actual_v1.json");
    const OCEAN: &[u8] = include_bytes!("../../tests/fixtures/local_terrain_actual_ocean_v1.json");
    const SHORE: &[u8] =
        include_bytes!("../../tests/fixtures/local_terrain_actual_shoreline_v1.json");
    fn actual() -> LocalTerrainContractV1 {
        LocalTerrainContractV1::parse(ACTUAL).unwrap()
    }
    const EXPANDED: &[u8] =
        include_bytes!("../../tests/fixtures/local_terrain_actual_expanded_v2.json");
    #[test]
    fn actual_expansion_preserves_all_authority_except_receipt() {
        let prior = actual();
        let next = LocalTerrainContractV1::parse_expansion_v2(EXPANDED).unwrap();
        let digest = prior.source_hash().unwrap();
        assert_eq!(
            digest,
            "512d384e9eacafe5633a82dbec17270d31c2ee7f8e1dfc5462c217b121b27342"
        );
        assert_eq!(
            next.source_hash().unwrap(),
            "f2d388323c922940ab6fcbba16f82e3c8ad9dacfc1490461faa14b1bd0155d94"
        );
        assert_eq!(next.parent_v1(), prior);
        assert!(LocalTerrainContractV1::parse(EXPANDED).is_err());
        assert!(WorldV3::canonical_local_terrain_v1(next.clone()).is_err());
        let mut w = WorldV3::canonical_local_terrain_v1(prior.clone()).unwrap();
        let origin = Position::ORIGIN.chunk();
        let outer = ChunkCoord { x: 2, y: 0 };
        w.gather(1, Resource::Wood, 7).unwrap();
        assert!(w.query_chunk(outer).is_err());
        assert_eq!(
            w.offer_destination(1, Position { x: 64, y: 0 }),
            Err(V3Error::NoRoute)
        );
        let pre = w.query_chunk(origin).unwrap();
        let compact = w.to_compact_v20().unwrap();
        let hash = w.hash().unwrap();
        let mut invalid = next.clone();
        invalid.chunks[12].samples[0] = if invalid.chunks[12].samples[0] == 1 {
            2
        } else {
            1
        };
        assert_eq!(
            w.extend_local_terrain_v2(&digest, invalid),
            Err(V3Error::Invalid)
        );
        assert_eq!(
            w.extend_local_terrain_v2(&"a".repeat(64), next.clone()),
            Err(V3Error::Invalid)
        );
        assert_eq!(w.hash().unwrap(), hash);
        assert_eq!(w.to_compact_v20().unwrap(), compact);
        let mut other = w.clone();
        other.advance(1, 1).unwrap();
        assert!(other.pending_days() > 0);
        let pending = other.hash().unwrap();
        assert_eq!(
            other.extend_local_terrain_v2(&digest, next.clone()),
            Err(V3Error::Busy)
        );
        assert_eq!(other.hash().unwrap(), pending);
        let mut before = serde_json::to_value(&w).unwrap();
        before.as_object_mut().unwrap().remove("local_terrain_v1");
        let modified = w.modified_chunks();
        w.extend_local_terrain_v2(&digest, next.clone()).unwrap();
        let mut after = serde_json::to_value(&w).unwrap();
        after.as_object_mut().unwrap().remove("local_terrain_v1");
        assert_eq!(before, after);
        assert_eq!(w.modified_chunks(), modified);
        assert_eq!(w.query_chunk(origin).unwrap(), pre);
        assert_eq!(w.entity(1).unwrap().inventory(Resource::Wood), 7);
        let new_chunk = w.query_chunk(outer).unwrap();
        assert_eq!(new_chunk.terrain, Terrain::Forest);
        assert_eq!(new_chunk.original, Terrain::Forest.capacities());
        assert_eq!(w.modified_chunks(), modified);
        let route = w.route(Position::ORIGIN, Position { x: 64, y: 0 }).unwrap();
        assert_eq!(route.back(), Some(&Position { x: 64, y: 0 }));
        assert!(route.iter().any(|p| p.chunk() == outer));
        assert_eq!(
            w.query_chunk(ChunkCoord { x: 3, y: 0 }),
            Err(V3Error::Invalid)
        );
        let after_hash = w.hash().unwrap();
        assert_eq!(
            w.extend_local_terrain_v2(&digest, next),
            Err(V3Error::Invalid)
        );
        assert_eq!(w.hash().unwrap(), after_hash);
        let restored = WorldV3::from_compact_v20(&w.to_compact_v20().unwrap()).unwrap();
        assert_eq!(restored.hash().unwrap(), after_hash);
        let restored = WorldV3::from_json(&w.to_json().unwrap()).unwrap();
        assert_eq!(restored.hash().unwrap(), after_hash);
        assert_eq!(
            WorldV3::from_compact_v20(&compact).unwrap().hash().unwrap(),
            hash
        );
        assert!(w.valid());
        let mut a = w.clone();
        let mut b = restored;
        a.advance(3, u32::MAX).unwrap();
        b.advance(3, 1).unwrap();
        while b.pending_days() > 0 {
            b.advance(0, 3).unwrap();
        }
        assert_eq!(a.hash().unwrap(), b.hash().unwrap());
        println!(
            "NATIVE_LOCAL_EXPANSION old={} new={} before={} after={} replay={}",
            digest,
            w.local_terrain_contract_v1()
                .unwrap()
                .source_hash()
                .unwrap(),
            hash,
            after_hash,
            a.hash().unwrap()
        );
    }
    #[test]
    fn actual_expanded_freshwater_shore_is_blocked_without_stock() {
        let old = LocalTerrainContractV1::parse(include_bytes!(
            "../../tests/fixtures/local_terrain_actual_expansion_shore_v1.json"
        ))
        .unwrap();
        let next = LocalTerrainContractV1::parse_expansion_v2(include_bytes!(
            "../../tests/fixtures/local_terrain_actual_expansion_shore_v2.json"
        ))
        .unwrap();
        let digest = old.source_hash().unwrap();
        assert_eq!(
            digest,
            "95da40314a1d3c5165f6404c5344fbd77c92756627afd976d6b563759bb46b85"
        );
        assert_eq!(
            next.source_hash().unwrap(),
            "80af09002e1742ec5375476ddf763f33f58c049894b2b76e59c31d9bfab2e96f"
        );
        let blocked = next
            .chunks
            .iter()
            .filter(|c| c.classification == Terrain::Unmapped)
            .collect::<Vec<_>>();
        assert_eq!(blocked.len(), 5);
        let freshwater = blocked
            .iter()
            .flat_map(|c| &c.samples)
            .filter(|s| **s / 16 == 2)
            .count();
        assert_eq!(freshwater, 2293);
        let mut w = WorldV3::canonical_local_terrain_v1(old).unwrap();
        w.extend_local_terrain_v2(&digest, next.clone()).unwrap();
        let hash = w.hash().unwrap();
        assert_eq!(w.modified_chunks(), 0);
        for c in blocked {
            let coord = ChunkCoord { x: c.x, y: c.y };
            assert_eq!(w.query_chunk(coord), Err(V3Error::Invalid));
            assert_eq!(
                w.offer_destination(
                    1,
                    Position {
                        x: c.x * 32,
                        y: c.y * 32
                    }
                ),
                Err(V3Error::NoRoute)
            );
        }
        assert_eq!(w.modified_chunks(), 0);
        assert_eq!(w.hash().unwrap(), hash);
        assert_eq!(
            w.query_chunk(ChunkCoord { x: 2, y: 0 }).unwrap().terrain,
            Terrain::Forest
        );
        assert_eq!(
            WorldV3::from_compact_v20(&w.to_compact_v20().unwrap())
                .unwrap()
                .hash()
                .unwrap(),
            hash
        );
        println!(
            "ACTUAL_EXPANDED_SHORE freshwater_samples={} blocked=5 state={}",
            freshwater, hash
        );
    }
    #[test]
    fn expansion_contract_rejects_wrong_shape_lineage_and_unsupported_grants() {
        let next = LocalTerrainContractV1::parse_expansion_v2(EXPANDED).unwrap();
        let mut bad = next.clone();
        bad.chunks.pop();
        assert!(!bad.valid(20261227));
        let mut bad = next.clone();
        bad.chunks[0] = bad.chunks[1].clone();
        assert!(!bad.valid(20261227));
        let mut bad = next.clone();
        bad.atlas_sha256 = "a".repeat(64);
        assert!(!bad.valid(20261227));
        let mut bad = next.clone();
        bad.parent_sha256 = Some("a".repeat(64));
        assert!(!bad.valid(20261227));
        let mut bad = next.clone();
        bad.radius_cells = 128;
        assert!(!bad.valid(20261227));
        let mut bad = next.clone();
        bad.chunks[0].samples[0] = 46;
        assert!(!bad.valid(20261227));
        let mut bad = next.clone();
        for c in bad
            .chunks
            .iter_mut()
            .filter(|c| c.x.abs() == 2 || c.y.abs() == 2)
        {
            c.samples.fill(4 * 16);
            c.classification = Terrain::Unmapped;
        }
        assert!(!bad.valid(20261227));
        let mut v1 = serde_json::to_value(actual()).unwrap();
        v1.as_object_mut()
            .unwrap()
            .insert("parent_sha256".into(), serde_json::Value::Null);
        assert!(LocalTerrainContractV1::parse(&serde_json::to_vec(&v1).unwrap()).is_err());
        let mut standard = WorldV3::canonical_v20(20261227);
        let hash = standard.hash().unwrap();
        assert_eq!(
            standard.extend_local_terrain_v2(&next.parent_v1().source_hash().unwrap(), next),
            Err(V3Error::Invalid)
        );
        assert_eq!(standard.hash().unwrap(), hash);
    }
    #[test]
    fn actual_spherical_receipt_gates_native_capacity_and_unknown_chunks() {
        let contract = actual();
        assert_eq!(contract.chunks.len(), 9);
        assert_eq!(contract.terrain(Position::ORIGIN.chunk()), Terrain::Forest);
        assert!(LocalTerrainContractV1::parse(OCEAN).is_err());
        let mut world = WorldV3::canonical_local_terrain_v1(contract.clone()).unwrap();
        let mut default = WorldV3::canonical_v20(20261227);
        let origin = Position::ORIGIN.chunk();
        assert_eq!(
            default.query_chunk(origin).unwrap().terrain,
            Terrain::Plains
        );
        let chunk = world.query_chunk(origin).unwrap();
        assert_eq!(chunk.terrain, Terrain::Forest);
        assert_eq!(chunk.original, Terrain::Forest.capacities());
        assert_eq!(chunk.available, chunk.original);
        assert_eq!(world.get_living_humans(), 5);
        assert!((1..=5).all(|id| world.entity(id).unwrap().inventory(Resource::Wood) == 0));
        world.gather(1, Resource::Wood, 7).unwrap();
        let after = world.query_chunk(origin).unwrap();
        assert_eq!(after.available[2], chunk.original[2] - 7);
        assert_eq!(world.entity(1).unwrap().inventory(Resource::Wood), 7);
        let hash = world.hash().unwrap();
        assert_eq!(
            world.query_chunk(ChunkCoord { x: 2, y: 0 }),
            Err(V3Error::Invalid)
        );
        assert_eq!(
            world.offer_destination(1, Position { x: 64, y: 0 }),
            Err(V3Error::NoRoute)
        );
        assert_eq!(world.hash().unwrap(), hash);
        assert_eq!(
            world.weather_at(Position { x: 64, y: 0 }, 0),
            Err(V3Error::Invalid)
        );
        assert_eq!(
            world.inundation_at_v12(Position { x: 64, y: 0 }, 0),
            Err(V3Error::Invalid)
        );
        assert_eq!(
            world
                .local_terrain_contract_v1()
                .unwrap()
                .source_hash()
                .unwrap(),
            contract.source_hash().unwrap()
        );
        assert!(world.valid());
        // Native renewal formula retains the actual class capacity and
        // conserves resources across the Year32 boundary; no simulated
        // Ascension claim is made by this isolated stock calculation.
        let mut state = world.chunks[&origin.key()].clone();
        state
            .refresh(world.seed, Terrain::Forest, YEAR32 + 2, true)
            .unwrap();
        assert!(state.valid(world.seed, Terrain::Forest, YEAR32 + 2, true));
        assert_eq!(state.original, Terrain::Forest.capacities());
        for i in 0..6 {
            assert!(state.available[i] <= state.original[i] * 2);
            assert_eq!(
                state.available[i] + state.gathered[i],
                state.original[i] + state.regenerated[i]
            );
        }
        assert_eq!(state.regenerated[3], 0);
        // Isolated v20 resource view after Renewal, not an asserted canonical
        // ascension event. Query uses the actual ecology regeneration path.
        let mut renewal_view = world.clone();
        renewal_view.day = YEAR32 + 2;
        renewal_view.renewal = true;
        let renewed = renewal_view.query_chunk(origin).unwrap();
        assert_eq!(renewed.capacity, chunk.original.map(|n| n * 2));
        assert_eq!(renewed.original, chunk.original);
        for i in 0..6 {
            assert!(renewed.available[i] <= renewed.capacity[i]);
        }
        assert_eq!(renewed.available[3], after.available[3]);
    }
    #[test]
    fn actual_spherical_classes_drive_native_voluntary_route_and_replay() {
        let contract = actual();
        let mut world = WorldV3::canonical_local_terrain_v1(contract.clone()).unwrap();
        // Origin is a native chunk corner. A short neighboring destination is
        // an actual traversed chunk boundary without requiring an actor to
        // stick to an artificial long scripted route despite survival goals.
        let dest = Position { x: -3, y: 0 };
        let actor = (1..=5)
            .find(|&id| world.offer_destination(id, dest) == Ok(TravelReply::Accepted))
            .expect("at least one real voluntary acceptance");
        assert!(world
            .entity(actor)
            .unwrap()
            .route
            .iter()
            .all(|p| contract.terrain(p.chunk()) == Terrain::Forest));
        assert_eq!(world.entity(actor).unwrap().position(), Position::ORIGIN);
        world.advance(1, 1).unwrap();
        assert!(world.pending_days() > 0);
        let bytes = world.to_json().unwrap();
        let mut resumed = WorldV3::from_json(&bytes).unwrap();
        assert_eq!(resumed.hash().unwrap(), world.hash().unwrap());
        let compact = world.to_compact_v20().unwrap();
        assert_eq!(
            WorldV3::from_compact_v20(&compact).unwrap().hash().unwrap(),
            world.hash().unwrap()
        );
        let mut reached = false;
        for day in 1..=20 {
            if day > 1 {
                world.advance(1, u32::MAX).unwrap();
                resumed.advance(1, 3).unwrap();
            }
            while world.pending_days() > 0 {
                world.advance(0, 512).unwrap();
            }
            while resumed.pending_days() > 0 {
                resumed.advance(0, 3).unwrap();
            }
            assert_eq!(world.hash().unwrap(), resumed.hash().unwrap());
            assert!(world
                .entities
                .values()
                .all(|e| contract.terrain(e.position.chunk()).travel_cost().is_some()));
            if world.entity(actor).unwrap().position().chunk().x == -1 {
                reached = true;
                break;
            }
        }
        assert!(
            reached,
            "actual native movement reached neighboring sampled chunk"
        );
        assert!(world.valid());
        println!("LOCAL_NATIVE_TRAVEL actor={} completed_day={} position={:?} source_digest={} state_hash={}",actor,world.day,world.entity(actor).unwrap().position(),contract.source_hash().unwrap(),world.hash().unwrap());
    }
    #[test]
    fn invalid_or_mixed_contract_cannot_create_fabricated_terrain_or_stock() {
        let mut c = actual();
        c.chunks[0].samples[15] = 4 * 16; // controlled corrupted/mixed receipt; not real sample.
        assert!(!c.valid(20261227));
        c.chunks[0].classification = Terrain::Unmapped;
        let blocked = ChunkCoord {
            x: c.chunks[0].x,
            y: c.chunks[0].y,
        };
        let mut w = WorldV3::canonical_local_terrain_v1(c.clone()).unwrap();
        assert_eq!(w.query_chunk(blocked), Err(V3Error::Invalid));
        let mut duplicate = c.clone();
        duplicate.chunks[1] = duplicate.chunks[0].clone();
        assert!(!duplicate.valid(20261227));
        let mut corrupt = c.clone();
        corrupt.chunks[0].samples[0] = 255;
        assert!(!corrupt.valid(20261227));
        let mut radius = c.clone();
        radius.radius_cells = 32;
        assert!(!radius.valid(20261227));
        let mut wrong = c.clone();
        wrong.native_seed_u64 = "20261228".into();
        assert!(!wrong.valid(20261227));
        let mut newer = c.clone();
        newer.environment_revision = 2;
        assert!(!newer.valid(20261227));
        assert!(LocalTerrainContractV1::parse(&vec![0; MAX_LOCAL_TERRAIN_BYTES + 1]).is_err());
        assert_eq!(
            classification(&vec![2 * 16 + 14; PER_CHUNK]),
            Some(Terrain::Lakes)
        );
        assert_eq!(
            classification(&vec![3 * 16 + 14; PER_CHUNK]),
            Some(Terrain::Unmapped)
        );
        assert_eq!(
            classification(&vec![4 * 16; PER_CHUNK]),
            Some(Terrain::Unmapped)
        );
        assert_eq!(
            classification(&vec![16 + 4; PER_CHUNK]),
            Some(Terrain::Rivers)
        );
        // Never import invented plot/species profiles into coarse mapped terrain.
        assert_eq!(w.add_plot(Position::ORIGIN, 1, None), Err(V3Error::Invalid));
    }
    #[test]
    fn actual_freshwater_shoreline_has_no_mixed_chunk_traversal_or_stock() {
        let contract = LocalTerrainContractV1::parse(SHORE).unwrap();
        assert_eq!(
            contract
                .chunks
                .iter()
                .map(|c| c.classification)
                .collect::<Vec<_>>(),
            vec![Terrain::Lakes, Terrain::Unmapped, Terrain::Forest]
        );
        let mixed = &contract.chunks[1].samples;
        assert!(mixed.iter().any(|s| s / 16 == 2) && mixed.iter().any(|s| s / 16 == 0));
        let mut world = WorldV3::canonical_local_terrain_v1(contract).unwrap();
        let lake = world.query_chunk(ChunkCoord { x: -2, y: 0 }).unwrap();
        assert_eq!(lake.terrain, Terrain::Lakes);
        assert_eq!(lake.terrain.travel_cost(), None);
        assert_eq!(
            world.query_chunk(ChunkCoord { x: -1, y: 0 }),
            Err(V3Error::Invalid)
        );
        let hash = world.hash().unwrap();
        assert_eq!(
            world.offer_destination(1, Position { x: -1, y: 0 }),
            Err(V3Error::NoRoute)
        );
        assert_eq!(world.hash().unwrap(), hash);
        assert!(world.valid());
    }
    #[test]
    fn bounded_actual_world_longer_autonomy_remains_inside_supplied_region() {
        let contract = actual();
        let mut world = WorldV3::canonical_local_terrain_v1(contract.clone()).unwrap();
        world.set_settlement_autonomy_v11(true).unwrap();
        world.set_camp_reserves(true).unwrap();
        for _ in 0..6 {
            world.advance(10, 128).unwrap();
            while world.pending_days() > 0 {
                world.advance(0, 128).unwrap();
            }
            assert!(world
                .entities
                .values()
                .all(|e| contract.terrain(e.position.chunk()).travel_cost().is_some()));
            let replica = WorldV3::from_json(&world.to_json().unwrap()).unwrap();
            assert_eq!(replica.hash().unwrap(), world.hash().unwrap());
            assert!(world.modified_chunks() <= 9);
        }
        assert!(world.valid());
        println!(
            "LOCAL_NATIVE_AUTONOMY completed_day={} humans={} modified_chunks={} hash={}",
            world.day,
            world.get_living_humans(),
            world.modified_chunks(),
            world.hash().unwrap()
        );
    }

    #[test]
    fn default_v20_hash_replay_and_abi_save_remain_unchanged() {
        let mut w = WorldV3::canonical_v20(20261227);
        assert!(w.local_terrain_contract_v1().is_none());
        assert!(!String::from_utf8(w.to_json().unwrap())
            .unwrap()
            .contains("local_terrain_v1"));
        w.set_settlement_autonomy_v11(true).unwrap();
        w.set_camp_reserves(true).unwrap();
        w.advance(30, u32::MAX).unwrap();
        while w.pending_days() > 0 {
            w.advance(0, u32::MAX).unwrap();
        }
        assert_eq!(
            w.hash().unwrap(),
            "cf54057880b9eecdd8309d5bb32d5ff70582cf2911eddf0d2a15c5c576d720a5"
        );
    }
}
