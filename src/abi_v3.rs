//! Stable version-3 C API; legacy v1/v2 remain untouched.
//! Every live world has one caller-owned opaque handle. Invalid non-null pointer
//! values, concurrent use, use after close and aliased buffers violate the C contract.
use crate::world_v3::*;
use std::{
    panic::{catch_unwind, AssertUnwindSafe},
    ptr,
};

pub const OK: u32 = 0;
pub const INVALID: u32 = 1;
pub const INTERNAL: u32 = 2;
pub const BUSY: u32 = 3;
pub const CAPACITY: u32 = 4;
pub const NO_ROUTE: u32 = 5;
pub const INSUFFICIENT: u32 = 6;
pub const UNRESOLVED_CANON: u32 = 7;
pub const BAD_SAVE: u32 = 8;

fn code(e: V3Error) -> u32 {
    match e {
        V3Error::Invalid => INVALID,
        V3Error::Busy => BUSY,
        V3Error::Capacity => CAPACITY,
        V3Error::NoRoute => NO_ROUTE,
        V3Error::Insufficient => INSUFFICIENT,
        V3Error::Overflow => INTERNAL,
        V3Error::UnresolvedCanon => UNRESOLVED_CANON,
        V3Error::BadSave => BAD_SAVE,
    }
}
fn guarded(f: impl FnOnce() -> Result<(), V3Error>) -> u32 {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(())) => OK,
        Ok(Err(e)) => code(e),
        Err(_) => INTERNAL,
    }
}
fn check<T>(p: *const T) -> Result<(), V3Error> {
    if p.is_null() || !p.is_aligned() {
        Err(V3Error::Invalid)
    } else {
        Ok(())
    }
}
unsafe fn world<'a>(p: *mut WorldV3) -> Result<&'a mut WorldV3, V3Error> {
    check(p)?;
    // SAFETY: caller guarantees live opaque handle and exclusive access.
    let w = unsafe { &mut *p };
    if w.spatial_version() != 3 {
        return Err(V3Error::Invalid);
    }
    Ok(w)
}
unsafe fn put<T>(out: *mut T, value: T) -> Result<(), V3Error> {
    check(out)?;
    // SAFETY: caller owns properly aligned writable output storage.
    unsafe { out.write(value) };
    Ok(())
}
fn species(kind: u32, detail: u32) -> Result<SpeciesId, V3Error> {
    match (kind, detail) {
        (1, 0) => Ok(SpeciesId::Human),
        (2, n) if n > 0 => Ok(SpeciesId::SyntheticOther(n)),
        _ => Err(V3Error::Invalid),
    }
}
fn resource(value: u32) -> Result<Resource, V3Error> {
    [
        Resource::Food,
        Resource::Water,
        Resource::Wood,
        Resource::Stone,
        Resource::Fiber,
        Resource::Medicine,
    ]
    .get(value as usize)
    .copied()
    .ok_or(V3Error::Invalid)
}
fn terrain(t: Terrain) -> u32 {
    match t {
        Terrain::Plains => 1,
        Terrain::Forest => 2,
        Terrain::Hills => 3,
        Terrain::Mountains => 4,
        Terrain::Rivers => 5,
        Terrain::Lakes => 6,
        Terrain::Wetlands => 7,
        Terrain::Desert => 8,
        Terrain::Coast => 9,
        Terrain::Unmapped => 0,
    }
}
fn life(l: Life) -> u32 {
    match l {
        Life::Alive => 1,
        Life::Dead => 2,
        Life::Guardian => 3,
        Life::RetiredSynthetic => 4,
    }
}
const RESOURCES: [Resource; 6] = [
    Resource::Food,
    Resource::Water,
    Resource::Wood,
    Resource::Stone,
    Resource::Fiber,
    Resource::Medicine,
];

#[repr(C)]
pub struct PopulationV3 {
    pub next_entity_id: u64,
    pub total_records: u32,
    pub living_entities: u32,
    pub living_humans: u32,
    pub detailed: u32,
    pub local: u32,
    pub game_over: u32,
}
#[repr(C)]
pub struct EntityV3 {
    pub id: u64,
    pub species_kind: u32,
    pub species_detail: u32,
    pub life: u32,
    pub age_years: u32,
    pub x: i32,
    pub y: i32,
    pub has_destination: u32,
    pub destination_x: i32,
    pub destination_y: i32,
    pub health: u32,
    pub fatigue: u32,
    pub lod: u32,
    pub skill: u32,
    pub name_len: u32,
    pub inventory: [u32; 6],
    pub name_utf8: [u8; 80],
}
#[repr(C)]
pub struct ChunkV3 {
    pub x: i32,
    pub y: i32,
    pub terrain: u32,
    pub travel_cost: u32,
    pub capacity: [u64; 6],
    pub available: [u64; 6],
}
#[repr(C)]
pub struct WeatherV3 {
    pub temperature_deci_c: i32,
    pub rainfall_mm: u32,
    pub wind_kmh: u32,
    pub drought: u32,
    pub storm: u32,
    pub heat_exposure: u32,
    pub cold_exposure: u32,
}
#[repr(C)]
pub struct ProgressV3C {
    pub completed_day: u32,
    pub actor_steps: u32,
    pub work_used: u32,
    pub pending_days: u32,
    pub in_progress_day: u32,
    pub loaded_chunks: u32,
    pub modified_chunks: u32,
}
#[repr(C)]
pub struct SettlementV3 {
    pub id: u64,
    pub x: i32,
    pub y: i32,
    pub member_count: u32,
    pub capacity: u32,
    pub shelter: u32,
    pub storage: u32,
    pub project_kind: u32,
    pub project_work: u32,
    pub project_required: u32,
    pub name_len: u32,
    pub stock: [u32; 6],
    pub name_utf8: [u8; 80],
}

#[no_mangle]
pub extern "C" fn originai_v3_version() -> u32 {
    3
}

/// # Safety
/// out points to fresh, writable, aligned handle storage, disjoint from all live worlds.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_create(
    seed: u64,
    mode: u32,
    count: u32,
    out: *mut *mut WorldV3,
) -> u32 {
    guarded(|| {
        check(out)?;
        let w = match mode {
            0 if count == 5 => WorldV3::canonical(seed),
            1 => WorldV3::synthetic(seed, count as usize)?,
            _ => return Err(V3Error::Invalid),
        };
        unsafe { put(out, Box::into_raw(Box::new(w))) }
    })
}
/// # Safety
/// handle is live, uniquely owned and not used again after successful close.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_close(handle: *mut WorldV3) -> u32 {
    guarded(|| {
        unsafe {
            world(handle)?;
        }
        // SAFETY: the live pointer came from Box::into_raw and is uniquely owned.
        unsafe {
            drop(Box::from_raw(handle));
        }
        Ok(())
    })
}
/// # Safety
/// The world is live and exclusively borrowed; the output is disjoint writable storage.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_population(
    handle: *mut WorldV3,
    out: *mut PopulationV3,
) -> u32 {
    guarded(|| {
        let w = unsafe { world(handle)? };
        let (detailed, local) = w.tier_counts();
        unsafe {
            put(
                out,
                PopulationV3 {
                    next_entity_id: w.next_entity_id(),
                    total_records: w.population_size() as u32,
                    living_entities: w.get_living_entities() as u32,
                    living_humans: w.get_living_humans(),
                    detailed: detailed as u32,
                    local: local as u32,
                    game_over: u32::from(w.game_over()),
                },
            )
        }
    })
}
/// # Safety
/// The world is live and exclusively borrowed; out is disjoint writable storage.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_entity(
    handle: *mut WorldV3,
    id: u64,
    out: *mut EntityV3,
) -> u32 {
    guarded(|| {
        let w = unsafe { world(handle)? };
        let a = w.entity(id).ok_or(V3Error::Invalid)?;
        let (kind, detail) = match a.species() {
            SpeciesId::Human => (1, 0),
            SpeciesId::SyntheticOther(n) => (2, n),
        };
        let p = a.position();
        let destination = a.destination().unwrap_or(Position::ORIGIN);
        let name = a.name().as_bytes();
        let mut utf8 = [0; 80];
        if name.len() > utf8.len() {
            return Err(V3Error::BadSave);
        }
        utf8[..name.len()].copy_from_slice(name);
        unsafe {
            put(
                out,
                EntityV3 {
                    id,
                    species_kind: kind,
                    species_detail: detail,
                    life: life(a.life()),
                    age_years: a.age_years(),
                    x: p.x,
                    y: p.y,
                    has_destination: u32::from(a.destination().is_some()),
                    destination_x: destination.x,
                    destination_y: destination.y,
                    health: u32::from(a.health()),
                    fatigue: u32::from(a.fatigue()),
                    lod: match a.mind().detail() {
                        LodTier::S0 => 0,
                        LodTier::S1 => 1,
                    },
                    skill: u32::from(a.mind().skill()),
                    name_len: name.len() as u32,
                    inventory: RESOURCES.map(|r| a.inventory(r)),
                    name_utf8: utf8,
                },
            )
        }
    })
}
/// # Safety
/// The world is live and exclusively borrowed; out is disjoint writable storage.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_advance(
    handle: *mut WorldV3,
    days: u32,
    budget: u32,
    out: *mut ProgressV3C,
) -> u32 {
    guarded(|| {
        check(out)?;
        let w = unsafe { world(handle)? };
        let p = w.advance(days, budget)?;
        unsafe {
            put(
                out,
                ProgressV3C {
                    completed_day: p.completed_day,
                    actor_steps: p.actor_steps,
                    work_used: p.work_used,
                    pending_days: p.pending_days,
                    in_progress_day: p.in_progress_day.unwrap_or(0),
                    loaded_chunks: w.loaded_chunks() as u32,
                    modified_chunks: w.modified_chunks() as u32,
                },
            )
        }
    })
}
/// # Safety
/// Live handle; output storage is disjoint and writable.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_chunk(
    handle: *mut WorldV3,
    x: i32,
    y: i32,
    out: *mut ChunkV3,
) -> u32 {
    guarded(|| {
        check(out)?;
        let w = unsafe { world(handle)? };
        let i = w.query_chunk(ChunkCoord { x, y })?;
        unsafe {
            put(
                out,
                ChunkV3 {
                    x,
                    y,
                    terrain: terrain(i.terrain),
                    travel_cost: i.terrain.travel_cost().map_or(0, u32::from),
                    capacity: i.capacity,
                    available: i.available,
                },
            )
        }
    })
}
/// # Safety
/// Live handle; output storage is disjoint and writable.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_weather(
    handle: *mut WorldV3,
    x: i32,
    y: i32,
    day: u32,
    out: *mut WeatherV3,
) -> u32 {
    guarded(|| {
        let w = unsafe { world(handle)? };
        let a = w.weather_at(Position { x, y }, day)?;
        unsafe {
            put(
                out,
                WeatherV3 {
                    temperature_deci_c: i32::from(a.temperature_deci_c),
                    rainfall_mm: u32::from(a.rainfall_mm),
                    wind_kmh: u32::from(a.wind_kmh),
                    drought: u32::from(a.drought),
                    storm: u32::from(a.storm),
                    heat_exposure: u32::from(a.heat_exposure),
                    cold_exposure: u32::from(a.cold_exposure),
                },
            )
        }
    })
}
/// # Safety
/// Live exclusive handle. ID output storage is writable and disjoint.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_spawn_synthetic(
    handle: *mut WorldV3,
    kind: u32,
    detail: u32,
    age: u32,
    x: i32,
    y: i32,
    out: *mut u64,
) -> u32 {
    guarded(|| {
        check(out)?;
        let w = unsafe { world(handle)? };
        let id = w.spawn_synthetic(species(kind, detail)?, age, Position { x, y })?;
        unsafe { put(out, id) }
    })
}
/// # Safety
/// Live exclusive handle.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_retire_synthetic(handle: *mut WorldV3, id: u64) -> u32 {
    guarded(|| unsafe { world(handle)? }.retire_synthetic(id))
}
/// # Safety
/// Live exclusive handle. This is a low-level accepted route, not a player-coercion API.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_destination(
    handle: *mut WorldV3,
    id: u64,
    x: i32,
    y: i32,
) -> u32 {
    guarded(|| unsafe { world(handle)? }.request_destination(id, Position { x, y }))
}
/// # Safety
/// Live exclusive handle.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_gather(
    handle: *mut WorldV3,
    id: u64,
    res: u32,
    amount: u32,
) -> u32 {
    guarded(|| unsafe { world(handle)? }.gather(id, resource(res)?, amount))
}
/// # Safety
/// Live exclusive handle. Caller must have owner-authorized transaction intent.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_transfer(
    handle: *mut WorldV3,
    from: u64,
    to: u64,
    res: u32,
    amount: u32,
) -> u32 {
    guarded(|| unsafe { world(handle)? }.transfer(from, to, resource(res)?, amount))
}
/// # Safety
/// Live exclusive handle. name is a disjoint readable UTF-8 byte range, out is disjoint writable storage.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_establish(
    handle: *mut WorldV3,
    actor: u64,
    name: *const u8,
    name_len: u32,
    out: *mut u64,
) -> u32 {
    guarded(|| {
        check(name)?;
        check(out)?;
        if name_len == 0 || name_len > 80 {
            return Err(V3Error::Invalid);
        }
        // SAFETY: the caller guarantees a disjoint readable buffer of name_len bytes.
        let s = std::str::from_utf8(unsafe { std::slice::from_raw_parts(name, name_len as usize) })
            .map_err(|_| V3Error::Invalid)?;
        let w = unsafe { world(handle)? };
        let id = w.establish_settlement(actor, s)?;
        unsafe { put(out, id) }
    })
}
/// # Safety
/// Live exclusive handle; accepted is disjoint writable storage.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_invite(
    handle: *mut WorldV3,
    settlement: u64,
    actor: u64,
    accepted: *mut u32,
) -> u32 {
    guarded(|| {
        check(accepted)?;
        let w = unsafe { world(handle)? };
        let v = w.invite_member(settlement, actor)?;
        unsafe { put(accepted, u32::from(v)) }
    })
}
/// # Safety
/// Live exclusive handle and disjoint writable snapshot out.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_settlement(
    handle: *mut WorldV3,
    id: u64,
    out: *mut SettlementV3,
) -> u32 {
    guarded(|| {
        let w = unsafe { world(handle)? };
        let s = w.settlement(id).ok_or(V3Error::Invalid)?;
        let p = s.position();
        let (kind, work, required) = s.project().map_or((0, 0, 0), |x| {
            (
                match x.kind() {
                    StructureKind::BasicShelter => 1,
                    StructureKind::BasicStorage => 2,
                },
                x.completed_work(),
                x.required_work(),
            )
        });
        let name = s.name().as_bytes();
        let mut n = [0; 80];
        if name.len() > n.len() {
            return Err(V3Error::BadSave);
        }
        n[..name.len()].copy_from_slice(name);
        unsafe {
            put(
                out,
                SettlementV3 {
                    id,
                    x: p.x,
                    y: p.y,
                    member_count: s.members().count() as u32,
                    capacity: s.capacity(),
                    shelter: u32::from(s.has_shelter()),
                    storage: u32::from(s.has_storage()),
                    project_kind: kind,
                    project_work: work,
                    project_required: required,
                    name_len: name.len() as u32,
                    stock: RESOURCES.map(|r| s.stock(r)),
                    name_utf8: n,
                },
            )
        }
    })
}
/// # Safety
/// Live exclusive handle; actor owns deposited resource.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_deposit(
    handle: *mut WorldV3,
    actor: u64,
    settlement: u64,
    res: u32,
    amount: u32,
) -> u32 {
    guarded(|| unsafe { world(handle)? }.deposit(actor, settlement, resource(res)?, amount))
}
/// # Safety
/// Live exclusive handle; actor must have valid membership and access.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_withdraw(
    handle: *mut WorldV3,
    actor: u64,
    settlement: u64,
    res: u32,
    amount: u32,
) -> u32 {
    guarded(|| unsafe { world(handle)? }.withdraw(actor, settlement, resource(res)?, amount))
}
/// # Safety
/// Live exclusive handle.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_propose_structure(
    handle: *mut WorldV3,
    actor: u64,
    settlement: u64,
    kind: u32,
) -> u32 {
    guarded(|| {
        let k = match kind {
            1 => StructureKind::BasicShelter,
            2 => StructureKind::BasicStorage,
            _ => return Err(V3Error::Invalid),
        };
        unsafe { world(handle)? }.propose_structure(actor, settlement, k)
    })
}
/// # Safety
/// Live exclusive handle.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_lod(
    handle: *mut WorldV3,
    enabled: u32,
    x: i32,
    y: i32,
    radius: u32,
) -> u32 {
    guarded(|| {
        let focus = match enabled {
            0 => None,
            1 => Some(Position { x, y }),
            _ => return Err(V3Error::Invalid),
        };
        unsafe { world(handle)? }.configure_lod(LodConfig {
            focus,
            detailed_radius_cells: radius,
        })
    })
}
/// # Safety
/// Live exclusive handle; out must point to 64 writable, disjoint bytes.
/// The ASCII SHA-256 is not NUL terminated.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_hash(handle: *mut WorldV3, out: *mut u8) -> u32 {
    guarded(|| {
        check(out)?;
        let h = unsafe { world(handle)? }.hash()?;
        if h.len() != 64 {
            return Err(V3Error::BadSave);
        }
        // SAFETY: caller guarantees independent writable buffer of 64 bytes.
        unsafe {
            ptr::copy_nonoverlapping(h.as_ptr(), out, 64);
        }
        Ok(())
    })
}
/// # Safety
/// Live exclusive handle; out_len is writable and disjoint. A non-null buffer
/// must be writable for capacity bytes, independent of the handle and out_len.
/// With buffer=NULL and capacity=0 query the required length without copying.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_save(
    handle: *mut WorldV3,
    buffer: *mut u8,
    capacity: u32,
    out_len: *mut u32,
) -> u32 {
    guarded(|| {
        check(out_len)?;
        if buffer.is_null() && capacity != 0 {
            return Err(V3Error::Invalid);
        }
        let bytes = unsafe { world(handle)? }.to_json()?;
        let n = u32::try_from(bytes.len()).map_err(|_| V3Error::Capacity)?;
        unsafe {
            put(out_len, n)?;
        }
        if buffer.is_null() {
            return Ok(());
        }
        if capacity < n {
            return Err(V3Error::Capacity);
        }
        // SAFETY: caller provides disjoint capacity bytes.
        unsafe {
            ptr::copy_nonoverlapping(bytes.as_ptr(), buffer, bytes.len());
        }
        Ok(())
    })
}
/// # Safety
/// bytes is a readable non-null range of len bytes. Out points to fresh writable
/// handle storage disjoint from bytes and all live handles.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_load(
    bytes: *const u8,
    len: u32,
    out: *mut *mut WorldV3,
) -> u32 {
    guarded(|| {
        check(bytes)?;
        check(out)?;
        if len == 0 || len as usize > MAX_SAVE_BYTES {
            return Err(V3Error::Capacity);
        }
        // SAFETY: caller guarantees readable range.
        let b = unsafe { std::slice::from_raw_parts(bytes, len as usize) };
        let w = WorldV3::from_json(b)?;
        if w.spatial_version() != 3 {
            return Err(V3Error::BadSave);
        }
        unsafe { put(out, Box::into_raw(Box::new(w))) }
    })
}
#[repr(C)]
pub struct HealthV3 {
    pub health: u32,
    pub injury: u32,
    pub illness: u32,
    pub day: u32,
    pub hunger_damage: u32,
    pub thirst_damage: u32,
    pub exposure_damage: u32,
    pub injury_damage: u32,
    pub illness_damage: u32,
    pub new_injury: u32,
    pub new_illness: u32,
    pub injury_recovered: u32,
    pub illness_recovered: u32,
    pub health_recovered: u32,
    pub medicine_used: u32,
}
#[repr(C)]
pub struct KnowledgeV3 {
    pub learned_from_id: u64,
    pub x: i32,
    pub y: i32,
    pub kind: u32, /* 1 terrain, 2 resource */
    pub value: u32,
    pub confidence: u32,
    pub first_day: u32,
    pub last_day: u32,
}
#[repr(C)]
pub struct MigrationV3 {
    pub source_version: u32,
    pub spatial_version: u32,
    pub carried_resource_units: u64,
    pub source_hash: [u8; 64],
    pub spatial_hash: [u8; 64],
}
/// # Safety
/// Live exclusive handle and disjoint writable output.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_health(
    handle: *mut WorldV3,
    id: u64,
    out: *mut HealthV3,
) -> u32 {
    guarded(|| {
        let w = unsafe { world(handle)? };
        let a = w.entity(id).ok_or(V3Error::Invalid)?;
        let s = a.health_state();
        let e = s.last_effects();
        unsafe {
            put(
                out,
                HealthV3 {
                    health: u32::from(a.health()),
                    injury: u32::from(s.injury()),
                    illness: u32::from(s.illness()),
                    day: e.day,
                    hunger_damage: u32::from(e.hunger_damage),
                    thirst_damage: u32::from(e.thirst_damage),
                    exposure_damage: u32::from(e.exposure_damage),
                    injury_damage: u32::from(e.injury_damage),
                    illness_damage: u32::from(e.illness_damage),
                    new_injury: u32::from(e.new_injury),
                    new_illness: u32::from(e.new_illness),
                    injury_recovered: u32::from(e.injury_recovered),
                    illness_recovered: u32::from(e.illness_recovered),
                    health_recovered: u32::from(e.health_recovered),
                    medicine_used: u32::from(e.medicine_used),
                },
            )
        }
    })
}
/// # Safety
/// Live exclusive handle and disjoint writable output.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_knowledge_count(
    handle: *mut WorldV3,
    id: u64,
    out: *mut u32,
) -> u32 {
    guarded(|| {
        let w = unsafe { world(handle)? };
        let a = w.entity(id).ok_or(V3Error::Invalid)?;
        unsafe { put(out, a.mind().knowledge().len() as u32) }
    })
}
/// # Safety
/// Live exclusive handle and disjoint writable output.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_knowledge(
    handle: *mut WorldV3,
    id: u64,
    index: u32,
    out: *mut KnowledgeV3,
) -> u32 {
    guarded(|| {
        let w = unsafe { world(handle)? };
        let a = w.entity(id).ok_or(V3Error::Invalid)?;
        let f = a
            .mind()
            .knowledge()
            .get(index as usize)
            .ok_or(V3Error::Invalid)?;
        let (kind, value) = match f.kind {
            FactKind::Terrain(t) => (1, terrain(t)),
            FactKind::Resource(r) => (2, r as u32),
        };
        unsafe {
            put(
                out,
                KnowledgeV3 {
                    learned_from_id: f.learned_from.unwrap_or(0),
                    x: f.position.x,
                    y: f.position.y,
                    kind,
                    value,
                    confidence: u32::from(f.confidence),
                    first_day: f.first_day,
                    last_day: f.last_day,
                },
            )
        }
    })
}
/// # Safety
/// Readable bytes range; fresh handle output and receipt are disjoint from
/// each other and every existing world. Only pristine canonical legacy arrival
/// snapshots migrate. Progressed legacy snapshots must remain on their original model.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_migrate_arrival(
    bytes: *const u8,
    len: u32,
    out: *mut *mut WorldV3,
    receipt: *mut MigrationV3,
) -> u32 {
    // A separate status (9) identifies restricted migration, not corrupted data.
    match catch_unwind(AssertUnwindSafe(|| -> Result<u32, V3Error> {
        check(bytes)?;
        check(out)?;
        check(receipt)?;
        if len == 0 || len as usize > MAX_SAVE_BYTES {
            return Err(V3Error::Capacity);
        }
        let b = unsafe { std::slice::from_raw_parts(bytes, len as usize) };
        let (w, r) = match migrate_pristine_arrival(b) {
            Ok(v) => v,
            Err(MigrationError::InvalidSnapshot) => return Ok(BAD_SAVE),
            Err(_) => return Ok(9),
        };
        let old: [u8; 64] = r
            .source_hash
            .as_bytes()
            .try_into()
            .map_err(|_| V3Error::BadSave)?;
        let new: [u8; 64] = r
            .spatial_hash
            .as_bytes()
            .try_into()
            .map_err(|_| V3Error::BadSave)?;
        unsafe {
            put(
                receipt,
                MigrationV3 {
                    source_version: r.source_version,
                    spatial_version: r.spatial_version,
                    carried_resource_units: r.carried_resource_units,
                    source_hash: old,
                    spatial_hash: new,
                },
            )?;
        }
        unsafe {
            put(out, Box::into_raw(Box::new(w)))?;
        }
        Ok(OK)
    })) {
        Ok(Ok(v)) => v,
        Ok(Err(e)) => code(e),
        Err(_) => INTERNAL,
    }
}
// Append to src/abi_v3.rs after integrating world_v3/directives.rs.
// This is an additive ABI; never change layout of EntityV3 or old symbols.
#[repr(C)]
pub struct TravelDecisionV3 {
    pub present: u32,
    pub day: u32,
    pub x: i32,
    pub y: i32,
    pub reply: u32,
}
fn travel_reply(r: TravelReply) -> u32 {
    match r {
        TravelReply::Accepted => 1,
        TravelReply::RefusedHealth => 2,
        TravelReply::RefusedScarcity => 3,
        TravelReply::RefusedWeather => 4,
        TravelReply::RefusedPreference => 5,
        TravelReply::RefusedNoRoute => 6,
    }
}
fn travel_record(d: Option<TravelDecision>) -> TravelDecisionV3 {
    match d {
        Some(d) => TravelDecisionV3 {
            present: 1,
            day: d.day,
            x: d.target.x,
            y: d.target.y,
            reply: travel_reply(d.reply),
        },
        None => TravelDecisionV3 {
            present: 0,
            day: 0,
            x: 0,
            y: 0,
            reply: 0,
        },
    }
}
/// Offer a destination for independent decision. OK means assessed, not accepted.
/// # Safety
/// Handle is live and exclusive; output is caller-owned writable aligned storage.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_offer_destination(
    handle: *mut WorldV3,
    actor: u64,
    x: i32,
    y: i32,
    out: *mut TravelDecisionV3,
) -> u32 {
    guarded(|| {
        check(out)?;
        let w = unsafe { world(handle)? };
        let reply = w.offer_destination(actor, Position { x, y })?;
        let record = TravelDecision {
            day: w.completed_day(),
            target: Position { x, y },
            reply,
        };
        unsafe { put(out, travel_record(Some(record))) }
    })
}
/// Query last strategic offer, including a refusal; absent record is OK/present=0.
/// # Safety
/// Handle is live and exclusive; output is caller-owned writable aligned storage.
#[no_mangle]
pub unsafe extern "C" fn originai_v3_travel_decision(
    handle: *mut WorldV3,
    actor: u64,
    out: *mut TravelDecisionV3,
) -> u32 {
    guarded(|| {
        let w = unsafe { world(handle)? };
        let e = w.entity(actor).ok_or(V3Error::Invalid)?;
        unsafe { put(out, travel_record(e.last_travel_decision())) }
    })
}
