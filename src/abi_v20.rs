//! Version-20 opaque C ABI for actual human lifecycle and world progression.
//! No API sets romantic feelings, consent, conception, pregnancy or parentage.
pub mod district;
pub mod workforce;
use crate::{
    abi_v3::{ChunkV3, EntityV3, SettlementV3},
    abi_v4::{ExecutionV4, PopulationV4, ProgressV4},
    world_v3::*,
};
use std::{
    panic::{catch_unwind, AssertUnwindSafe},
    ptr,
};
const OK: u32 = 0;
const INVALID: u32 = 1;
const INTERNAL: u32 = 2;
const BUSY: u32 = 3;
const CAPACITY: u32 = 4;
const BAD_SAVE: u32 = 8;
fn code(e: V3Error) -> u32 {
    match e {
        V3Error::Invalid => INVALID,
        V3Error::Busy => BUSY,
        V3Error::Capacity => CAPACITY,
        V3Error::NoRoute => 5,
        V3Error::Insufficient => 6,
        V3Error::UnresolvedCanon => 7,
        V3Error::BadSave => BAD_SAVE,
        V3Error::Overflow => INTERNAL,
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
    let w = unsafe { &mut *p };
    if w.spatial_version() != 20 {
        return Err(V3Error::Invalid);
    }
    Ok(w)
}
unsafe fn put<T>(p: *mut T, value: T) -> Result<(), V3Error> {
    check(p)?;
    unsafe { p.write(value) };
    Ok(())
}
const RES: [Resource; 6] = [
    Resource::Food,
    Resource::Water,
    Resource::Wood,
    Resource::Stone,
    Resource::Fiber,
    Resource::Medicine,
];
fn resource(i: u32) -> Result<Resource, V3Error> {
    RES.get(i as usize).copied().ok_or(V3Error::Invalid)
}
fn life(l: Life) -> u32 {
    match l {
        Life::Alive => 1,
        Life::Dead => 2,
        Life::Guardian => 3,
        Life::RetiredSynthetic => 4,
    }
}
fn species(k: u32, d: u32) -> Result<SpeciesId, V3Error> {
    match (k, d) {
        (1, 0) => Ok(SpeciesId::Human),
        (2, n) if n > 0 => Ok(SpeciesId::SyntheticOther(n)),
        _ => Err(V3Error::Invalid),
    }
}
fn structure(k: u32) -> Result<StructureKind, V3Error> {
    match k {
        1 => Ok(StructureKind::BasicShelter),
        2 => Ok(StructureKind::BasicStorage),
        _ => Err(V3Error::Invalid),
    }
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
fn named(s: &str) -> Result<[u8; 80], V3Error> {
    if s.len() > 80 {
        return Err(V3Error::BadSave);
    }
    let mut n = [0; 80];
    n[..s.len()].copy_from_slice(s.as_bytes());
    Ok(n)
}
fn hash_bytes(h: &str) -> Result<[u8; 64], V3Error> {
    h.as_bytes().try_into().map_err(|_| V3Error::BadSave)
}
#[repr(C)]
pub struct HumanV20 {
    pub id: u64,
    pub parents: [u64; 2],
    pub guardians: [u64; 2],
    pub age: u32,
    pub stage: u32,
    pub role: u32,
    pub romantic_drive: u32,
    pub parenthood_drive: u32,
    pub relationship_count: u32,
    pub birth_present: u32,
    pub birth_day: u32,
    pub guardian_count: u32,
    pub former_guardian_count: u32,
}
#[repr(C)]
pub struct RomanceV20 {
    pub peer: u64,
    pub meetings: u32,
    pub attraction: u32,
    pub affection: u32,
    pub trust: u32,
    pub first_contact: u32,
    pub last_contact: u32,
    pub choice: u32,
    pub choice_day: u32,
    pub parenthood: u32,
    pub parenthood_day: u32,
    pub mutual: u32,
    pub commitment: u32,
    pub commitment_day: u32,
    pub mutual_commitment: u32,
}
#[repr(C)]
#[derive(Default)]
pub struct PregnancyRecordV20 {
    pub id: u64,
    pub gestator: u64,
    pub donor: u64,
    pub child: u64,
    pub present: u32,
    pub status: u32,
    pub conceived_day: u32,
    pub due_day: u32,
    pub updated_day: u32,
    pub finished_day: u32,
    pub risk: u32,
    pub nutrition_deficits: u32,
    pub intent_days: [u32; 2],
    pub parent_ages: [u32; 2],
}
fn pregnancy_record(p: Option<&PregnancyV5>) -> PregnancyRecordV20 {
    p.map_or_else(PregnancyRecordV20::default, |p| PregnancyRecordV20 {
        id: p.id,
        gestator: p.gestator,
        donor: p.donor,
        child: p.child.unwrap_or(0),
        present: 1,
        status: match p.status {
            PregnancyStatusV5::Ongoing => 1,
            PregnancyStatusV5::Ready => 2,
            PregnancyStatusV5::Born => 3,
            PregnancyStatusV5::Lost => 4,
        },
        conceived_day: p.conceived_day,
        due_day: p.due_day,
        updated_day: p.updated_day,
        finished_day: p.finished_day.unwrap_or(0),
        risk: u32::from(p.risk),
        nutrition_deficits: u32::from(p.nutrition_deficits),
        intent_days: p.intent_days,
        parent_ages: p.parent_ages,
    })
}
#[repr(C)]
pub struct FamilyEventC20 {
    pub id: u64,
    pub actor: u64,
    pub peer: u64,
    pub day: u32,
    pub kind: u32,
    pub amount: u32,
}
#[repr(C)]
pub struct FamilyEventSummaryV20 {
    pub counts: [u64; 12],
    pub oldest_id: u64,
    pub newest_id: u64,
    pub retained: u32,
}
#[repr(C)]
pub struct ConceptionSummaryV20 {
    pub attempts: u64,
    pub failed: u64,
    pub pregnancies: u64,
}
#[repr(C)]
pub struct ProgressV20 {
    pub core: ProgressV4,
    pub births: u32,
    pub family_events: u64,
}
#[repr(C)]
pub struct UpgradeReceiptV20 {
    pub source_version: u32,
    pub spatial_version: u32,
    pub completed_day: u32,
    pub pending_days: u32,
    pub entity_records: u32,
    pub initialized_positions: u32,
    pub source_hash: [u8; 64],
    pub spatial_hash: [u8; 64],
}
#[no_mangle]
pub extern "C" fn originai_v20_version() -> u32 {
    20
}
/// # Safety
/// out fresh writable aligned caller handle storage, disjoint from all worlds.
#[no_mangle]
pub unsafe extern "C" fn originai_v20_create(
    seed: u64,
    mode: u32,
    count: u32,
    out: *mut *mut WorldV3,
) -> u32 {
    guarded(|| {
        check(out)?;
        let w = match mode {
            0 if count == 5 => WorldV3::canonical_v20(seed),
            1 => WorldV3::synthetic_region_v20(seed, count as usize)?,
            _ => return Err(V3Error::Invalid),
        };
        unsafe { put(out, Box::into_raw(Box::new(w))) }
    })
}
/// Opt-in version-1 terrain contract; default create remains unchanged.
/// # Safety
/// bytes readable len, out fresh aligned disjoint caller handle storage.
#[no_mangle]
pub unsafe extern "C" fn originai_v20_create_local_terrain_v1(
    seed: u64,
    bytes: *const u8,
    len: u32,
    out: *mut *mut WorldV3,
) -> u32 {
    guarded(|| {
        check(bytes)?;
        check(out)?;
        if len == 0 || len as usize > MAX_LOCAL_TERRAIN_BYTES {
            return Err(V3Error::Capacity);
        }
        let contract = LocalTerrainContractV1::parse(unsafe {
            std::slice::from_raw_parts(bytes, len as usize)
        })?;
        if contract.native_seed_u64 != seed.to_string() {
            return Err(V3Error::Invalid);
        }
        let w = WorldV3::canonical_local_terrain_v1(contract)?;
        unsafe { put(out, Box::into_raw(Box::new(w))) }
    })
}
/// One explicit, idle-only, receipt-checked local chart expansion.
/// # Safety
/// Live exclusive handle, prior readable for 64 bytes, bytes readable for len.
#[no_mangle]
pub unsafe extern "C" fn originai_v20_extend_local_terrain_v2(
    handle: *mut WorldV3,
    prior: *const u8,
    bytes: *const u8,
    len: u32,
) -> u32 {
    guarded(|| {
        check(prior)?;
        check(bytes)?;
        if len == 0 || len as usize > MAX_LOCAL_TERRAIN_BYTES {
            return Err(V3Error::Capacity);
        }
        let w = unsafe { world(handle)? };
        let prior = std::str::from_utf8(unsafe { std::slice::from_raw_parts(prior, 64) })
            .map_err(|_| V3Error::Invalid)?;
        let candidate = LocalTerrainContractV1::parse_expansion_v2(unsafe {
            std::slice::from_raw_parts(bytes, len as usize)
        })?;
        w.extend_local_terrain_v2(prior, candidate)
    })
}
/// Returns the current checked source digest (schema 1 or 2); Invalid for ordinary v20 worlds.
/// # Safety
/// Live exclusive v20 handle and writable 64-byte disjoint output.
#[no_mangle]
pub unsafe extern "C" fn originai_v20_local_terrain_hash_v1(
    handle: *mut WorldV3,
    out: *mut u8,
) -> u32 {
    guarded(|| {
        check(out)?;
        let w = unsafe { world(handle)? };
        let c = w.local_terrain_contract_v1().ok_or(V3Error::Invalid)?;
        let h = hash_bytes(&c.source_hash()?)?;
        unsafe {
            ptr::copy_nonoverlapping(h.as_ptr(), out, 64);
        }
        Ok(())
    })
}
/// # Safety
/// Live exclusive v20 handle; never use after successful close.
#[no_mangle]
pub unsafe extern "C" fn originai_v20_close(handle: *mut WorldV3) -> u32 {
    guarded(|| {
        unsafe {
            world(handle)?;
            drop(Box::from_raw(handle));
        }
        Ok(())
    })
}
macro_rules! op{
    ($name:ident($($arg:ident:$t:ty),*)|$w:ident|$body:block)=>{
        /// # Safety
        /// Live exclusive v20 handle; caller-owned aligned disjoint pointer storage.
        #[no_mangle]pub unsafe extern "C" fn $name(handle:*mut WorldV3,$($arg:$t),*)->u32{
            guarded(||{let $w=unsafe{world(handle)?};$body})
        }
    }
}
op!(originai_v20_population(out:*mut PopulationV4)|w|{
    let mut tiers=[0;5];for e in w.entities().filter(|e|e.life()==Life::Alive){tiers[e.cognition_v4().ok_or(V3Error::BadSave)?.tier as usize]+=1;}
    unsafe{put(out,PopulationV4{next_entity_id:w.next_entity_id(),total_records:w.population_size() as u32,living_entities:w.get_living_entities() as u32,living_humans:w.get_living_humans(),completed_day:w.completed_day(),pending_days:w.pending_days(),game_over:u32::from(w.game_over()),tiers})}
});
op!(originai_v20_advance(days:u32,budget:u32,out:*mut ProgressV20)|w|{
    check(out)?;let old=w.aggregate_work_v4();let records=w.population_size();let events:u64=w.family_event_counts_v5().unwrap().iter().sum();
    let p=w.advance(days,budget)?;let total=w.aggregate_work_v4();let new_events:u64=w.family_event_counts_v5().unwrap().iter().sum();
    unsafe{put(out,ProgressV20{core:ProgressV4{completed_day:p.completed_day,actor_steps:p.actor_steps,work_used:p.work_used,pending_days:p.pending_days,
        in_progress_day:p.in_progress_day.unwrap_or(0),loaded_chunks:w.loaded_chunks() as u32,modified_chunks:w.modified_chunks() as u32,aggregate_work:(total-old) as u32,aggregate_total:total},
        births:(w.population_size()-records) as u32,family_events:new_events-events})}
});
op!(originai_v20_entity(id:u64,out:*mut EntityV3)|w|{
    let e=w.entity(id).ok_or(V3Error::Invalid)?;let(k,d)=match e.species(){SpeciesId::Human=>(1,0),SpeciesId::SyntheticOther(n)=>(2,n)};let p=e.position();let dest=e.destination().unwrap_or(Position::ORIGIN);
    unsafe{put(out,EntityV3{id,species_kind:k,species_detail:d,life:life(e.life()),age_years:e.age_years(),x:p.x,y:p.y,has_destination:u32::from(e.destination().is_some()),destination_x:dest.x,destination_y:dest.y,
        health:u32::from(e.health()),fatigue:u32::from(e.fatigue()),lod:e.cognition_v4().ok_or(V3Error::BadSave)?.tier as u32,skill:u32::from(e.mind().skill()),name_len:e.name().len() as u32,inventory:RES.map(|r|e.inventory(r)),name_utf8:named(e.name())?})}
});
/// Fixed-size additive receipt, caller-owned. No route calculation or storage.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RouteCellV1 {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlannedRouteV1 {
    pub id: u64,
    pub day: u32,
    pub count: u32,
    pub has_destination: u32,
    pub reserved: u32,
    pub current_x: i32,
    pub current_y: i32,
    pub destination_x: i32,
    pub destination_y: i32,
    pub cells: [RouteCellV1; ROUTE_LIMIT],
}
op!(originai_v20_planned_route_v1(id:u64,out:*mut PlannedRouteV1)|w|{
    check(out)?;
    if w.pending_days()!=0{return Err(V3Error::Busy)}
    let e=w.entity(id).filter(|e|e.life()==Life::Alive).ok_or(V3Error::Invalid)?;
    let route=e.planned_route_cells();let count=route.len();let current=e.position();
    let dest=e.destination();
    if count>ROUTE_LIMIT||!current.valid()||(count==0)!=dest.is_none(){return Err(V3Error::BadSave)}
    let mut cells=[RouteCellV1::default();ROUTE_LIMIT];let mut previous=current;
    for (i,p) in route.enumerate(){
        if !p.valid()||p.x.abs_diff(previous.x)+p.y.abs_diff(previous.y)!=1{return Err(V3Error::BadSave)}
        cells[i]=RouteCellV1{x:p.x,y:p.y};previous=p;
    }
    if let Some(p)=dest{if p!=previous{return Err(V3Error::BadSave)}}
    let end=dest.unwrap_or(Position::ORIGIN);
    unsafe{put(out,PlannedRouteV1{id,day:w.completed_day(),count:count as u32,has_destination:u32::from(dest.is_some()),reserved:0,current_x:current.x,current_y:current.y,destination_x:end.x,destination_y:end.y,cells})}
});
/// Opt-in actual movement receipt; fixed-size, no historical state.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommittedMovementReceiptV1 {
    pub id: u64,
    pub day: u32,
    pub count: u32,
    pub cells: [RouteCellV1; COMMITTED_MOVEMENT_V1_CELLS],
}
op!(originai_v20_observe_movement_v1(id:u64)|w|{
    w.observe_movement_v1(id)
});
op!(originai_v20_committed_movement_v1(id:u64,out:*mut CommittedMovementReceiptV1)|w|{
    check(out)?;
    let trace=w.committed_movement_v1(id)?;
    let mut cells=[RouteCellV1::default();COMMITTED_MOVEMENT_V1_CELLS];
    for (i,p) in trace.cells.iter().take(trace.count).enumerate(){
        cells[i]=RouteCellV1{x:p.x,y:p.y};
    }
    unsafe{put(out,CommittedMovementReceiptV1{id:trace.actor,day:trace.day,count:trace.count as u32,cells})}
});
#[cfg(test)]
mod planned_route_v1_tests {
    use super::*;
    use std::mem::MaybeUninit;

    #[test]
    fn exact_stored_native_path_and_no_hash_mutation() {
        let mut w = Box::new(WorldV3::canonical_v20(20261227));
        // Accepted routing primitive is used only in this exact internal
        // fixture; the independent C consumer exercises voluntary offers.
        w.request_destination(1, Position { x: 12, y: 0 }).unwrap();
        let expected: Vec<_> = w.entity(1).unwrap().planned_route_cells().collect();
        assert!(expected.len() >= 12);
        let mut before = [0; 64];
        let mut after = [0; 64];
        let mut r = MaybeUninit::<PlannedRouteV1>::uninit();
        unsafe {
            assert_eq!(originai_v20_hash(&mut *w, before.as_mut_ptr()), 0);
            assert_eq!(originai_v20_planned_route_v1(&mut *w, 1, r.as_mut_ptr()), 0);
            assert_eq!(originai_v20_hash(&mut *w, after.as_mut_ptr()), 0);
            let out = r.assume_init();
            assert_eq!(out.count as usize, expected.len());
            for (cell, actual) in out.cells.iter().zip(expected) {
                assert_eq!((cell.x, cell.y), (actual.x, actual.y));
            }
            assert_eq!(before, after);
        }
        assert_eq!(std::mem::size_of::<PlannedRouteV1>(), 808);
    }
}
op!(originai_v20_human(id:u64,out:*mut HumanV20)|w|{
    let e=w.entity(id).ok_or(V3Error::Invalid)?;let p=w.human_profile_v5(id).ok_or(V3Error::Invalid)?;
    let mut guardians=[0;2];for(i,&g)in p.guardians.iter().enumerate(){guardians[i]=g;}
    unsafe{put(out,HumanV20{id,parents:p.parents.unwrap_or([0;2]),guardians,age:e.age_years(),
        stage:match life_stage_v5(e.age_years()){LifeStageV5::Infant=>1,LifeStageV5::YoungChild=>2,LifeStageV5::Child=>3,LifeStageV5::Adolescent=>4,LifeStageV5::Adult=>5,LifeStageV5::Elder=>6},
        role:match p.role{HumanRole::Gestational=>1,HumanRole::Donor=>2,HumanRole::Unspecified=>3},
        romantic_drive:u32::from(p.romantic_drive),parenthood_drive:u32::from(p.parenthood_drive),relationship_count:p.romance.len() as u32,birth_present:u32::from(p.birth_day.is_some()),birth_day:p.birth_day.unwrap_or(0),guardian_count:p.guardians.len() as u32,former_guardian_count:p.former_guardians.len() as u32})}
});
op!(originai_v20_romance(id:u64,index:u32,out:*mut RomanceV20)|w|{
    let r=w.human_profile_v5(id).and_then(|p|p.romance.get(index as usize)).ok_or(V3Error::Invalid)?;
    unsafe{put(out,RomanceV20{peer:r.peer,meetings:u32::from(r.meetings),attraction:u32::from(r.attraction),affection:u32::from(r.affection),trust:u32::from(r.trust),first_contact:r.first_contact,last_contact:r.last_contact,
        choice:match r.choice{RomanceChoice::Undecided=>0,RomanceChoice::Interested=>1,RomanceChoice::Love=>2,RomanceChoice::Declined=>3,RomanceChoice::Withdrawn=>4},choice_day:r.choice_day,
        parenthood:match r.parenthood{ParenthoodChoice::Undecided=>0,ParenthoodChoice::Willing=>1,ParenthoodChoice::Declined=>2,ParenthoodChoice::Postponed=>3},parenthood_day:r.parenthood_day,mutual:u32::from(w.mutually_in_love_v5(id,r.peer)),commitment:match r.commitment{CommitmentChoice::Undecided=>0,CommitmentChoice::Willing=>1,CommitmentChoice::Declined=>2,CommitmentChoice::Withdrawn=>3},commitment_day:r.commitment_day,mutual_commitment:u32::from(w.mutually_committed_v5(id,r.peer))})}
});
op!(originai_v20_parenthood_gate(a:u64,b:u64,out:*mut u32)|w|{
    if a==b||w.entity(a).is_none()||w.entity(b).is_none(){return Err(V3Error::Invalid);}
    let result=match w.parenthood_gate_v5(a,b){ParenthoodGateV5::Eligible=>1,ParenthoodGateV5::NotHuman=>2,ParenthoodGateV5::NotAdult=>3,ParenthoodGateV5::NotLiving=>4,
        ParenthoodGateV5::CloseKin=>5,ParenthoodGateV5::NotMutualLove=>6,ParenthoodGateV5::NotSharedIntent=>7,ParenthoodGateV5::IncompatibleBiology=>8,ParenthoodGateV5::HealthOrNeeds=>9,ParenthoodGateV5::NotCoLocated=>10,ParenthoodGateV5::StaleIntent=>11,ParenthoodGateV5::RecentCoercion=>12};
    unsafe{put(out,result)}
});
op!(originai_v20_offer_guardianship(adult:u64,child:u64,out:*mut u32)|w|{
    check(out)?;let r=w.offer_guardianship_v5(adult,child)?;
    unsafe{put(out,match r{GuardianReplyV5::Accepted=>1,GuardianReplyV5::RefusedCapacity=>2,GuardianReplyV5::RefusedAdult=>3,GuardianReplyV5::RefusedChild=>4,GuardianReplyV5::RefusedHealth=>5})}
});
op!(originai_v20_refuse_coercion(a:u64,b:u64)|w|{w.refuse_coercion_v5(a,b)});
op!(originai_v20_conceptions(out:*mut ConceptionSummaryV20)|w|{
    let(attempts,failed,pregnancies)=w.conception_counts_v5().ok_or(V3Error::Invalid)?;
    unsafe{put(out,ConceptionSummaryV20{attempts,failed,pregnancies})}
});
op!(originai_v20_pregnancy(id:u64,out:*mut PregnancyRecordV20)|w|{
    let p=w.pregnancy_v5(id).ok_or(V3Error::Invalid)?;unsafe{put(out,pregnancy_record(Some(p)))}
});
op!(originai_v20_active_pregnancy(actor:u64,out:*mut PregnancyRecordV20)|w|{
    if w.human_profile_v5(actor).is_none(){return Err(V3Error::Invalid);}
    unsafe{put(out,pregnancy_record(w.active_pregnancy_v5(actor)))}
});
op!(originai_v20_family_events(out:*mut FamilyEventSummaryV20)|w|{
    let counts=w.family_event_counts_v5().ok_or(V3Error::Invalid)?;
    let mut oldest=0;let mut newest=0;let mut retained=0;
    for e in w.family_events_v5(){if retained==0{oldest=e.id;}newest=e.id;retained+=1;}
    unsafe{put(out,FamilyEventSummaryV20{counts,oldest_id:oldest,newest_id:newest,retained})}
});
op!(originai_v20_family_event(id:u64,out:*mut FamilyEventC20)|w|{
    let e=w.family_events_v5().find(|e|e.id==id).ok_or(V3Error::Invalid)?;
    unsafe{put(out,FamilyEventC20{id:e.id,actor:e.actor,peer:e.peer,day:e.day,kind:u32::from(e.kind as u8)+1,amount:e.amount})}
});
op!(originai_v20_interest(enabled:u32,x:i32,y:i32,detailed:u32,local:u32,settlement:u32,regional:u32)|w|{
    if enabled>1{return Err(V3Error::Invalid);}w.configure_interest_v4(InterestV4{focus:(enabled==1).then_some(Position{x,y}),detailed,local,settlement,regional})
});
op!(originai_v20_gather(actor:u64,r:u32,amount:u32)|w|{w.gather(actor,resource(r)?,amount)});
op!(originai_v20_transfer(from:u64,to:u64,r:u32,amount:u32)|w|{w.transfer(from,to,resource(r)?,amount)});
op!(originai_v20_deposit(actor:u64,settlement:u64,r:u32,amount:u32)|w|{w.deposit(actor,settlement,resource(r)?,amount)});
op!(originai_v20_withdraw(actor:u64,settlement:u64,r:u32,amount:u32)|w|{w.withdraw(actor,settlement,resource(r)?,amount)});
op!(originai_v20_build(actor:u64,settlement:u64,kind:u32)|w|{w.propose_structure(actor,settlement,structure(kind)?)});
op!(originai_v20_cancel_build(actor:u64,settlement:u64)|w|{w.cancel_structure(actor,settlement)});
op!(originai_v20_spawn_synthetic(kind:u32,detail:u32,age:u32,x:i32,y:i32,out:*mut u64)|w|{
    check(out)?;let id=w.spawn_synthetic(species(kind,detail)?,age,Position{x,y})?;unsafe{put(out,id)}
});
op!(originai_v20_retire_synthetic(id:u64)|w|{w.retire_synthetic(id)});
op!(originai_v20_establish(actor:u64,name:*const u8,len:u32,out:*mut u64)|w|{
    check(name)?;check(out)?;if len==0||len>80{return Err(V3Error::Invalid);}
    let name=std::str::from_utf8(unsafe{std::slice::from_raw_parts(name,len as usize)}).map_err(|_|V3Error::Invalid)?;
    let id=w.establish_settlement(actor,name)?;unsafe{put(out,id)}
});
op!(originai_v20_invite(settlement:u64,actor:u64,out:*mut u32)|w|{
    check(out)?;let accepted=w.invite_member(settlement,actor)?;unsafe{put(out,u32::from(accepted))}
});
op!(originai_v20_leave(actor:u64)|w|{w.leave_settlement(actor)});
op!(originai_v20_offer_travel(actor:u64,x:i32,y:i32,out:*mut u32)|w|{
    check(out)?;let r=w.offer_destination(actor,Position{x,y})?;unsafe{put(out,match r{TravelReply::Accepted=>1,TravelReply::RefusedHealth=>2,TravelReply::RefusedScarcity=>3,TravelReply::RefusedWeather=>4,TravelReply::RefusedPreference=>5,TravelReply::RefusedNoRoute=>6})}
});
op!(originai_v20_offer_migration(actor:u64,destination:u64,out:*mut u32)|w|{
    check(out)?;let r=w.offer_migration_v4(actor,destination)?;unsafe{put(out,match r{MigrationReply::Accepted=>1,MigrationReply::RefusedHealth=>2,MigrationReply::RefusedPreference=>3,MigrationReply::RefusedNoRoute=>4,MigrationReply::RefusedExisting=>5})}
});
op!(originai_v20_post_supply(actor:u64,settlement:u64,r:u32,amount:u32,priority:u32,out:*mut u64)|w|{
    check(out)?;let id=w.post_supply_v4(actor,settlement,resource(r)?,amount,u8::try_from(priority).map_err(|_|V3Error::Invalid)?)?;unsafe{put(out,id)}
});
op!(originai_v20_cancel_supply(actor:u64,task:u64)|w|{w.cancel_supply_v4(actor,task)});
op!(originai_v20_abandon_task(actor:u64)|w|{w.abandon_task_v4(actor)});
op!(originai_v20_chunk(x:i32,y:i32,out:*mut ChunkV3)|w|{
    check(out)?;let c=w.query_chunk(ChunkCoord{x,y})?;unsafe{put(out,ChunkV3{x,y,terrain:terrain(c.terrain),travel_cost:c.terrain.travel_cost().map_or(0,u32::from),capacity:c.capacity,available:c.available})}
});
/// Additive caller-owned receipt of the actual completed native day's weather
/// at a checked native chunk. No cache refresh, future query, state or model changes.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompletedWeatherV20V1 {
    pub schema: u32,
    pub day: u32,
    pub x: i32,
    pub y: i32,
    pub temperature_deci_c: i32,
    pub rainfall_mm: u32,
    pub wind_kmh: u32,
    pub drought: u32,
    pub storm: u32,
    pub heat_exposure: u32,
    pub cold_exposure: u32,
}
const _: [(); 44] = [(); std::mem::size_of::<CompletedWeatherV20V1>()];
impl CompletedWeatherV20V1 {
    fn new(x: i32, y: i32, day: u32, a: crate::environment_v3::Weather) -> Self {
        Self {
            schema: 1,
            day,
            x,
            y,
            temperature_deci_c: i32::from(a.temperature_deci_c),
            rainfall_mm: u32::from(a.rainfall_mm),
            wind_kmh: u32::from(a.wind_kmh),
            drought: u32::from(a.drought),
            storm: u32::from(a.storm),
            heat_exposure: u32::from(a.heat_exposure),
            cold_exposure: u32::from(a.cold_exposure),
        }
    }
}
op!(originai_v20_completed_weather_v1(chunk_x:i32,chunk_y:i32,out:*mut CompletedWeatherV20V1)|w|{
    check(out)?;
    if w.pending_days()!=0{return Err(V3Error::Busy)}
    let x=chunk_x.checked_mul(CHUNK_SIDE).ok_or(V3Error::Invalid)?;
    let y=chunk_y.checked_mul(CHUNK_SIDE).ok_or(V3Error::Invalid)?;
    let day=w.completed_day();
    // Exact existing environmental model, including checked mapped terrain class.
    let a=w.weather_at(Position{x,y},day)?;
    unsafe{put(out,CompletedWeatherV20V1::new(chunk_x,chunk_y,day,a))}
});

#[cfg(test)]
mod completed_weather_tests {
    use super::*;
    fn receipt(w: &mut WorldV3, x: i32, y: i32) -> CompletedWeatherV20V1 {
        let mut out = CompletedWeatherV20V1::default();
        assert_eq!(
            unsafe { originai_v20_completed_weather_v1(w, x, y, &mut out) },
            OK
        );
        out
    }
    #[test]
    fn completed_weather_exact_model_deterministic_no_cache_or_state_mutation() {
        let mut w = WorldV3::canonical_v20(20261227);
        let hash = w.hash().unwrap();
        let compact = w.to_compact_v20().unwrap();
        let loaded = w.loaded_chunks();
        let modified = w.modified_chunks();
        for (x, y) in [(0, 0), (-1, -1), (624999, -625000), (-2, 3)] {
            let a = w
                .weather_at(
                    Position {
                        x: x * CHUNK_SIDE,
                        y: y * CHUNK_SIDE,
                    },
                    0,
                )
                .unwrap();
            let expected = CompletedWeatherV20V1::new(x, y, 0, a);
            assert_eq!(receipt(&mut w, x, y), expected);
            assert_eq!(receipt(&mut w, x, y), expected);
        }
        assert_eq!(w.hash().unwrap(), hash);
        assert_eq!(w.to_compact_v20().unwrap(), compact);
        assert_eq!(w.loaded_chunks(), loaded);
        assert_eq!(w.modified_chunks(), modified);
        let sentinel = CompletedWeatherV20V1 {
            schema: 99,
            ..Default::default()
        };
        let mut out = sentinel;
        for (x, y) in [(i32::MAX, 0), (i32::MIN, 0), (625000, 0), (-625001, 0)] {
            assert_eq!(
                unsafe { originai_v20_completed_weather_v1(&mut w, x, y, &mut out) },
                INVALID
            );
            assert_eq!(out, sentinel);
        }
        assert_eq!(
            unsafe { originai_v20_completed_weather_v1(&mut w, 0, 0, ptr::null_mut()) },
            INVALID
        );
        let mut replay = WorldV3::from_compact_v20(&compact).unwrap();
        w.advance(1, 1).unwrap();
        assert!(w.pending_days() > 0);
        let partial = w.hash().unwrap();
        assert_eq!(
            unsafe { originai_v20_completed_weather_v1(&mut w, 0, 0, &mut out) },
            BUSY
        );
        assert_eq!(out, sentinel);
        assert_eq!(w.hash().unwrap(), partial);
        while w.pending_days() > 0 {
            w.advance(0, 3).unwrap();
        }
        replay.advance(1, u32::MAX).unwrap();
        let current = receipt(&mut w, 0, 0);
        assert_eq!(current.day, 1);
        assert_eq!(current, receipt(&mut replay, 0, 0));
        assert_eq!(w.hash().unwrap(), replay.hash().unwrap());
    }
    #[test]
    fn completed_weather_uses_actual_mapped_source_and_expansion_without_discovery() {
        let old = LocalTerrainContractV1::parse(include_bytes!(
            "../tests/fixtures/local_terrain_actual_v1.json"
        ))
        .unwrap();
        let prior = old.source_hash().unwrap();
        let next = LocalTerrainContractV1::parse_expansion_v2(include_bytes!(
            "../tests/fixtures/local_terrain_actual_expanded_v2.json"
        ))
        .unwrap();
        let mut w = WorldV3::canonical_local_terrain_v1(old).unwrap();
        let origin = ChunkCoord { x: 0, y: 0 };
        let expected =
            crate::environment_v3::weather_for_terrain(20261227, origin, 0, Terrain::Forest);
        assert_eq!(
            receipt(&mut w, 0, 0),
            CompletedWeatherV20V1::new(0, 0, 0, expected)
        );
        let mut default = WorldV3::canonical_v20(20261227);
        let standard = receipt(&mut default, 0, 0);
        assert_ne!(
            standard.temperature_deci_c,
            i32::from(expected.temperature_deci_c)
        );
        let hash = w.hash().unwrap();
        let sentinel = CompletedWeatherV20V1 {
            schema: 99,
            ..Default::default()
        };
        let mut out = sentinel;
        assert_eq!(
            unsafe { originai_v20_completed_weather_v1(&mut w, 2, 0, &mut out) },
            INVALID
        );
        assert_eq!(out, sentinel);
        assert_eq!(w.hash().unwrap(), hash);
        w.extend_local_terrain_v2(&prior, next).unwrap();
        let expected = crate::environment_v3::weather_for_terrain(
            20261227,
            ChunkCoord { x: 2, y: 0 },
            0,
            Terrain::Forest,
        );
        let hash = w.hash().unwrap();
        assert_eq!(
            receipt(&mut w, 2, 0),
            CompletedWeatherV20V1::new(2, 0, 0, expected)
        );
        let mut restored = WorldV3::from_compact_v20(&w.to_compact_v20().unwrap()).unwrap();
        assert_eq!(receipt(&mut restored, 2, 0), receipt(&mut w, 2, 0));
        assert_eq!(w.hash().unwrap(), hash);
        assert_eq!(w.loaded_chunks(), 0);
        assert_eq!(w.modified_chunks(), 0);
        assert_eq!(
            unsafe { originai_v20_completed_weather_v1(&mut w, 3, 0, &mut out) },
            INVALID
        );
        let shore = LocalTerrainContractV1::parse(include_bytes!(
            "../tests/fixtures/local_terrain_actual_expansion_shore_v1.json"
        ))
        .unwrap();
        let prior = shore.source_hash().unwrap();
        let expanded = LocalTerrainContractV1::parse_expansion_v2(include_bytes!(
            "../tests/fixtures/local_terrain_actual_expansion_shore_v2.json"
        ))
        .unwrap();
        let mut shore_world = WorldV3::canonical_local_terrain_v1(shore).unwrap();
        shore_world
            .extend_local_terrain_v2(&prior, expanded)
            .unwrap();
        let hash = shore_world.hash().unwrap();
        assert_eq!(
            unsafe { originai_v20_completed_weather_v1(&mut shore_world, -2, 0, &mut out) },
            INVALID
        );
        assert_eq!(out, sentinel);
        assert_eq!(shore_world.hash().unwrap(), hash);
        assert_eq!(shore_world.loaded_chunks(), 0);
    }
}
op!(originai_v20_settlement(id:u64,out:*mut SettlementV3)|w|{
    let s=w.settlement(id).ok_or(V3Error::Invalid)?;let p=s.position();let(kind,work,required)=s.project().map_or((0,0,0),|p|(match p.kind(){StructureKind::BasicShelter=>1,StructureKind::BasicStorage=>2},p.completed_work(),p.required_work()));
    unsafe{put(out,SettlementV3{id,x:p.x,y:p.y,member_count:s.members().count() as u32,capacity:s.capacity(),shelter:u32::from(s.has_shelter()),storage:u32::from(s.has_storage()),project_kind:kind,project_work:work,project_required:required,name_len:s.name().len() as u32,stock:RES.map(|r|s.stock(r)),name_utf8:named(s.name())?})}
});
op!(originai_v20_execution(out:*mut ExecutionV4)|w|{
    unsafe{put(out,ExecutionV4{workers:1,parallel_supported:0,route_cache_entries:w.route_cache_size() as u32,route_cache_limit:128,loaded_chunks:w.loaded_chunks() as u32,chunk_cache_limit:MAX_CACHED_CHUNKS as u32})}
});
op!(originai_v20_set_workers(count:u32)|_w|{if count==1{Ok(())}else{Err(V3Error::Invalid)}});
op!(originai_v20_clear_caches() | w | {
    w.clear_route_cache();
    w.unload_cached_chunks();
    Ok(())
});
op!(originai_v20_hash(out:*mut u8)|w|{
    check(out)?;let h=hash_bytes(&w.hash()?)?;unsafe{ptr::copy_nonoverlapping(h.as_ptr(),out,64);}Ok(())
});
op!(originai_v20_save(format:u32,buffer:*mut u8,capacity:u32,out_len:*mut u32)|w|{
    check(out_len)?;if buffer.is_null()&&capacity!=0{return Err(V3Error::Invalid);}
    let bytes=match format{0=>w.to_compact_v20()?,1=>w.to_json()?,_=>return Err(V3Error::Invalid)};
    unsafe{put(out_len,bytes.len() as u32)?;}if buffer.is_null(){return Ok(());}
    if (capacity as usize)<bytes.len(){return Err(V3Error::Capacity);}
    unsafe{ptr::copy_nonoverlapping(bytes.as_ptr(),buffer,bytes.len());}Ok(())
});
/// # Safety
/// bytes readable len, out fresh aligned disjoint caller storage.
#[no_mangle]
pub unsafe extern "C" fn originai_v20_load(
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
        let b = unsafe { std::slice::from_raw_parts(bytes, len as usize) };
        let w = if b.starts_with(&COMPACT_MAGIC_V20) {
            WorldV3::from_compact_v20(b)?
        } else {
            WorldV3::from_json(b)?
        };
        if w.spatial_version() != 20 {
            return Err(V3Error::BadSave);
        }
        unsafe { put(out, Box::into_raw(Box::new(w))) }
    })
}
/// # Safety
/// bytes readable; out/receipt fresh writable aligned disjoint.
#[no_mangle]
pub unsafe extern "C" fn originai_v20_migrate(
    bytes: *const u8,
    len: u32,
    out: *mut *mut WorldV3,
    receipt: *mut UpgradeReceiptV20,
) -> u32 {
    match catch_unwind(AssertUnwindSafe(|| -> Result<u32, V3Error> {
        check(bytes)?;
        check(out)?;
        check(receipt)?;
        if len == 0 || len as usize > MAX_SAVE_BYTES {
            return Err(V3Error::Capacity);
        }
        let b = unsafe { std::slice::from_raw_parts(bytes, len as usize) };
        let (w, r) = match migrate_to_v20(b) {
            Ok(x) => x,
            Err(MigrationV20Error::BadSave) => return Ok(BAD_SAVE),
            Err(MigrationV20Error::Capacity) => return Ok(CAPACITY),
            Err(MigrationV20Error::NonSpatialHistory) => return Ok(9),
            Err(MigrationV20Error::UnsafeBoundary) => return Ok(10),
            Err(MigrationV20Error::AlreadyModern) => return Ok(11),
            Err(MigrationV20Error::NotCanonical) => return Ok(12),
        };
        let old = hash_bytes(&r.source_hash)?;
        let new = hash_bytes(&r.spatial_hash)?;
        unsafe {
            put(
                receipt,
                UpgradeReceiptV20 {
                    source_version: r.source_version,
                    spatial_version: r.spatial_version,
                    completed_day: r.completed_day,
                    pending_days: r.pending_days,
                    entity_records: r.entity_records,
                    initialized_positions: u32::from(r.initialized_positions),
                    source_hash: old,
                    spatial_hash: new,
                },
            )?;
            put(out, Box::into_raw(Box::new(w)))?;
        }
        Ok(OK)
    })) {
        Ok(Ok(s)) => s,
        Ok(Err(e)) => code(e),
        Err(_) => INTERNAL,
    }
}

#[repr(C)]
pub struct HumanGenomeC20 {
    pub appearance_seed: u64,
    pub physical: [u32; 8],
    pub temperament: [u32; 5],
    pub founder_lineage_mask: u32,
}
op!(originai_v20_genome(id:u64,out:*mut HumanGenomeC20)|w|{
    let g=w.genome_v5(id).ok_or(V3Error::Invalid)?;
    unsafe{put(out,HumanGenomeC20{appearance_seed:g.appearance_seed,physical:g.physical.map(u32::from),temperament:g.temperament.map(u32::from),founder_lineage_mask:u32::from(g.founder_lineage_mask)})}
});
op!(originai_v20_bottleneck_unresolved(out:*mut u32)|w|{
    unsafe{put(out,u32::from(w.founder_bottleneck_unresolved_v5().ok_or(V3Error::Invalid)?))}
});
op!(originai_v20_former_guardian(actor:u64,index:u32,out:*mut u64)|w|{
    let id=w.human_profile_v5(actor).and_then(|p|p.former_guardians.get(index as usize)).copied().ok_or(V3Error::Invalid)?;
    unsafe{put(out,id)}
});

// Additive v6 economy, conditions, crops and primitive utility operations.
const RECIPES_V6: [RecipeV6; 17] = [
    RecipeV6::PrimitiveTool,
    RecipeV6::SplitTimber,
    RecipeV6::DressStone,
    RecipeV6::TwistFiber,
    RecipeV6::RecoverFuel,
    RecipeV6::RecoverAggregate,
    RecipeV6::Compost,
    RecipeV6::RecoverToolParts,
    RecipeV6::RepairShelter,
    RecipeV6::RepairStorage,
    RecipeV6::DemolishShelter,
    RecipeV6::DemolishStorage,
    RecipeV6::SelectSeed,
    RecipeV6::PlantCrop,
    RecipeV6::HarvestCrop,
    RecipeV6::TreatWater,
    RecipeV6::HeatCamp,
];
fn recipe_v6(i: u32) -> Result<RecipeV6, V3Error> {
    RECIPES_V6.get(i as usize).copied().ok_or(V3Error::Invalid)
}
fn good_v6(i: u32) -> Result<GoodV6, V3Error> {
    GOODS_V6.get(i as usize).copied().ok_or(V3Error::Invalid)
}
#[repr(C)]
pub struct RecipeC20 {
    pub raw: [u32; 6],
    pub input: [u32; GOODS_COUNT],
    pub output: [u32; GOODS_COUNT],
    pub labor: u32,
    pub skill: u32,
    pub needs_tool: u32,
    pub special: u32,
}
#[repr(C)]
pub struct ProcessingC20 {
    pub id: u64,
    pub settlement: u64,
    pub worker: u64,
    pub recipe: u32,
    pub state: u32,
    pub priority: u32,
    pub posted_day: u32,
    pub progress: u32,
    pub required: u32,
    pub lease_until: u32,
    pub refusals: u32,
    pub releases: u32,
    pub result_units: u32,
    pub raw: [u32; 6],
    pub goods: [u32; GOODS_COUNT],
}
#[repr(C)]
pub struct GoodsC20 {
    pub amounts: [u32; GOODS_COUNT],
    pub tool_uses: u32,
    pub food_exposure: u32,
    pub spoiled: u64,
}
#[repr(C)]
pub struct EconomyTotalsC20 {
    pub raw_processed: [u64; 6],
    pub raw_spoiled: [u64; 6],
    pub created: [u64; GOODS_COUNT],
    pub used: [u64; GOODS_COUNT],
    pub structural_inputs: [u64; 6],
    pub structural_salvage: [u64; 6],
    pub structural_discard: [u64; 6],
    pub sown_seeds: u64,
    pub failed_crops: u64,
    pub cultivated_food: u64,
    pub irrigation_water: u64,
    pub potable_consumed: u64,
}
#[repr(C)]
#[derive(Default)]
pub struct ConditionC20 {
    pub present: u32,
    pub durability: u32,
    pub built_day: u32,
    pub last_inspection: u32,
    pub repairs: u32,
    pub material: [u32; 6],
}
#[repr(C)]
#[derive(Default)]
pub struct CropC20 {
    pub present: u32,
    pub planted_day: u32,
    pub last_growth_day: u32,
    pub growth: u32,
    pub moisture: u32,
    pub health: u32,
    pub fertility: u32,
    pub irrigated: u32,
    pub dry_days: u32,
    pub ripe: u32,
    pub yield_units: u32,
}
#[repr(C)]
pub struct UtilityC20 {
    pub last_heat_day: u32,
    pub heat_jobs: u32,
    pub treatment_jobs: u32,
}
op!(originai_v20_recipe(id:u32,out:*mut RecipeC20)|_w|{
 let r=recipe_v6(id)?;
 unsafe{put(out,RecipeC20{raw:r.raw(),input:r.inputs(),output:r.outputs(),labor:r.labor(),skill:u32::from(r.skill()),needs_tool:u32::from(r.needs_tool()),special:u32::from(r.structural_job()||r.farm_job())})}
});
op!(originai_v20_processing_count(out:*mut u32)|w|{unsafe{put(out,w.processing_jobs_v6().count() as u32)}});
op!(originai_v20_offer_processing(actor:u64,settlement:u64,recipe:u32,priority:u32,out:*mut u64)|w|{
 check(out)?;let priority=u8::try_from(priority).map_err(|_|V3Error::Invalid)?;
 let id=w.offer_processing_v6(actor,settlement,recipe_v6(recipe)?,priority)?;unsafe{put(out,id)}
});
op!(originai_v20_cancel_processing(actor:u64,id:u64)|w|{w.cancel_processing_v6(actor,id)});
op!(originai_v20_processing(id:u64,out:*mut ProcessingC20)|w|{
 let j=w.processing_job_v6(id).ok_or(V3Error::Invalid)?;
 let r=RECIPES_V6.iter().position(|r|*r==j.recipe).ok_or(V3Error::BadSave)? as u32;
 let state=match j.state{ProcessingStateV6::Open=>1,ProcessingStateV6::Completed=>2,ProcessingStateV6::Cancelled=>3};
 unsafe{put(out,ProcessingC20{id:j.id,settlement:j.settlement,worker:j.worker.unwrap_or(0),recipe:r,state,priority:u32::from(j.priority),posted_day:j.posted_day,progress:j.progress,required:j.required,lease_until:j.lease_until,refusals:j.refusals,releases:j.releases,result_units:j.result_units,raw:j.raw,goods:j.goods})}
});
op!(originai_v20_goods(settlement:u64,out:*mut GoodsC20)|w|{
 let quantities=w.goods_stock_v6(settlement).ok_or(V3Error::Invalid)?;
 let(t,e,s)=w.storage_metrics_v6(settlement).ok_or(V3Error::Invalid)?;
 unsafe{put(out,GoodsC20{amounts:quantities,tool_uses:t,food_exposure:e,spoiled:s})}
});
op!(originai_v20_personal_goods(actor:u64,out:*mut GoodsC20)|w|{
 let amounts=w.personal_goods_v6(actor).ok_or(V3Error::Invalid)?;
 unsafe{put(out,GoodsC20{amounts,tool_uses:0,food_exposure:0,spoiled:0})}
});
op!(originai_v20_withdraw_good(actor:u64,settlement:u64,good:u32,amount:u32)|w|{w.withdraw_good_v6(actor,settlement,good_v6(good)?,amount)});
op!(originai_v20_deposit_good(actor:u64,settlement:u64,good:u32,amount:u32)|w|{w.deposit_good_v6(actor,settlement,good_v6(good)?,amount)});
op!(originai_v20_transfer_good(from:u64,to:u64,good:u32,amount:u32)|w|{w.transfer_good_v6(from,to,good_v6(good)?,amount)});
op!(originai_v20_economy_totals(out:*mut EconomyTotalsC20)|w|{
 let(p,s,c,u)=w.processing_totals_v6().ok_or(V3Error::Invalid)?;
 let(inputs,salvage,discard)=w.structural_totals_v6().ok_or(V3Error::Invalid)?;
 let(seed,failed,crop,water)=w.agriculture_totals_v6().ok_or(V3Error::Invalid)?;
 unsafe{put(out,EconomyTotalsC20{raw_processed:p,raw_spoiled:s,created:c,used:u,structural_inputs:inputs,structural_salvage:salvage,structural_discard:discard,sown_seeds:seed,failed_crops:failed,cultivated_food:crop,irrigation_water:water,potable_consumed:w.potable_consumed_v6()})}
});
op!(originai_v20_condition(settlement:u64,kind:u32,out:*mut ConditionC20)|w|{
 if w.settlement(settlement).is_none(){return Err(V3Error::Invalid);}
 let c=w.condition_v6(settlement,structure(kind)?).map_or_else(ConditionC20::default,|c|ConditionC20{present:1,durability:u32::from(c.durability),built_day:c.built_day,last_inspection:c.last_inspection,repairs:c.repairs,material:c.material});
 unsafe{put(out,c)}
});
op!(originai_v20_crop(settlement:u64,out:*mut CropC20)|w|{
 if w.settlement(settlement).is_none(){return Err(V3Error::Invalid);}
 let c=w.farm_plot_v6(settlement).map_or_else(CropC20::default,|c|CropC20{present:1,planted_day:c.planted_day,last_growth_day:c.last_growth_day,growth:u32::from(c.growth),moisture:u32::from(c.moisture),health:u32::from(c.health),fertility:u32::from(c.fertility),irrigated:c.irrigated,dry_days:u32::from(c.dry_days),ripe:u32::from(c.ripe()),yield_units:c.yield_units()});
 unsafe{put(out,c)}
});
op!(originai_v20_utilities(settlement:u64,out:*mut UtilityC20)|w|{
 let u=w.utilities_v6(settlement).ok_or(V3Error::Invalid)?;
 unsafe{put(out,UtilityC20{last_heat_day:u.last_heat_day,heat_jobs:u.heat_jobs,treatment_jobs:u.treatment_jobs})}
});

#[repr(C)]
pub struct BarterLegC20 {
    pub kind: u32,
    pub asset: u32,
    pub amount: u32,
}
fn barter_leg_c6(kind: u32, asset: u32, amount: u32) -> Result<BarterLegV6, V3Error> {
    let asset = match kind {
        0 => BarterAssetV6::Raw(resource(asset)?),
        1 => BarterAssetV6::Good(good_v6(asset)?),
        _ => return Err(V3Error::Invalid),
    };
    Ok(BarterLegV6 { asset, amount })
}
fn barter_leg_out_c6(l: BarterLegV6) -> BarterLegC20 {
    let (kind, asset) = match l.asset {
        BarterAssetV6::Raw(r) => (0, r as u32),
        BarterAssetV6::Good(g) => (1, g as u32),
    };
    BarterLegC20 {
        kind,
        asset,
        amount: l.amount,
    }
}
#[repr(C)]
pub struct BarterC20 {
    pub id: u64,
    pub maker: u64,
    pub receiver: u64,
    pub offered: BarterLegC20,
    pub requested: BarterLegC20,
    pub posted_day: u32,
    pub expires_day: u32,
    pub resolved: u32,
    pub resolved_day: u32,
    pub status: u32,
}
op!(originai_v20_barter_count(out:*mut u32)|w|{unsafe{put(out,w.barter_offers_v6().count() as u32)}});
op!(originai_v20_offer_barter(maker:u64,receiver:u64,off_kind:u32,off_asset:u32,off_amount:u32,req_kind:u32,req_asset:u32,req_amount:u32,out:*mut u64)|w|{
    check(out)?;let offered=barter_leg_c6(off_kind,off_asset,off_amount)?;let requested=barter_leg_c6(req_kind,req_asset,req_amount)?;
    let id=w.offer_barter_v6(maker,receiver,offered,requested)?;unsafe{put(out,id)}
});
op!(originai_v20_cancel_barter(maker:u64,id:u64)|w|{w.cancel_barter_v6(maker,id)});
op!(originai_v20_barter(id:u64,out:*mut BarterC20)|w|{
    let o=w.barter_offer_v6(id).ok_or(V3Error::Invalid)?;
    let status=match o.status{
        BarterStatusV6::Pending=>1,BarterStatusV6::Accepted=>2,BarterStatusV6::MakerRefused=>3,
        BarterStatusV6::ReceiverRefused=>4,BarterStatusV6::Unavailable=>5,BarterStatusV6::Cancelled=>6,
        BarterStatusV6::Expired=>7,BarterStatusV6::Separated=>8,BarterStatusV6::ParticipantEnded=>9,
    };
    unsafe{put(out,BarterC20{id:o.id,maker:o.maker,receiver:o.receiver,offered:barter_leg_out_c6(o.offered),requested:barter_leg_out_c6(o.requested),posted_day:o.posted_day,expires_day:o.expires_day,resolved:u32::from(o.resolved_day.is_some()),resolved_day:o.resolved_day.unwrap_or(0),status})}
});

#[repr(C)]
#[derive(Default)]
pub struct CouncilC20 {
    pub settlement: u64,
    pub organizer: u64,
    pub leader: u64,
    pub formed_day: u32,
    pub members: u32,
    pub opted_out: u32,
    pub term_ends: u32,
    pub next_election: u32,
    pub election_present: u32,
    pub election_closes: u32,
    pub candidates: u32,
    pub election_votes: u32,
    pub last_election_day: u32,
    pub last_electorate: u32,
    pub last_winner: u64,
    pub last_votes: u32,
    pub confidence: u32,
    pub policy: u32,
    pub policy_ballot_present: u32,
    pub proposed_policy: u32,
    pub policy_closes: u32,
    pub policy_votes: u32,
    pub last_policy_day: u32,
    pub last_policy_adopted: u32,
    pub adopted_policies: u64,
    pub rejected_policies: u64,
    pub present: u32,
}
#[repr(C)]
pub struct VoteC20 {
    pub voter: u64,
    pub candidate: u64,
    pub yes: u32,
}
#[repr(C)]
pub struct CouncilEventC20 {
    pub id: u64,
    pub settlement: u64,
    pub actor: u64,
    pub day: u32,
    pub kind: u32,
    pub amount: u32,
}
#[repr(C)]
pub struct CouncilEventsC20 {
    pub counts: [u64; 10],
    pub oldest: u64,
    pub newest: u64,
    pub retained: u32,
}
#[repr(C)]
#[derive(Default)]
pub struct PracticeC20 {
    pub origin_settlement: u64,
    pub learned_from: u64,
    pub level: u32,
    pub evidence_days: u32,
    pub transmissions: u32,
    pub last_present: u32,
    pub last_observed: u32,
}
#[repr(C)]
pub struct PersonCultureC20 {
    pub practices: [PracticeC20; 2],
}
#[repr(C)]
pub struct CommunityCultureC20 {
    pub participation_days: [u64; 2],
    pub transmitted: [u64; 2],
    pub cross_community_exposures: [u64; 2],
}
fn policy_c7(id: u32) -> Result<CouncilPolicyV7, V3Error> {
    match id {
        0 => Ok(CouncilPolicyV7::Balanced),
        1 => Ok(CouncilPolicyV7::FoodReserve),
        2 => Ok(CouncilPolicyV7::WaterReserve),
        _ => Err(V3Error::Invalid),
    }
}
op!(originai_v20_form_council(actor:u64,settlement:u64)|w|{w.form_council_v7(actor,settlement)});
op!(originai_v20_propose_policy(actor:u64,settlement:u64,policy:u32)|w|{w.propose_policy_v7(actor,settlement,policy_c7(policy)?)});
op!(originai_v20_request_council_exit(actor:u64,settlement:u64,out:*mut u32)|w|{
    check(out)?;let accepted=w.request_council_exit_v7(actor,settlement)?;unsafe{put(out,u32::from(accepted))}
});
op!(originai_v20_council(settlement:u64,out:*mut CouncilC20)|w|{
    if w.settlement(settlement).is_none(){return Err(V3Error::Invalid);}
    let o=w.council_v7(settlement).map_or_else(CouncilC20::default,|c|CouncilC20{
        settlement:c.settlement,organizer:c.organizer,leader:c.leader.unwrap_or(0),formed_day:c.formed_day,members:c.members.len() as u32,opted_out:c.opted_out.len() as u32,term_ends:c.term_ends,next_election:c.next_election,
        election_present:u32::from(c.election.is_some()),election_closes:c.election.as_ref().map_or(0,|e|e.closes),candidates:c.election.as_ref().map_or(0,|e|e.candidates.len() as u32),election_votes:c.election.as_ref().map_or(0,|e|e.votes.len() as u32),
        last_election_day:c.last_election.as_ref().map_or(0,|e|e.day),last_electorate:c.last_election.as_ref().map_or(0,|e|e.electorate),last_winner:c.last_election.as_ref().and_then(|e|e.winner).unwrap_or(0),last_votes:c.last_election.as_ref().map_or(0,|e|e.votes.len() as u32),confidence:c.confidence_percent(),
        policy:c.policy as u32,policy_ballot_present:u32::from(c.policy_ballot.is_some()),proposed_policy:c.policy_ballot.as_ref().map_or(0,|b|b.policy as u32),policy_closes:c.policy_ballot.as_ref().map_or(0,|b|b.closes),policy_votes:c.policy_ballot.as_ref().map_or(0,|b|b.votes.len() as u32),
        last_policy_day:c.last_policy.as_ref().map_or(0,|r|r.day),last_policy_adopted:u32::from(c.last_policy.as_ref().is_some_and(|r|r.adopted)),adopted_policies:c.adopted_policies,rejected_policies:c.rejected_policies,present:1});
    unsafe{put(out,o)}
});
op!(originai_v20_council_member(settlement:u64,index:u32,out:*mut u64)|w|{
    let id=w.council_v7(settlement).and_then(|c|c.members.iter().nth(index as usize)).copied().ok_or(V3Error::Invalid)?;
    unsafe{put(out,id)}
});
op!(originai_v20_election_vote(settlement:u64,last:u32,index:u32,out:*mut VoteC20)|w|{
    let c=w.council_v7(settlement).ok_or(V3Error::Invalid)?;
    let votes=match last{0=>c.election.as_ref().map(|e|&e.votes),1=>c.last_election.as_ref().map(|e|&e.votes),_=>None}.ok_or(V3Error::Invalid)?;
    let (&voter,&candidate)=votes.iter().nth(index as usize).ok_or(V3Error::Invalid)?;
    unsafe{put(out,VoteC20{voter,candidate,yes:1})}
});
op!(originai_v20_policy_vote(settlement:u64,last:u32,index:u32,out:*mut VoteC20)|w|{
    let c=w.council_v7(settlement).ok_or(V3Error::Invalid)?;
    let votes=match last{0=>c.policy_ballot.as_ref().map(|e|&e.votes),1=>c.last_policy.as_ref().map(|e|&e.votes),_=>None}.ok_or(V3Error::Invalid)?;
    let (&voter,&yes)=votes.iter().nth(index as usize).ok_or(V3Error::Invalid)?;
    unsafe{put(out,VoteC20{voter,candidate:0,yes:u32::from(yes)})}
});
op!(originai_v20_council_events(out:*mut CouncilEventsC20)|w|{
    let mut events=w.council_events_v7();let first=events.next().map_or(0,|e|e.id);let mut newest=first;let mut retained=u32::from(first!=0);
    for e in events{newest=e.id;retained+=1;}
    let counts=w.council_event_counts_v7().ok_or(V3Error::Invalid)?;
    unsafe{put(out,CouncilEventsC20{counts,oldest:first,newest,retained})}
});
op!(originai_v20_council_event(id:u64,out:*mut CouncilEventC20)|w|{
    let e=w.council_events_v7().find(|e|e.id==id).ok_or(V3Error::Invalid)?;
    unsafe{put(out,CouncilEventC20{id:e.id,settlement:e.settlement,actor:e.actor,day:e.day,kind:e.kind as u32,amount:e.amount})}
});
op!(originai_v20_person_culture(actor:u64,out:*mut PersonCultureC20)|w|{
    if w.entity(actor).is_none(){return Err(V3Error::Invalid);}
    let practices=w.person_culture_v7(actor).map_or_else(||[PracticeC20::default(),PracticeC20::default()],|c|c.practices.map(|r|PracticeC20{origin_settlement:r.origin_settlement.unwrap_or(0),learned_from:r.learned_from.unwrap_or(0),level:u32::from(r.level),evidence_days:r.evidence_days,transmissions:r.transmissions,last_present:u32::from(r.last_observed.is_some()),last_observed:r.last_observed.unwrap_or(0)}));
    unsafe{put(out,PersonCultureC20{practices})}
});
op!(originai_v20_community_culture(settlement:u64,out:*mut CommunityCultureC20)|w|{
    let c=w.community_culture_v7(settlement).ok_or(V3Error::Invalid)?;
    unsafe{put(out,CommunityCultureC20{participation_days:c.participation_days,transmitted:c.transmitted,cross_community_exposures:c.cross_community_exposures})}
});

#[repr(C)]
pub struct TreatyC20 {
    pub id: u64,
    pub settlements: [u64; 2],
    pub leaders: [u64; 2],
    pub contact_x: i32,
    pub contact_y: i32,
    pub posted_day: u32,
    pub closes_day: u32,
    pub status: u32,
    pub resolved_present: u32,
    pub resolved_day: u32,
    pub ratified_present: u32,
    pub ratified_day: u32,
    pub ends_day: u32,
    pub electorate: [u32; 2],
    pub votes: [u32; 2],
    pub active: u32,
}
op!(originai_v20_treaty_count(out:*mut u32)|w|{unsafe{put(out,w.treaties_v7().count() as u32)}});
op!(originai_v20_propose_welcome_treaty(a:u64,b:u64,out:*mut u64)|w|{
    check(out)?;let id=w.propose_welcome_treaty_v7(a,b)?;unsafe{put(out,id)}
});
op!(originai_v20_treaty(id:u64,out:*mut TreatyC20)|w|{
    let t=w.treaty_v7(id).ok_or(V3Error::Invalid)?;
    let status=match t.status{TreatyStatusV7::Pending=>1,TreatyStatusV7::LeaderRefused=>2,TreatyStatusV7::Rejected=>3,TreatyStatusV7::Ratified=>4,TreatyStatusV7::Expired=>5,TreatyStatusV7::Dissolved=>6};
    unsafe{put(out,TreatyC20{id:t.id,settlements:t.settlements,leaders:t.leaders,contact_x:t.contact.x,contact_y:t.contact.y,posted_day:t.posted_day,closes_day:t.closes_day,status,
        resolved_present:u32::from(t.resolved_day.is_some()),resolved_day:t.resolved_day.unwrap_or(0),ratified_present:u32::from(t.ratified_day.is_some()),ratified_day:t.ratified_day.unwrap_or(0),ends_day:t.ends_day.unwrap_or(0),
        electorate:t.electorate,votes:t.votes.each_ref().map(|v|v.len() as u32),active:u32::from(w.active_treaty_v7(t.settlements[0],t.settlements[1],w.completed_day()))})}
});
op!(originai_v20_treaty_vote(id:u64,side:u32,index:u32,out:*mut VoteC20)|w|{
    let (&voter,&yes)=w.treaty_v7(id).and_then(|t|t.votes.get(side as usize)).and_then(|v|v.iter().nth(index as usize)).ok_or(V3Error::Invalid)?;
    unsafe{put(out,VoteC20{voter,candidate:0,yes:u32::from(yes)})}
});

#[repr(C)]
#[derive(Default)]
pub struct ObservationC20 {
    pub expedition: u64,
    pub observer: u64,
    pub settlement: u64,
    pub available: u64,
    pub capacity: u64,
    pub x: i32,
    pub y: i32,
    pub resource: u32,
    pub terrain: u32,
    pub day: u32,
    pub present: u32,
}
fn observation_c8(o: Option<&SurveyObservationV8>) -> ObservationC20 {
    o.map_or_else(ObservationC20::default, |o| ObservationC20 {
        expedition: o.expedition,
        observer: o.observer,
        settlement: o.settlement,
        available: o.available,
        capacity: o.capacity,
        x: o.position.x,
        y: o.position.y,
        resource: o.resource as u32,
        terrain: terrain(o.terrain),
        day: o.day,
        present: 1,
    })
}
#[repr(C)]
pub struct ExpeditionC20 {
    pub id: u64,
    pub actor: u64,
    pub settlement: u64,
    pub x: i32,
    pub y: i32,
    pub resource: u32,
    pub posted_day: u32,
    pub route_steps: u32,
    pub supply_required: u32,
    pub initial_food: u32,
    pub initial_water: u32,
    pub consent: u32,
    pub status: u32,
    pub arrived_present: u32,
    pub arrived_day: u32,
    pub ended_present: u32,
    pub ended_day: u32,
    pub required_survey_days: u32,
    pub survey_progress: u32,
    pub food_used: u32,
    pub water_used: u32,
    pub aborted: u32,
    pub observation: ObservationC20,
}
#[repr(C)]
pub struct ResearchC20 {
    pub id: u64,
    pub settlement: u64,
    pub proposer: u64,
    pub observations: [u64; 2],
    pub lead: u64,
    pub trial_workers: [u64; 2],
    pub trial_samples: [u64; 2],
    pub validator: u64,
    pub posted_day: u32,
    pub status: u32,
    pub progress: u32,
    pub reserved: [u32; 6],
    pub ended_present: u32,
    pub ended_day: u32,
    pub last_work_present: u32,
    pub last_work_day: u32,
    pub trial_present: u32,
    pub refusals: u32,
}
#[repr(C)]
#[derive(Default)]
pub struct SurveyTechnologyC20 {
    pub research: u64,
    pub learned_day: u32,
    pub survey_days: u32,
    pub present: u32,
}
op!(originai_v20_expedition_count(out:*mut u32)|w|{unsafe{put(out,w.expeditions_v8().count() as u32)}});
op!(originai_v20_offer_expedition(actor:u64,x:i32,y:i32,r:u32,out:*mut u64)|w|{
    check(out)?;let id=w.offer_expedition_v8(actor,Position{x,y},resource(r)?)?;unsafe{put(out,id)}
});
op!(originai_v20_cancel_expedition(actor:u64)|w|{w.cancel_expedition_v8(actor)});
op!(originai_v20_expedition(id:u64,out:*mut ExpeditionC20)|w|{
    let e=w.expedition_v8(id).ok_or(V3Error::Invalid)?;
    let status=match e.status{ExpeditionStatusV8::Refused=>1,ExpeditionStatusV8::Outbound=>2,ExpeditionStatusV8::Surveying=>3,ExpeditionStatusV8::Returning=>4,
        ExpeditionStatusV8::Completed=>5,ExpeditionStatusV8::Abandoned=>6,ExpeditionStatusV8::ParticipantEnded=>7};
    let consent=e.consent.map_or(0,|r|match r{TravelReply::Accepted=>1,TravelReply::RefusedHealth=>2,TravelReply::RefusedScarcity=>3,TravelReply::RefusedWeather=>4,TravelReply::RefusedPreference=>5,TravelReply::RefusedNoRoute=>6});
    unsafe{put(out,ExpeditionC20{id:e.id,actor:e.actor,settlement:e.settlement,x:e.target.x,y:e.target.y,resource:e.resource as u32,posted_day:e.posted_day,
        route_steps:e.route_steps,supply_required:e.supply_required,initial_food:e.initial_food,initial_water:e.initial_water,consent,status,
        arrived_present:u32::from(e.arrived_day.is_some()),arrived_day:e.arrived_day.unwrap_or(0),ended_present:u32::from(e.ended_day.is_some()),ended_day:e.ended_day.unwrap_or(0),
        required_survey_days:e.required_survey_days,survey_progress:e.survey_progress,food_used:e.food_used,water_used:e.water_used,aborted:u32::from(e.aborted),observation:observation_c8(e.observation.as_ref())})}
});
op!(originai_v20_archive_count(settlement:u64,out:*mut u32)|w|{
    if w.settlement(settlement).is_none(){return Err(V3Error::Invalid);}
    unsafe{put(out,w.survey_archive_v8(settlement).count() as u32)}
});
op!(originai_v20_archive_observation(settlement:u64,index:u32,out:*mut ObservationC20)|w|{
    let o=w.survey_archive_v8(settlement).nth(index as usize).ok_or(V3Error::Invalid)?;unsafe{put(out,observation_c8(Some(o)))}
});
op!(originai_v20_research_count(out:*mut u32)|w|{unsafe{put(out,w.research_records_v8().count() as u32)}});
op!(originai_v20_propose_survey_research(actor:u64,settlement:u64,first:u64,second:u64,out:*mut u64)|w|{
    check(out)?;let id=w.propose_survey_research_v8(actor,settlement,first,second)?;unsafe{put(out,id)}
});
op!(originai_v20_cancel_survey_research(actor:u64,id:u64)|w|{w.cancel_survey_research_v8(actor,id)});
op!(originai_v20_research(id:u64,out:*mut ResearchC20)|w|{
    let r=w.research_v8(id).ok_or(V3Error::Invalid)?;
    let status=match r.status{ResearchStatusV8::Open=>1,ResearchStatusV8::Validated=>2,ResearchStatusV8::Failed=>3,ResearchStatusV8::Cancelled=>4,ResearchStatusV8::Expired=>5};
    let trial_present=u32::from(r.trial_samples[0].is_some())|(u32::from(r.trial_samples[1].is_some())<<1);
    unsafe{put(out,ResearchC20{id:r.id,settlement:r.settlement,proposer:r.proposer,observations:r.observations,lead:r.lead.unwrap_or(0),trial_workers:r.trial_workers.map(|x|x.unwrap_or(0)),
        trial_samples:r.trial_samples.map(|x|x.unwrap_or(0)),validator:r.validator.unwrap_or(0),posted_day:r.posted_day,status,progress:r.progress,reserved:r.reserved,
        ended_present:u32::from(r.ended_day.is_some()),ended_day:r.ended_day.unwrap_or(0),last_work_present:u32::from(r.last_work_day.is_some()),last_work_day:r.last_work_day.unwrap_or(0),trial_present,refusals:r.refusals})}
});
op!(originai_v20_survey_technology(settlement:u64,out:*mut SurveyTechnologyC20)|w|{
    if w.settlement(settlement).is_none(){return Err(V3Error::Invalid);}
    let t=w.survey_technology_v8(settlement).map_or_else(SurveyTechnologyC20::default,|t|SurveyTechnologyC20{research:t.research,learned_day:t.learned_day,survey_days:t.survey_days,present:1});
    unsafe{put(out,t)}
});

#[repr(C)]
#[derive(Default)]
pub struct ScienceAgendaC20 {
    pub settlement: u64,
    pub proposer: u64,
    pub target_x: i32,
    pub target_y: i32,
    pub resource: u32,
    pub configured_day: u32,
    pub present: u32,
}
op!(originai_v20_configure_science_agenda(actor:u64,settlement:u64,x:i32,y:i32,r:u32)|w|{w.configure_science_agenda_v8(actor,settlement,Position{x,y},resource(r)?)});
op!(originai_v20_clear_science_agenda(actor:u64,settlement:u64)|w|{w.clear_science_agenda_v8(actor,settlement)});
op!(originai_v20_science_agenda(settlement:u64,out:*mut ScienceAgendaC20)|w|{
    if w.settlement(settlement).is_none(){return Err(V3Error::Invalid);}
    let a=w.science_agenda_v8(settlement).map_or_else(ScienceAgendaC20::default,|a|ScienceAgendaC20{settlement:a.settlement,proposer:a.proposer,target_x:a.target.x,target_y:a.target.y,resource:a.resource as u32,configured_day:a.configured_day,present:1});
    unsafe{put(out,a)}
});

#[repr(C)]
#[derive(Default)]
pub struct TrailEdgeC20 {
    pub traversals: u64,
    pub from_x: i32,
    pub from_y: i32,
    pub to_x: i32,
    pub to_y: i32,
    pub last_day: u32,
    pub wear: u32,
    pub present: u32,
}
#[repr(C)]
#[derive(Default)]
pub struct TrailSummaryC20 {
    pub total_steps: u64,
    pub omitted_steps: u64,
    pub recorded_edges: u32,
    pub established_edges: u32,
    pub enabled: u32,
}
op!(originai_v20_enable_footpaths() | w | { w.enable_footpaths_v8() });
op!(originai_v20_footpath_summary(out:*mut TrailSummaryC20)|w|{
    let summary=w.footpath_summary_v8().map_or_else(TrailSummaryC20::default,|s|TrailSummaryC20{
        total_steps:s.total_steps,omitted_steps:s.omitted_steps,recorded_edges:s.recorded_edges,established_edges:s.established_edges,enabled:1});
    unsafe{put(out,summary)}
});
op!(originai_v20_footpath(ax:i32,ay:i32,bx:i32,by:i32,out:*mut TrailEdgeC20)|w|{
    let a=Position{x:ax,y:ay};let b=Position{x:bx,y:by};
    w.footpath_travel_cost_v8(a,b)?;
    let edge=w.footpath_v8(a,b).map_or_else(TrailEdgeC20::default,|t|TrailEdgeC20{
        traversals:t.traversals,from_x:t.from.x,from_y:t.from.y,to_x:t.to.x,to_y:t.to.y,last_day:t.last_day,
        wear:u32::from(t.effective_wear(w.footpath_observation_day_v8())),present:1});
    unsafe{put(out,edge)}
});
op!(originai_v20_footpath_cost(ax:i32,ay:i32,bx:i32,by:i32,out:*mut u32)|w|{
    let cost=w.footpath_travel_cost_v8(Position{x:ax,y:ay},Position{x:bx,y:by})?;
    unsafe{put(out,u32::from(cost))}
});

#[repr(C)]
pub struct EcologyC20 {
    pub x: i32,
    pub y: i32,
    pub day: u32,
    pub known: u32,
    pub vegetation: u32,
    pub wildlife_support: u32,
    pub effective_capacity: [u64; 6],
    pub available: [u64; 6],
    pub harvested_since: [u64; 6],
    pub damage: [u64; 2],
    pub recovery: [u64; 2],
}
#[repr(C)]
pub struct DiseaseC20 {
    pub actor: u64,
    pub source_actor: u64,
    pub exposed_x: i32,
    pub exposed_y: i32,
    pub stage: u32,
    pub case_present: u32,
    pub source: u32,
    pub exposed_day: u32,
    pub infectious_present: u32,
    pub infectious_day: u32,
    pub recovered_present: u32,
    pub recovered_day: u32,
    pub immune_until: u32,
    pub treated_days: u32,
}
#[repr(C)]
pub struct DiseasePopulationC20 {
    pub stages: [u32; 4],
}
#[repr(C)]
pub struct DiseaseEventsC20 {
    pub counts: [u64; 9],
    pub oldest: u64,
    pub newest: u64,
    pub retained: u32,
}
#[repr(C)]
pub struct DiseaseEventC20 {
    pub id: u64,
    pub actor: u64,
    pub peer: u64,
    pub day: u32,
    pub kind: u32,
}
#[repr(C)]
pub struct SanitationC20 {
    pub id: u64,
    pub settlement: u64,
    pub proposer: u64,
    pub worker: u64,
    pub posted_day: u32,
    pub status: u32,
    pub ended_present: u32,
    pub ended_day: u32,
    pub refusals: u32,
}
#[repr(C)]
pub struct SanitationServiceC20 {
    pub spent_total: u64,
    pub active: u32,
    pub next_day_active: u32,
    pub reserved: u32,
}
op!(originai_v20_ecology_cells(out:*mut u32)|w|{unsafe{put(out,w.ecology_cells_v9() as u32)}});
op!(originai_v20_ecology(x:i32,y:i32,out:*mut EcologyC20)|w|{
    let e=w.ecology_snapshot_v9(ChunkCoord{x,y})?;
    unsafe{put(out,EcologyC20{x,y,day:e.day,known:u32::from(e.known),vegetation:u32::from(e.vegetation),wildlife_support:u32::from(e.wildlife_support),
        effective_capacity:e.effective_capacity,available:e.available,harvested_since:e.harvested_since,damage:e.damage,recovery:e.recovery})}
});
op!(originai_v20_disease(actor:u64,out:*mut DiseaseC20)|w|{
    let stage=match w.disease_stage_v9(actor).ok_or(V3Error::Invalid)?{DiseaseStageV9::Susceptible=>1,DiseaseStageV9::Exposed=>2,DiseaseStageV9::Infectious=>3,DiseaseStageV9::Recovered=>4};
    let c=w.disease_case_v9(actor);
    let(source,source_actor)=c.map_or((0,0),|c|match c.source{ExposureV9::Environment=>(1,0),ExposureV9::LocalContact(p)=>(2,p)});
    unsafe{put(out,DiseaseC20{actor,source_actor,exposed_x:c.map_or(0,|c|c.exposed_position.x),exposed_y:c.map_or(0,|c|c.exposed_position.y),stage,case_present:u32::from(c.is_some()),source,
        exposed_day:c.map_or(0,|c|c.exposed_day),infectious_present:u32::from(c.is_some_and(|c|c.infectious_day.is_some())),infectious_day:c.and_then(|c|c.infectious_day).unwrap_or(0),
        recovered_present:u32::from(c.is_some_and(|c|c.recovered_day.is_some())),recovered_day:c.and_then(|c|c.recovered_day).unwrap_or(0),immune_until:c.and_then(|c|c.immune_until).unwrap_or(0),treated_days:c.map_or(0,|c|c.treated_days)})}
});
op!(originai_v20_disease_population(out:*mut DiseasePopulationC20)|w|{
    unsafe{put(out,DiseasePopulationC20{stages:w.disease_population_v9().ok_or(V3Error::Invalid)?})}
});
op!(originai_v20_disease_events(out:*mut DiseaseEventsC20)|w|{
    let mut events=w.disease_events_v9();let oldest=events.next().map_or(0,|e|e.id);let mut newest=oldest;let mut retained=u32::from(oldest!=0);
    for e in events{retained+=1;newest=e.id;}
    unsafe{put(out,DiseaseEventsC20{counts:w.disease_event_counts_v9().ok_or(V3Error::Invalid)?,oldest,newest,retained})}
});
op!(originai_v20_disease_event(id:u64,out:*mut DiseaseEventC20)|w|{
    let e=w.disease_events_v9().find(|e|e.id==id).ok_or(V3Error::Invalid)?;
    unsafe{put(out,DiseaseEventC20{id:e.id,actor:e.actor,peer:e.peer.unwrap_or(0),day:e.day,kind:e.kind as u32})}
});
op!(originai_v20_sanitation_count(out:*mut u32)|w|{unsafe{put(out,w.sanitation_jobs_v9().count() as u32)}});
op!(originai_v20_offer_sanitation(actor:u64,settlement:u64,out:*mut u64)|w|{
    check(out)?;let id=w.offer_sanitation_v9(actor,settlement)?;unsafe{put(out,id)}
});
op!(originai_v20_cancel_sanitation(actor:u64,id:u64)|w|{w.cancel_sanitation_v9(actor,id)});
op!(originai_v20_sanitation(id:u64,out:*mut SanitationC20)|w|{
    let j=w.sanitation_job_v9(id).ok_or(V3Error::Invalid)?;
    let status=match j.status{SanitationStatusV9::Open=>1,SanitationStatusV9::Completed=>2,SanitationStatusV9::Cancelled=>3,SanitationStatusV9::Expired=>4};
    unsafe{put(out,SanitationC20{id:j.id,settlement:j.settlement,proposer:j.proposer,worker:j.worker.unwrap_or(0),posted_day:j.posted_day,status,
        ended_present:u32::from(j.ended_day.is_some()),ended_day:j.ended_day.unwrap_or(0),refusals:j.refusals})}
});
op!(originai_v20_sanitation_service(settlement:u64,out:*mut SanitationServiceC20)|w|{
    if w.settlement(settlement).is_none(){return Err(V3Error::Invalid);}
    let day=w.completed_day();
    unsafe{put(out,SanitationServiceC20{spent_total:w.sanitation_spent_v9(),active:u32::from(w.sanitation_service_v9(settlement,day)),
        next_day_active:u32::from(w.sanitation_service_v9(settlement,day.saturating_add(1))),reserved:w.sanitation_reserved_mass_v9(settlement)})}
});

// Additive file checkpoint ABI. Existing buffer APIs and world layouts unchanged.
#[repr(C)]
pub struct CheckpointSlotC20 {
    pub generation: u64,
    pub compact_bytes: u64,
    pub completed_day: u32,
    pub pending_days: u32,
    pub status: u32,
    pub reason: u32,
    pub state_hash: [u8; 64],
}
impl Default for CheckpointSlotC20 {
    fn default() -> Self {
        Self {
            generation: 0,
            compact_bytes: 0,
            completed_day: 0,
            pending_days: 0,
            status: 0,
            reason: 0,
            state_hash: [0; 64],
        }
    }
}
#[repr(C)]
#[derive(Default)]
pub struct CheckpointReportC20 {
    pub slots: [CheckpointSlotC20; 2],
    pub selected: CheckpointSlotC20,
    pub prior_generation: u64,
    pub selected_present: u32,
    pub selected_slot: u32,
    pub invalid_peer: u32,
    pub durability_uncertain: u32,
}
fn checkpoint_meta_c9(m: &CheckpointMetaV9) -> Result<CheckpointSlotC20, V3Error> {
    Ok(CheckpointSlotC20 {
        generation: m.generation,
        compact_bytes: m.compact_bytes,
        completed_day: m.completed_day,
        pending_days: m.pending_days,
        status: 1,
        reason: 0,
        state_hash: hash_bytes(&m.state_hash)?,
    })
}
fn checkpoint_slot_c9(s: &CheckpointSlotV9) -> Result<CheckpointSlotC20, V3Error> {
    Ok(match s {
        CheckpointSlotV9::Missing => CheckpointSlotC20::default(),
        CheckpointSlotV9::Valid(m) => checkpoint_meta_c9(m)?,
        CheckpointSlotV9::Invalid(reason) => CheckpointSlotC20 {
            status: 2,
            reason: match reason {
                CheckpointInvalidV9::UnsafeFile => 1,
                CheckpointInvalidV9::Envelope => 2,
                CheckpointInvalidV9::Checksum => 3,
                CheckpointInvalidV9::Capacity => 4,
                CheckpointInvalidV9::World => 5,
            },
            ..Default::default()
        },
    })
}
fn checkpoint_report_c9(p: &CheckpointInspectionV9) -> Result<CheckpointReportC20, V3Error> {
    Ok(CheckpointReportC20 {
        slots: [
            checkpoint_slot_c9(&p.slots[0])?,
            checkpoint_slot_c9(&p.slots[1])?,
        ],
        ..Default::default()
    })
}
fn checkpoint_error_c9(e: CheckpointErrorV9) -> u32 {
    match e {
        CheckpointErrorV9::Io(_) => 15,
        CheckpointErrorV9::Busy => BUSY,
        CheckpointErrorV9::UnsafePath => 17,
        CheckpointErrorV9::NoValidGeneration => 13,
        CheckpointErrorV9::ConflictingGenerations => 14,
        CheckpointErrorV9::Capacity => CAPACITY,
        CheckpointErrorV9::WrongVersion => INVALID,
        CheckpointErrorV9::BadWorld(e) => code(e),
        CheckpointErrorV9::DurabilityUncertain { .. } => 16,
    }
}
unsafe fn checkpoint_path_c9<'a>(
    path: *const u8,
    len: u32,
) -> Result<&'a std::path::Path, V3Error> {
    check(path)?;
    if len == 0 || len > 4096 {
        return Err(V3Error::Invalid);
    }
    let bytes = unsafe { std::slice::from_raw_parts(path, len as usize) };
    if bytes.contains(&0) {
        return Err(V3Error::Invalid);
    }
    let s = std::str::from_utf8(bytes).map_err(|_| V3Error::Invalid)?;
    Ok(std::path::Path::new(s))
}
fn checkpoint_call_c9(f: impl FnOnce() -> Result<u32, V3Error>) -> u32 {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(status)) => status,
        Ok(Err(e)) => code(e),
        Err(_) => INTERNAL,
    }
}
/// # Safety
/// Live exclusive v20 handle, UTF-8 directory path readable for len bytes,
/// writable aligned disjoint report. On status16 only generation/slot is known.
#[no_mangle]
pub unsafe extern "C" fn originai_v20_checkpoint_save(
    handle: *mut WorldV3,
    path: *const u8,
    len: u32,
    out: *mut CheckpointReportC20,
) -> u32 {
    checkpoint_call_c9(|| {
        check(out)?;
        let w = unsafe { world(handle)? };
        let dir = unsafe { checkpoint_path_c9(path, len)? };
        match w.save_checkpoint_v20(dir) {
            Ok(s) => {
                let mut r = checkpoint_report_c9(&s.before)?;
                r.selected = checkpoint_meta_c9(&s.saved)?;
                r.selected_present = 1;
                r.selected_slot = s.slot;
                r.prior_generation = s.prior_generation.unwrap_or(0);
                unsafe {
                    put(out, r)?;
                }
                Ok(OK)
            }
            Err(CheckpointErrorV9::DurabilityUncertain {
                slot, generation, ..
            }) => {
                let r = CheckpointReportC20 {
                    selected: CheckpointSlotC20 {
                        generation,
                        ..Default::default()
                    },
                    selected_present: 1,
                    selected_slot: slot,
                    durability_uncertain: 1,
                    ..Default::default()
                };
                unsafe {
                    put(out, r)?;
                }
                Ok(16)
            }
            Err(e) => Ok(checkpoint_error_c9(e)),
        }
    })
}
/// # Safety
/// UTF-8 directory path readable for len bytes, fresh writable aligned disjoint
/// handle and report; caller must close successful returned handle exactly once.
#[no_mangle]
pub unsafe extern "C" fn originai_v20_checkpoint_load(
    path: *const u8,
    len: u32,
    out: *mut *mut WorldV3,
    report: *mut CheckpointReportC20,
) -> u32 {
    checkpoint_call_c9(|| {
        check(out)?;
        check(report)?;
        let dir = unsafe { checkpoint_path_c9(path, len)? };
        match WorldV3::load_checkpoint_v20(dir) {
            Ok((w, s)) => {
                let mut r = checkpoint_report_c9(&s.inspection)?;
                r.selected = checkpoint_meta_c9(&s.loaded)?;
                r.selected_present = 1;
                r.selected_slot = s.slot;
                r.invalid_peer = u32::from(s.invalid_peer);
                unsafe {
                    put(report, r)?;
                    put(out, Box::into_raw(Box::new(w)))?;
                }
                Ok(OK)
            }
            Err(e) => Ok(checkpoint_error_c9(e)),
        }
    })
}
/// # Safety
/// UTF-8 directory path readable for len bytes; writable aligned disjoint report.
#[no_mangle]
pub unsafe extern "C" fn originai_v20_checkpoint_inspect(
    path: *const u8,
    len: u32,
    out: *mut CheckpointReportC20,
) -> u32 {
    checkpoint_call_c9(|| {
        check(out)?;
        let dir = unsafe { checkpoint_path_c9(path, len)? };
        match WorldV3::inspect_checkpoint_v20(dir) {
            Ok(s) => {
                unsafe {
                    put(out, checkpoint_report_c9(&s)?)?;
                }
                Ok(OK)
            }
            Err(e) => Ok(checkpoint_error_c9(e)),
        }
    })
}

#[repr(C)]
pub struct CargoC20 {
    pub id: u64,
    pub actor: u64,
    pub receiver: u64,
    pub source: u64,
    pub destination: u64,
    pub resource: u32,
    pub amount: u32,
    pub posted_day: u32,
    pub route_steps: u32,
    pub consent: u32,
    pub status: u32,
    pub ended_present: u32,
    pub ended_day: u32,
    pub end_x: i32,
    pub end_y: i32,
    pub receiver_present: u32,
}
#[repr(C)]
pub struct CargoTotalsC20 {
    pub delivered: [u64; 6],
}
op!(originai_v20_offer_cargo(actor:u64,receiver:u64,resource_id:u32,amount:u32,out:*mut u64)|w|{
    check(out)?;let id=w.offer_cargo_v10(actor,receiver,resource(resource_id)?,amount)?;unsafe{put(out,id)}
});
op!(originai_v20_cancel_cargo(actor:u64)|w|{w.cancel_cargo_v10(actor)});
op!(originai_v20_cargo_count(out:*mut u32)|w|{unsafe{put(out,w.cargos_v10().count() as u32)}});
op!(originai_v20_cargo(id:u64,out:*mut CargoC20)|w|{
    let j=w.cargo_v10(id).ok_or(V3Error::Invalid)?;
    let consent=match j.consent{TravelReply::Accepted=>1,TravelReply::RefusedHealth=>2,TravelReply::RefusedScarcity=>3,
        TravelReply::RefusedWeather=>4,TravelReply::RefusedPreference=>5,TravelReply::RefusedNoRoute=>6};
    let status=match j.status{CargoStatusV10::CarrierRefused=>1,CargoStatusV10::Outbound=>2,CargoStatusV10::Delivered=>3,
        CargoStatusV10::ReceiverRefused=>4,CargoStatusV10::DestinationFull=>5,CargoStatusV10::Abandoned=>6,CargoStatusV10::ParticipantEnded=>7};
    unsafe{put(out,CargoC20{id:j.id,actor:j.actor,receiver:j.receiver,source:j.source,destination:j.destination,resource:j.resource as u32,
        amount:j.amount,posted_day:j.posted_day,route_steps:j.route_steps,consent,status,ended_present:u32::from(j.ended_day.is_some()),
        ended_day:j.ended_day.unwrap_or(0),end_x:j.end_position.map_or(0,|p|p.x),end_y:j.end_position.map_or(0,|p|p.y),receiver_present:u32::from(j.receiver_present)})}
});
op!(originai_v20_cargo_totals(out:*mut CargoTotalsC20)|w|{unsafe{put(out,CargoTotalsC20{delivered:w.cargo_delivered_v10().ok_or(V3Error::Invalid)?})}});

#[repr(C)]
pub struct CargoAutonomyC20 {
    pub enabled: u32,
    pub remembered_contacts: u32,
}
#[repr(C)]
pub struct CargoContactC20 {
    pub peer: u64,
    pub settlement: u64,
    pub observed_day: u32,
    pub present: u32,
}
#[repr(C)]
pub struct CargoProvenanceC20 {
    pub autonomous: u32,
    pub contact_present: u32,
    pub contact_day: u32,
}
op!(originai_v20_set_cargo_autonomy(enabled:u32)|w|{
    match enabled{0=>w.set_cargo_autonomy_v10(false),1=>w.set_cargo_autonomy_v10(true),_=>Err(V3Error::Invalid)}
});
op!(originai_v20_cargo_autonomy(out:*mut CargoAutonomyC20)|w|{
    let(enabled,remembered_contacts)=w.cargo_autonomy_v10().ok_or(V3Error::Invalid)?;
    unsafe{put(out,CargoAutonomyC20{enabled:u32::from(enabled),remembered_contacts})}
});
op!(originai_v20_cargo_contact(actor:u64,out:*mut CargoContactC20)|w|{
    if w.entity(actor).is_none(){return Err(V3Error::Invalid);}
    let c=w.cargo_contact_v10(actor);
    unsafe{put(out,CargoContactC20{peer:c.map_or(0,|v|v.peer),settlement:c.map_or(0,|v|v.settlement),
        observed_day:c.map_or(0,|v|v.observed_day),present:u32::from(c.is_some())})}
});
op!(originai_v20_cargo_provenance(id:u64,out:*mut CargoProvenanceC20)|w|{
    let j=w.cargo_v10(id).ok_or(V3Error::Invalid)?;
    unsafe{put(out,CargoProvenanceC20{autonomous:u32::from(j.autonomous),contact_present:u32::from(j.contact_day.is_some()),contact_day:j.contact_day.unwrap_or(0)})}
});

#[repr(C)]
pub struct RecordCapacityC20 {
    pub total_records: u32,
    pub living: u32,
    pub ready_births: u32,
    pub initial_limit: u32,
    pub living_limit: u32,
    pub lifetime_limit: u32,
    pub opted_in: u32,
}
/// # Safety
/// Fresh writable aligned disjoint caller handle storage. Explicit synthetic
/// evidence scenario only, initial/live cap still 100,000.
#[no_mangle]
pub unsafe extern "C" fn originai_v20_create_reserved(
    seed: u64,
    count: u32,
    record_limit: u32,
    out: *mut *mut WorldV3,
) -> u32 {
    guarded(|| {
        check(out)?;
        let w =
            WorldV3::synthetic_region_with_record_limit_v20(seed, count as usize, record_limit)?;
        unsafe { put(out, Box::into_raw(Box::new(w))) }
    })
}
op!(originai_v20_configure_record_limit(record_limit:u32)|w|{w.configure_record_limit_v10(record_limit)});
op!(originai_v20_record_capacity(out:*mut RecordCapacityC20)|w|{
    let c=w.record_capacity_v10();
    unsafe{put(out,RecordCapacityC20{total_records:c.total_records,living:c.living,ready_births:c.ready_births,
        initial_limit:c.initial_limit,living_limit:c.living_limit,lifetime_limit:c.lifetime_limit,opted_in:u32::from(c.opted_in)})}
});

#[repr(C)]
pub struct SettlementLifecycleC20 {
    pub settlement: u64,
    pub residents: u32,
    pub status: u32,
    pub founded_present: u32,
    pub founded_day: u32,
    pub autonomous_founder: u32,
    pub empty_present: u32,
    pub empty_since: u32,
    pub abandoned_present: u32,
    pub abandoned_since: u32,
    pub last_abandoned_present: u32,
    pub last_abandoned_day: u32,
    pub last_reoccupied_present: u32,
    pub last_reoccupied_day: u32,
    pub abandonments: u32,
    pub reoccupations: u32,
}
#[repr(C)]
pub struct SettlementLifecycleCountsC20 {
    pub occupied: u32,
    pub vacant: u32,
    pub abandoned: u32,
}
op!(originai_v20_set_settlement_autonomy(enabled:u32)|w|{
    match enabled{0=>w.set_settlement_autonomy_v11(false),1=>w.set_settlement_autonomy_v11(true),_=>Err(V3Error::Invalid)}
});
op!(originai_v20_settlement_autonomy(out:*mut u32)|w|{
    unsafe{put(out,u32::from(w.settlement_autonomy_v11().ok_or(V3Error::Invalid)?))}
});
op!(originai_v20_settlement_lifecycle(id:u64,out:*mut SettlementLifecycleC20)|w|{
    let l=w.settlement_lifecycle_v11(id).ok_or(V3Error::Invalid)?;let r=l.record;
    let status=match l.status{SettlementLifecycleV11::Occupied=>1,SettlementLifecycleV11::Vacant=>2,SettlementLifecycleV11::Abandoned=>3};
    unsafe{put(out,SettlementLifecycleC20{settlement:id,residents:l.residents,status,
        founded_present:u32::from(r.founded_day.is_some()),founded_day:r.founded_day.unwrap_or(0),autonomous_founder:u32::from(r.autonomous_founder),
        empty_present:u32::from(r.empty_since.is_some()),empty_since:r.empty_since.unwrap_or(0),
        abandoned_present:u32::from(r.abandoned_since.is_some()),abandoned_since:r.abandoned_since.unwrap_or(0),
        last_abandoned_present:u32::from(r.last_abandoned_day.is_some()),last_abandoned_day:r.last_abandoned_day.unwrap_or(0),
        last_reoccupied_present:u32::from(r.last_reoccupied_day.is_some()),last_reoccupied_day:r.last_reoccupied_day.unwrap_or(0),
        abandonments:r.abandonments,reoccupations:r.reoccupations})}
});
op!(originai_v20_settlement_lifecycle_counts(out:*mut SettlementLifecycleCountsC20)|w|{
    check(out)?;
    let mut counts=SettlementLifecycleCountsC20{occupied:0,vacant:0,abandoned:0};
    for s in w.settlements(){
        let l=w.settlement_lifecycle_v11(s.id()).ok_or(V3Error::BadSave)?;
        match l.status{SettlementLifecycleV11::Occupied=>counts.occupied+=1,SettlementLifecycleV11::Vacant=>counts.vacant+=1,SettlementLifecycleV11::Abandoned=>counts.abandoned+=1}
    }
    unsafe{put(out,counts)}
});

#[repr(C)]
#[derive(Default)]
pub struct InundationC20 {
    pub settlement: u64,
    pub food_spoiled_total: u64,
    pub crop_health_lost_total: u64,
    pub structure_wear_total: u64,
    pub present: u32,
    pub last_day: u32,
    pub last_severity: u32,
    pub affected_days: u32,
    pub failed_crops_total: u32,
    pub last_food_spoiled: u32,
    pub last_crop_health_lost: u32,
    pub last_crop_failed: u32,
    pub last_structure_wear: u32,
}
op!(originai_v20_inundation_at(x:i32,y:i32,day:u32,out:*mut u32)|w|{
    check(out)?;
    let severity=w.inundation_at_v12(Position{x,y},day)?;
    unsafe{put(out,u32::from(severity))}
});
op!(originai_v20_inundation_record(settlement:u64,out:*mut InundationC20)|w|{
    check(out)?;
    w.settlement(settlement).ok_or(V3Error::Invalid)?;
    let record=w.inundation_record_v12(settlement).map_or(
        InundationC20{settlement,..Default::default()},
        |r|InundationC20{settlement,food_spoiled_total:r.food_spoiled_total,
            crop_health_lost_total:r.crop_health_lost_total,structure_wear_total:r.structure_wear_total,
            present:1,last_day:r.last_day,last_severity:u32::from(r.last_severity),affected_days:r.affected_days,
            failed_crops_total:r.failed_crops_total,last_food_spoiled:r.last_impact.food_spoiled,
            last_crop_health_lost:u32::from(r.last_impact.crop_health_lost),last_crop_failed:u32::from(r.last_impact.crop_failed),
            last_structure_wear:u32::from(r.last_impact.structure_wear)}
    );
    unsafe{put(out,record)}
});
op!(originai_v20_inundation_record_count(out:*mut u32)|w|{
    unsafe{put(out,u32::try_from(w.inundation_records_v12()).map_err(|_|V3Error::Overflow)?)}
});

#[repr(C)]
pub struct MedicalAidSummaryC20 {
    pub total: u64,
    pub oldest_event: u64,
    pub newest_event: u64,
    pub donors: u32,
    pub retained: u32,
}
#[repr(C)]
pub struct MedicalAidEventC20 {
    pub id: u64,
    pub donor: u64,
    pub patient: u64,
    pub day: u32,
    pub x: i32,
    pub y: i32,
    pub donor_before: u32,
    pub injury_before: u32,
    pub illness_before: u32,
}
#[repr(C)]
pub struct MedicalDonorC20 {
    pub actor: u64,
    pub donated: u64,
    pub present: u32,
    pub last_day: u32,
}
#[repr(C)]
pub struct MedicalVitalsC20 {
    pub actor: u64,
    pub day: u32,
    pub health: u32,
    pub injury: u32,
    pub illness: u32,
    pub injury_recovered: u32,
    pub illness_recovered: u32,
    pub medicine_used: u32,
}
op!(originai_v20_medical_aid_summary(out:*mut MedicalAidSummaryC20)|w|{
    check(out)?;
    let s=w.medical_aid_summary_v13().ok_or(V3Error::Invalid)?;
    unsafe{put(out,MedicalAidSummaryC20{total:s.total,oldest_event:s.oldest_event,newest_event:s.newest_event,donors:s.donors,retained:s.retained})}
});
op!(originai_v20_medical_aid_event(id:u64,out:*mut MedicalAidEventC20)|w|{
    check(out)?;
    let e=w.medical_aid_event_v13(id).ok_or(V3Error::Invalid)?;
    unsafe{put(out,MedicalAidEventC20{id:e.id,donor:e.donor,patient:e.patient,day:e.day,x:e.position.x,y:e.position.y,donor_before:e.donor_before,injury_before:u32::from(e.injury_before),illness_before:u32::from(e.illness_before)})}
});
op!(originai_v20_medical_donor(actor:u64,out:*mut MedicalDonorC20)|w|{
    check(out)?;
    w.entity(actor).ok_or(V3Error::Invalid)?;
    let r=w.medical_donor_v13(actor);
    unsafe{put(out,MedicalDonorC20{actor,donated:r.map_or(0,|d|d.donated),present:u32::from(r.is_some()),last_day:r.map_or(0,|d|d.last_day)})}
});
op!(originai_v20_medical_vitals(actor:u64,out:*mut MedicalVitalsC20)|w|{
    check(out)?;
    let a=w.entity(actor).ok_or(V3Error::Invalid)?;
    let state=a.health_state();let effects=state.last_effects();
    unsafe{put(out,MedicalVitalsC20{actor,day:effects.day,health:u32::from(a.health()),injury:u32::from(state.injury()),illness:u32::from(state.illness()),
        injury_recovered:u32::from(effects.injury_recovered),illness_recovered:u32::from(effects.illness_recovered),medicine_used:u32::from(effects.medicine_used)})}
});

#[repr(C)]
pub struct AutoBarterSummaryC20 {
    pub enabled: u32,
    pub proposed: u32,
    pub distinct_makers: u32,
    pub pending: u32,
    pub accepted: u32,
    pub closed_without_exchange: u32,
    pub history_limit: u32,
}
#[repr(C)]
pub struct AutoBarterProvenanceC20 {
    pub offer: u64,
    pub autonomous: u32,
    pub posted_day: u32,
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
pub struct AutoBarterMakerC20 {
    pub maker: u64,
    pub present: u32,
    pub last_offer_day: u32,
}
op!(originai_v20_set_auto_barter(enabled:u32)|w|{
    match enabled{0=>w.set_auto_barter_v14(false),1=>w.set_auto_barter_v14(true),_=>Err(V3Error::Invalid)}
});
op!(originai_v20_auto_barter_summary(out:*mut AutoBarterSummaryC20)|w|{
    check(out)?;
    let s=w.auto_barter_summary_v14().ok_or(V3Error::Invalid)?;
    unsafe{put(out,AutoBarterSummaryC20{enabled:u32::from(s.enabled),proposed:s.proposed,distinct_makers:s.distinct_makers,
        pending:s.pending,accepted:s.accepted,closed_without_exchange:s.closed_without_exchange,history_limit:s.history_limit})}
});
op!(originai_v20_auto_barter_provenance(id:u64,out:*mut AutoBarterProvenanceC20)|w|{
    check(out)?;
    let o=w.barter_offer_v6(id).ok_or(V3Error::Invalid)?;
    let (x,y)=o.autonomous_origin.map_or((0,0),|p|(p.x,p.y));
    unsafe{put(out,AutoBarterProvenanceC20{offer:id,autonomous:u32::from(o.autonomous_origin.is_some()),posted_day:o.posted_day,x,y})}
});
op!(originai_v20_auto_barter_maker(maker:u64,out:*mut AutoBarterMakerC20)|w|{
    check(out)?;w.entity(maker).ok_or(V3Error::Invalid)?;
    let d=w.auto_barter_last_offer_v14(maker);
    unsafe{put(out,AutoBarterMakerC20{maker,present:u32::from(d.is_some()),last_offer_day:d.unwrap_or(0)})}
});

#[repr(C)]
pub struct RationSummaryC20 {
    pub issued: [u64; 3],
    pub consumed: [u64; 3],
    pub oldest_event: u64,
    pub newest_event: u64,
    pub enabled: u32,
    pub settlements: u32,
    pub retained: u32,
}
#[repr(C)]
#[derive(Default)]
pub struct RationSettlementC20 {
    pub settlement: u64,
    pub issued: [u64; 3],
    pub consumed: [u64; 3],
    pub present: u32,
    pub last_day: u32,
    pub issued_today: [u32; 3],
    pub consumed_today: [u32; 3],
}
#[repr(C)]
pub struct RationEventC20 {
    pub id: u64,
    pub actor: u64,
    pub settlement: u64,
    pub day: u32,
    pub kind: u32,
    pub stock_before: u32,
    pub consumed: u32,
}
op!(originai_v20_set_rationing(enabled:u32)|w|{
    match enabled{0=>w.set_rationing_v15(false),1=>w.set_rationing_v15(true),_=>Err(V3Error::Invalid)}
});
op!(originai_v20_ration_summary(out:*mut RationSummaryC20)|w|{
    check(out)?;let s=w.ration_summary_v15().ok_or(V3Error::Invalid)?;
    unsafe{put(out,RationSummaryC20{issued:s.issued,consumed:s.consumed,oldest_event:s.oldest_event,newest_event:s.newest_event,
    enabled:u32::from(s.enabled),settlements:s.settlements,retained:s.retained})}
});
op!(originai_v20_ration_settlement(settlement:u64,out:*mut RationSettlementC20)|w|{
    check(out)?;w.settlement(settlement).ok_or(V3Error::Invalid)?;
    let r=w.ration_settlement_v15(settlement).map_or(
        RationSettlementC20{settlement,..Default::default()},
        |r|RationSettlementC20{settlement,issued:r.issued,consumed:r.consumed,present:1,last_day:r.last_day,
            issued_today:r.issued_today,consumed_today:r.consumed_today}
    );
    unsafe{put(out,r)}
});
op!(originai_v20_ration_event(id:u64,out:*mut RationEventC20)|w|{
    check(out)?;let e=w.ration_event_v15(id).ok_or(V3Error::Invalid)?;
    let kind=match e.kind{RationKindV15::Food=>1,RationKindV15::RawWater=>2,RationKindV15::PotableWater=>3};
    unsafe{put(out,RationEventC20{id:e.id,actor:e.actor,settlement:e.settlement,day:e.day,kind,
        stock_before:e.stock_before,consumed:u32::from(e.consumed)})}
});

#[repr(C)]
pub struct ShelterSummaryC20 {
    pub total_protected_days: u64,
    pub enabled: u32,
    pub sites: u32,
}
#[repr(C)]
pub struct ShelterSiteC20 {
    pub settlement: u64,
    pub total_protected_days: u64,
    pub actors: [u64; 4],
    pub capacity_at_claim: [u32; 4],
    pub present: u32,
    pub last_day: u32,
    pub claims: u32,
    pub availability_day: u32,
    pub capacity: u32,
    pub used_today: u32,
    pub remaining: u32,
}
op!(originai_v20_set_finite_shelter(enabled:u32)|w|{
    match enabled{0=>w.set_finite_shelter_v16(false),1=>w.set_finite_shelter_v16(true),_=>Err(V3Error::Invalid)}
});
op!(originai_v20_shelter_summary(out:*mut ShelterSummaryC20)|w|{
    check(out)?;let s=w.shelter_summary_v16().ok_or(V3Error::Invalid)?;
    unsafe{put(out,ShelterSummaryC20{total_protected_days:s.total_protected_days,enabled:u32::from(s.enabled),sites:s.sites})}
});
op!(originai_v20_shelter_site(settlement:u64,out:*mut ShelterSiteC20)|w|{
    check(out)?;let a=w.shelter_availability_v16(settlement).ok_or(V3Error::Invalid)?;
    let mut actors=[0u64;4];let mut capacity_at_claim=[0u32;4];
    let r=w.shelter_use_v16(settlement);
    if let Some(r)=r{for(i,c)in r.claims.iter().enumerate(){actors[i]=c.actor;capacity_at_claim[i]=u32::from(c.capacity_at_claim);}}
    unsafe{put(out,ShelterSiteC20{settlement,total_protected_days:r.map_or(0,|r|r.total_protected_days),actors,capacity_at_claim,
    present:u32::from(r.is_some()),last_day:r.map_or(0,|r|r.last_day),claims:r.map_or(0,|r|r.claims.len() as u32),
    availability_day:a.day,capacity:u32::from(a.capacity),used_today:u32::from(a.used_today),remaining:u32::from(a.remaining)})}
});

#[repr(C)]
pub struct DiffusionSummaryC20 {
    pub attempts: u64,
    pub refusals: u64,
    pub closed: u64,
    pub enabled: u32,
    pub sites: u32,
    pub pending: u32,
    pub adopted: u32,
}
#[repr(C)]
#[derive(Default)]
pub struct DiffusionSiteC20 {
    pub settlement: u64,
    pub refusals: u64,
    pub source: u64,
    pub research: u64,
    pub carrier: u64,
    pub learner: u64,
    pub present: u32,
    pub attempts: u32,
    pub closed: u32,
    pub last_offer_day: u32,
    pub pending: u32,
    pub adopted: u32,
    pub migration_started: u32,
    pub arrived_day: u32,
    pub demonstrated_day: u32,
    pub traversed: u32,
    pub learned_day: u32,
    pub effective_day: u32,
}
op!(originai_v20_set_survey_diffusion(enabled:u32)|w|{
    match enabled{0=>w.set_survey_diffusion_v17(false),1=>w.set_survey_diffusion_v17(true),_=>Err(V3Error::Invalid)}
});
op!(originai_v20_diffusion_summary(out:*mut DiffusionSummaryC20)|w|{
    check(out)?;let s=w.diffusion_summary_v17().ok_or(V3Error::Invalid)?;
    unsafe{put(out,DiffusionSummaryC20{attempts:s.attempts,refusals:s.refusals,closed:s.closed,enabled:u32::from(s.enabled),sites:s.sites,pending:s.pending,adopted:s.adopted})}
});
op!(originai_v20_diffusion_site(settlement:u64,out:*mut DiffusionSiteC20)|w|{
    check(out)?;w.settlement(settlement).ok_or(V3Error::Invalid)?;
    let mut c=DiffusionSiteC20{settlement,..Default::default()};
    if let Some(r)=w.diffusion_site_v17(settlement){
        c.present=1;c.attempts=r.attempts;c.refusals=r.refusals;c.closed=r.closed;c.last_offer_day=r.last_offer_day;
        c.pending=u32::from(r.pending.is_some());c.adopted=u32::from(r.adoption.is_some());
        if let Some(a)=r.adoption{c.learner=a.learner;c.learned_day=a.learned_day;c.effective_day=a.effective_day;}
        if let Some(d)=r.pending.or_else(||r.adoption.map(|a|a.demonstration)){
            c.source=d.source;c.research=d.research;c.carrier=d.carrier;c.migration_started=d.migration_started;
            c.arrived_day=d.arrived_day;c.demonstrated_day=d.demonstrated_day;c.traversed=u32::from(d.traversed);
        }
    }
    unsafe{put(out,c)}
});
op!(originai_v20_effective_survey_days(settlement:u64,day:u32,out:*mut u32)|w|{
    check(out)?;w.settlement(settlement).ok_or(V3Error::Invalid)?;
    unsafe{put(out,w.effective_survey_days_v17(settlement,day))}
});

#[repr(C)]
pub struct DemandCargoSummaryC20 {
    pub credited: [u64; 6],
    pub enabled: u32,
    pub contacts: u32,
    pub offers: u32,
    pub pending: u32,
    pub delivered: u32,
    pub closed_without_delivery: u32,
}
#[repr(C)]
#[derive(Default)]
pub struct TaskDemandC20 {
    pub observer: u64,
    pub peer: u64,
    pub source: u64,
    pub destination: u64,
    pub task: u64,
    pub present: u32,
    pub resource: u32,
    pub remaining: u32,
    pub priority: u32,
    pub observed_day: u32,
}
fn demand_c18(d: TaskDemandV18) -> TaskDemandC20 {
    TaskDemandC20 {
        observer: d.observer,
        peer: d.peer,
        source: d.source,
        destination: d.destination,
        task: d.task,
        present: 1,
        resource: d.resource as u32,
        remaining: d.remaining,
        priority: u32::from(d.priority),
        observed_day: d.observed_day,
    }
}
#[repr(C)]
pub struct DemandCargoLinkC20 {
    pub cargo: u64,
    pub demand: TaskDemandC20,
    pub present: u32,
    pub credited: u32,
    pub credited_present: u32,
    pub credited_day: u32,
}
#[repr(C)]
pub struct SupplyTaskC20 {
    pub id: u64,
    pub settlement: u64,
    pub resource: u32,
    pub state: u32,
    pub priority: u32,
    pub required: u32,
    pub progress: u32,
    pub posted_day: u32,
    pub workers: u32,
}
op!(originai_v20_set_demand_cargo(enabled:u32)|w|{
    match enabled{0=>w.set_demand_cargo_v18(false),1=>w.set_demand_cargo_v18(true),_=>Err(V3Error::Invalid)}
});
op!(originai_v20_demand_cargo_summary(out:*mut DemandCargoSummaryC20)|w|{
    check(out)?;let s=w.demand_cargo_summary_v18().ok_or(V3Error::Invalid)?;
    unsafe{put(out,DemandCargoSummaryC20{credited:s.credited,enabled:u32::from(s.enabled),contacts:s.contacts,offers:s.offers,pending:s.pending,delivered:s.delivered,closed_without_delivery:s.closed_without_delivery})}
});
op!(originai_v20_task_demand(observer:u64,out:*mut TaskDemandC20)|w|{
    check(out)?;w.entity(observer).ok_or(V3Error::Invalid)?;
    let d=w.task_demand_v18(observer).map_or(TaskDemandC20{observer,..Default::default()},demand_c18);
    unsafe{put(out,d)}
});
op!(originai_v20_demand_cargo_link(cargo:u64,out:*mut DemandCargoLinkC20)|w|{
    check(out)?;w.cargo_v10(cargo).ok_or(V3Error::Invalid)?;
    let l=w.demand_cargo_link_v18(cargo);
    let d=l.map_or_else(TaskDemandC20::default,|l|demand_c18(l.demand));
    unsafe{put(out,DemandCargoLinkC20{cargo,demand:d,present:u32::from(l.is_some()),credited:l.map_or(0,|l|l.credited),
        credited_present:u32::from(l.is_some_and(|l|l.credited_day.is_some())),credited_day:l.and_then(|l|l.credited_day).unwrap_or(0)})}
});
op!(originai_v20_supply_task(task:u64,out:*mut SupplyTaskC20)|w|{
    check(out)?;let t=w.task_v4(task).ok_or(V3Error::Invalid)?;
    let TaskKindV4::Supply(resource)=t.kind else{return Err(V3Error::Invalid);};
    let state=match t.state{TaskStateV4::Open=>1,TaskStateV4::Completed=>2,TaskStateV4::Cancelled=>3};
    unsafe{put(out,SupplyTaskC20{id:t.id,settlement:t.settlement,resource:resource as u32,state,priority:u32::from(t.priority),required:t.required,progress:t.progress,posted_day:t.posted_day,workers:t.workers.len() as u32})}
});

#[repr(C)]
pub struct ProficiencySummaryC20 {
    pub days: [u64; 5],
    pub work: [u64; 5],
    pub bonus: [u64; 5],
    pub enabled: u32,
    pub profiles: u32,
}
#[repr(C)]
#[derive(Default)]
pub struct WorkProfileC20 {
    pub actor: u64,
    pub last_job: u64,
    pub days: [u32; 5],
    pub work: [u32; 5],
    pub present: u32,
    pub last_day: u32,
    pub last_domain: u32,
    pub last_units: u32,
}
op!(originai_v20_set_work_proficiency(enabled:u32)|w|{
    match enabled{0=>w.set_work_proficiency_v19(false),1=>w.set_work_proficiency_v19(true),_=>Err(V3Error::Invalid)}
});
op!(originai_v20_proficiency_summary(out:*mut ProficiencySummaryC20)|w|{
    check(out)?;let s=w.proficiency_summary_v19().ok_or(V3Error::Invalid)?;
    unsafe{put(out,ProficiencySummaryC20{days:s.days,work:s.work,bonus:s.bonus,enabled:u32::from(s.enabled),profiles:s.profiles})}
});
op!(originai_v20_work_profile(actor:u64,out:*mut WorkProfileC20)|w|{
    check(out)?;w.entity(actor).ok_or(V3Error::Invalid)?;
    let p=w.work_profile_v19(actor).map_or(WorkProfileC20{actor,..Default::default()},|p|WorkProfileC20{actor,last_job:p.last_job,
        days:p.days,work:p.work,present:1,last_day:p.last_day,last_domain:p.last_domain as u32,last_units:p.last_units});
    unsafe{put(out,p)}
});
op!(originai_v20_recipe_domain(recipe:u32,out:*mut u32)|_w|{
    check(out)?;let r=recipe_v6(recipe)?;
    unsafe{put(out,WorkDomainV19::for_recipe(r) as u32)}
});

#[repr(C)]
pub struct SoilSummaryC20 {
    pub harvests: u64,
    pub depleted: u64,
    pub natural_recovered: u64,
    pub compost_used: u64,
    pub compost_recovered: u64,
    pub enabled: u32,
    pub sites: u32,
}
#[repr(C)]
#[derive(Default)]
pub struct SoilSiteC20 {
    pub settlement: u64,
    pub depleted: u64,
    pub natural_recovered: u64,
    pub compost_recovered: u64,
    pub last_amender: u64,
    pub supported: u32,
    pub present: u32,
    pub base: u32,
    pub current: u32,
    pub last_day: u32,
    pub plant_present: u32,
    pub planted_day: u32,
    pub planted_fertility: u32,
    pub fallow_present: u32,
    pub fallow_anchor: u32,
    pub harvests: u32,
    pub harvest_present: u32,
    pub last_harvest_day: u32,
    pub amendments: u32,
    pub amend_present: u32,
    pub last_amend_day: u32,
    pub last_amend_gain: u32,
}
op!(originai_v20_set_soil_care(enabled:u32)|w|{
    match enabled{0=>w.set_soil_care_v20(false),1=>w.set_soil_care_v20(true),_=>Err(V3Error::Invalid)}
});
op!(originai_v20_soil_summary(out:*mut SoilSummaryC20)|w|{
    check(out)?;let s=w.soil_summary_v20().ok_or(V3Error::Invalid)?;
    unsafe{put(out,SoilSummaryC20{harvests:s.harvests,depleted:s.depleted,natural_recovered:s.natural_recovered,
        compost_used:s.compost_used,compost_recovered:s.compost_recovered,enabled:u32::from(s.enabled),sites:s.sites})}
});
op!(originai_v20_soil_site(settlement:u64,out:*mut SoilSiteC20)|w|{
    check(out)?;w.settlement(settlement).ok_or(V3Error::Invalid)?;
    let mut c=SoilSiteC20{settlement,..Default::default()};
    if let Some(f)=w.soil_fertility_v20(settlement){c.supported=1;c.base=u32::from(f);c.current=u32::from(f);}
    if let Some(r)=w.soil_site_v20(settlement){
        c.present=1;c.base=u32::from(r.base);c.current=u32::from(r.current);c.last_day=r.last_day;
        c.depleted=r.depleted;c.natural_recovered=r.natural_recovered;c.compost_recovered=r.compost_recovered;
        c.harvests=r.harvests;c.harvest_present=u32::from(r.last_harvest_day.is_some());c.last_harvest_day=r.last_harvest_day.unwrap_or(0);
        c.amendments=r.amendments;c.amend_present=u32::from(r.last_amend_day.is_some());c.last_amend_day=r.last_amend_day.unwrap_or(0);c.last_amender=r.last_amender.unwrap_or(0);c.last_amend_gain=u32::from(r.last_amend_gain);
        if let Some(p)=r.active_plant{c.plant_present=1;c.planted_day=p.planted_day;c.planted_fertility=u32::from(p.fertility);}
        if let Some(d)=r.fallow_anchor{c.fallow_present=1;c.fallow_anchor=d;}
    }
    unsafe{put(out,c)}
});

#[repr(C)]
pub struct WasteC20 {
    pub load_days: u64,
    pub damage: [u64; 2],
    pub enabled: u32,
    pub last_day: u32,
    pub exposed_days: u32,
    pub onsite: u32,
}
op!(originai_v20_set_waste_pressure(enabled:u32)|w|{
    match enabled{0=>w.set_waste_pressure(false),1=>w.set_waste_pressure(true),_=>Err(V3Error::Invalid)}
});
op!(originai_v20_waste_exposure(settlement:u64,out:*mut WasteC20)|w|{
    check(out)?;
    let r=w.waste_exposure(settlement).ok_or(V3Error::Invalid)?;
    unsafe{put(out,WasteC20{
        load_days:r.load_days,damage:r.damage,enabled:u32::from(w.waste_pressure_enabled()),
        last_day:r.last_day,exposed_days:r.exposed_days,onsite:w.onsite_organic_waste(settlement),
    })}
});

op!(originai_v20_set_camp_reserves(enabled:u32)|w|{
    match enabled{0=>w.set_camp_reserves(false),1=>w.set_camp_reserves(true),_=>Err(V3Error::Invalid)}
});
op!(originai_v20_camp_reserves(out:*mut u32)|w|{
    unsafe{put(out,u32::from(w.camp_reserves()))}
});

#[repr(C)]
pub struct PlotInput20 {
    pub x: i32,
    pub y: i32,
    pub profile: u32,
    pub plant: u32,
}
#[repr(C)]
pub struct PlotState20 {
    pub actor: u64,
    pub visit_day: u32,
    pub care: u32,
    pub profile: u32,
    pub plant: u32,
    pub health: u32,
    pub growth_days: u32,
    pub moisture: u32,
    pub runoff: u32,
    pub erosion: u32,
    pub debris: u32,
    pub seed_plant: u32,
    pub warm_days: u32,
}
op!(originai_v20_add_plots(rows:*const PlotInput20,count:u32)|w|{
 check(rows)?;
 if count==0{return Err(V3Error::Invalid)}
 if count as usize>landscape::MAX_PLOTS{return Err(V3Error::Capacity)}
 let mut batch=Vec::with_capacity(count as usize);
 for r in unsafe{std::slice::from_raw_parts(rows,count as usize)}{
 let plant=u16::try_from(r.plant).map_err(|_|V3Error::Invalid)?;
 let profile=u8::try_from(r.profile).map_err(|_|V3Error::Invalid)?;
 batch.push((Position{x:r.x,y:r.y},profile,(plant!=0).then_some(plant)));
 }
 w.add_plots(&batch)
});
op!(originai_v20_plot(x:i32,y:i32,out:*mut PlotState20)|w|{
 use landscape::Care;
 let p=w.plot(Position{x,y}).ok_or(V3Error::Invalid)?;
 unsafe{put(out,PlotState20{
 actor:p.last_visit.map_or(0,|v|v.actor),visit_day:p.last_visit.map_or(0,|v|v.day),
 care:p.last_visit.map_or(0,|v|match v.care{Care::Irrigate=>1,Care::Drain=>2,Care::Brace=>3}),
 profile:p.profile.into(),plant:p.tree.map_or(0,|t|t.plant.into()),health:p.tree.map_or(0,|t|t.health.into()),growth_days:p.tree.map_or(0,|t|t.growth_days),
 moisture:p.moisture.into(),runoff:p.runoff_store.into(),erosion:p.erosion.into(),debris:p.debris.into(),
 seed_plant:p.seed.map_or(0,|s|s.plant.into()),warm_days:p.seed.map_or(0,|s|s.warm_days.into())
 })}
});
op!(originai_v20_display_name(id:u64,out:*mut u8,capacity:u32,len:*mut u32)|w|{
 check(len)?;
 let name=w.display_name(id).ok_or(V3Error::Invalid)?;
 if capacity as usize<=name.len(){return Err(V3Error::Capacity)}
 check(out)?;
 unsafe{ptr::copy_nonoverlapping(name.as_ptr(),out,name.len());out.add(name.len()).write(0);put(len,name.len() as u32)}
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ViewRequest20 {
    pub cursor: u64,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}
#[repr(C)]
pub struct ViewPage20 {
    pub next: u64,
    pub count: u32,
    pub day: u32,
}
#[repr(C)]
#[derive(Default)]
pub struct ViewRow20 {
    pub id: u64,
    pub x: i32,
    pub y: i32,
    pub profile: u32,
    pub plant: u32,
    pub growth_days: u32,
    pub moisture: u32,
    pub erosion: u32,
    pub debris: u32,
    pub health: u32,
    pub species: u32,
    pub detail: u32,
    pub age: u32,
    pub fatigue: u32,
    pub goal: u32,
    pub status: u32,
    pub purpose: u32,
    pub progress: u32,
    pub required: u32,
    pub review_day: u32,
    pub continuity: u32,
}
impl ViewRow20 {
    fn record(w: &WorldV3, pos: Position, entity: Option<&Entity>) -> Self {
        let mut row = Self {
            x: pos.x,
            y: pos.y,
            ..Self::default()
        };
        if let Some(e) = entity {
            row.id = e.id();
            (row.species, row.detail) = match e.species() {
                SpeciesId::Human => (1, 0),
                SpeciesId::SyntheticOther(n) => (2, n),
            };
            row.health = e.health().into();
            row.age = e.age_years();
            row.fatigue = e.fatigue().into();
            if let Some(c) = e.cognition_v4() {
                row.continuity = c.purpose_checkpoint.is_some().into();
                if let Some(plan) = c.plan {
                    row.goal = plan.goal as u32 + 1;
                    row.status = match plan.status {
                        PlanStatus::Active => 1,
                        PlanStatus::Completed => 2,
                        PlanStatus::Postponed => 3,
                        PlanStatus::Abandoned => 4,
                    };
                }
                if let Some(p) = c.purpose {
                    row.purpose = p.goal as u32 + 1;
                    row.progress = p.progress.into();
                    row.required = p.required.into();
                    row.review_day = p.review_day;
                }
            }
        } else if let Some(p) = w.plot(pos) {
            row.profile = p.profile.into();
            row.moisture = p.moisture.into();
            row.erosion = p.erosion.into();
            row.debris = p.debris.into();
            if let Some(t) = p.tree {
                row.plant = t.plant.into();
                row.growth_days = t.growth_days;
                row.health = t.health.into();
            }
        }
        row
    }
}
op!(originai_v20_view(request:*const ViewRequest20,rows:*mut ViewRow20,capacity:u32,page:*mut ViewPage20)|w|{
    check(request)?;
    check(rows)?;
    check(page)?;
    if !(1..=1024).contains(&capacity){return Err(V3Error::Invalid)}
    let q=unsafe{*request};
    let mut records=w.visible_records(Position{x:q.x,y:q.y},q.width,q.height,q.cursor)?;
    let mut count=0;
    let mut next=0;
    for (key,pos,e) in records.by_ref().take(capacity as usize){
        unsafe{rows.add(count).write(ViewRow20::record(w,pos,e))};
        count+=1;
        next=key+1;
    }
    if records.next().is_none(){next=0;}
    unsafe{put(page,ViewPage20{next,count:count as u32,day:w.completed_day()})}
});
/// Read-only presentation extension: no private memories, reproductive
/// roles, or writable state. Body is a visual selection, not biological sex.
#[repr(C)]
pub struct CitizenViewRow20 {
    pub base: ViewRow20,
    pub appearance_seed: u64,
    pub founder: u32,
    pub life_stage: u32,
    pub presentation_body: u32,
    pub name_len: u32,
    pub name: [u8; 81],
}
impl CitizenViewRow20 {
    fn record(w: &WorldV3, pos: Position, entity: Option<&Entity>) -> Result<Self, V3Error> {
        let mut out = Self {
            base: ViewRow20::record(w, pos, entity),
            appearance_seed: 0,
            founder: 0,
            life_stage: 0,
            presentation_body: 0,
            name_len: 0,
            name: [0; 81],
        };
        if let Some(e) = entity {
            let name = w.display_name(e.id()).ok_or(V3Error::BadSave)?;
            if name.len() > 80 || name.as_bytes().contains(&0) {
                return Err(V3Error::BadSave);
            }
            out.name[..name.len()].copy_from_slice(name.as_bytes());
            out.name_len = name.len() as u32;
            if let Some(g) = w.genome_v5(e.id()) {
                out.appearance_seed = g.appearance_seed;
                out.life_stage = match life_stage_v5(e.age_years()) {
                    LifeStageV5::Infant => 1,
                    LifeStageV5::YoungChild => 2,
                    LifeStageV5::Child => 3,
                    LifeStageV5::Adolescent => 4,
                    LifeStageV5::Adult => 5,
                    LifeStageV5::Elder => 6,
                };
                if w.founder_bottleneck_unresolved_v5() == Some(true) && (1..=5).contains(&e.id()) {
                    out.founder = e.id() as u32;
                    out.presentation_body = if e.id() == 1 { 1 } else { 2 };
                } else {
                    // Stable non-biological rendering choice; never infer from reproductive role.
                    out.presentation_body = 1 + (g.appearance_seed & 1) as u32;
                }
            }
        }
        Ok(out)
    }
}
op!(originai_v20_citizen_view(request:*const ViewRequest20,rows:*mut CitizenViewRow20,capacity:u32,page:*mut ViewPage20)|w|{
    check(request)?; check(rows)?; check(page)?;
    if !(1..=1024).contains(&capacity){return Err(V3Error::Invalid)}
    let q=unsafe{*request};
    let mut records=w.visible_records(Position{x:q.x,y:q.y},q.width,q.height,q.cursor)?;
    let mut output=Vec::with_capacity(capacity as usize);
    let mut next=0;
    for (key,pos,e) in records.by_ref().take(capacity as usize){
        output.push(CitizenViewRow20::record(w,pos,e)?);
        next=key+1;
    }
    if records.next().is_none(){next=0;}
    let count=output.len() as u32;
    for (i,row) in output.into_iter().enumerate(){unsafe{rows.add(i).write(row)}}
    unsafe{put(page,ViewPage20{next,count,day:w.completed_day()})}
});
op!(originai_v20_purpose_continuity(id:u64,enabled:u32)|w|{
    match enabled{0=>w.set_purpose_continuity(id,false),1=>w.set_purpose_continuity(id,true),_=>Err(V3Error::Invalid)}
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OverviewRequest20 {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub columns: u32,
    pub rows: u32,
}
#[repr(C)]
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct OverviewCell20 {
    pub residents: u32,
    pub settlements: u32,
    pub plots: u32,
    pub trees: u32,
    pub seedlings_pending: u32,
    pub stressed_trees: u32,
    pub canopy_sum: u32,
    pub moisture_sum: u32,
    pub erosion_sum: u32,
    pub debris_sum: u32,
    pub visits_today: u32,
}
impl OverviewRequest20 {
    fn size(self) -> Result<usize, V3Error> {
        if !(1..=64).contains(&self.columns)
            || !(1..=64).contains(&self.rows)
            || self.width < self.columns
            || self.height < self.rows
            || !(Position {
                x: self.x,
                y: self.y,
            })
            .valid()
            || i64::from(self.x) + i64::from(self.width) > i64::from(WORLD_LIMIT)
            || i64::from(self.y) + i64::from(self.height) > i64::from(WORLD_LIMIT)
        {
            return Err(V3Error::Invalid);
        }
        Ok((self.columns * self.rows) as usize)
    }
    fn index(self, p: Position) -> Option<usize> {
        let x = (p.x - self.x) as u32;
        let y = (p.y - self.y) as u32;
        if x >= self.width || y >= self.height {
            return None;
        }
        // A valid rectangle is at most 40 million tiles wide. Scaling by 64 fits u32.
        Some(
            ((y * self.rows / self.height) * self.columns + x * self.columns / self.width) as usize,
        )
    }
    fn collect(self, w: &WorldV3, capacity: u32) -> Result<Vec<OverviewCell20>, V3Error> {
        w.require_idle_view()?;
        let size = self.size()?;
        if size > capacity as usize {
            return Err(V3Error::Capacity);
        }
        let mut cells = vec![OverviewCell20::default(); size];
        for (pos, n) in w.occupied_tiles() {
            if let Some(i) = self.index(pos) {
                cells[i].residents += n;
            }
        }
        for pos in w.settlement_tiles() {
            if let Some(i) = self.index(pos) {
                cells[i].settlements += 1;
            }
        }
        for p in w.plots() {
            let Some(i) = self.index(p.position) else {
                continue;
            };
            let c = &mut cells[i];
            c.plots += 1;
            c.moisture_sum += u32::from(p.moisture);
            c.erosion_sum += u32::from(p.erosion);
            c.debris_sum += u32::from(p.debris);
            c.seedlings_pending += u32::from(p.seed.is_some());
            c.visits_today += u32::from(p.last_visit.is_some_and(|v| v.day == w.completed_day()));
            if let Some(t) = p.tree {
                c.trees += 1;
                c.stressed_trees += u32::from(t.health < 60);
                c.canopy_sum += u32::from(t.canopy().min(t.health));
            }
        }
        Ok(cells)
    }
}
op!(originai_v20_overview(request:*const OverviewRequest20,out:*mut OverviewCell20,capacity:u32,day:*mut u32)|w|{
 check(request)?;check(out)?;check(day)?;
 let q=unsafe{*request};
 let cells=q.collect(w,capacity)?;
 unsafe{ptr::copy_nonoverlapping(cells.as_ptr(),out,cells.len());put(day,w.completed_day())}
});

#[cfg(test)]
mod overview_tests {
    use super::*;
    #[test]
    fn whole_map_matches_records_across_replay() {
        let mut w = WorldV3::synthetic_region_v20(42, 300).unwrap();
        let edge = WORLD_LIMIT - 1;
        w.add_plots(&[
            (
                Position {
                    x: -WORLD_LIMIT,
                    y: -WORLD_LIMIT,
                },
                6,
                Some(147),
            ),
            (Position { x: edge, y: edge }, 7, None),
        ])
        .unwrap();
        let q = OverviewRequest20 {
            x: -WORLD_LIMIT,
            y: -WORLD_LIMIT,
            width: (WORLD_LIMIT * 2) as u32,
            height: (WORLD_LIMIT * 2) as u32,
            columns: 64,
            rows: 64,
        };
        assert_eq!(q.collect(&w, 4095), Err(V3Error::Capacity));
        assert_eq!(
            OverviewRequest20 {
                width: u32::MAX,
                ..q
            }
            .size(),
            Err(V3Error::Invalid)
        );
        w.advance(2, 1).unwrap();
        assert_eq!(q.collect(&w, 4096), Err(V3Error::Busy));
        w.advance(0, 10000).unwrap();
        let hash = w.hash().unwrap();
        let cells = q.collect(&w, 4096).unwrap();
        assert_eq!(cells[0].trees, 1);
        assert_eq!(cells[4095].plots, 1);
        let mut totals = vec![0u32; 4096];
        for e in w.entities().filter(|e| e.life() == Life::Alive) {
            totals[q.index(e.position()).unwrap()] += 1;
        }
        assert_eq!(
            totals,
            cells.iter().map(|c| c.residents).collect::<Vec<_>>()
        );
        assert_eq!(hash, w.hash().unwrap());
        let restored = WorldV3::from_compact_v20(&w.to_compact_v20().unwrap()).unwrap();
        assert_eq!(cells, q.collect(&restored, 4096).unwrap());
    }
    #[test]
    fn uneven_bins_exclude_outside_tiles() {
        let q = OverviewRequest20 {
            x: -2,
            y: -1,
            width: 5,
            height: 3,
            columns: 2,
            rows: 2,
        };
        assert_eq!(q.size(), Ok(4));
        assert_eq!(q.index(Position::ORIGIN), Some(0));
        assert_eq!(q.index(Position { x: 1, y: 1 }), Some(3));
        assert_eq!(q.index(Position { x: -3, y: 1 }), None);
        assert_eq!(q.index(Position { x: 3, y: -1 }), None);
    }
}
