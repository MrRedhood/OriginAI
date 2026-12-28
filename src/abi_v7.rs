//! Version-7 opaque C ABI for actual human lifecycle and world progression.
//! No API sets romantic feelings, consent, conception, pregnancy or parentage.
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
    if w.spatial_version() != 7 {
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
pub struct HumanV7 {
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
pub struct RomanceV7 {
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
pub struct PregnancyRecordV7 {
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
fn pregnancy_record(p: Option<&PregnancyV5>) -> PregnancyRecordV7 {
    p.map_or_else(PregnancyRecordV7::default, |p| PregnancyRecordV7 {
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
pub struct FamilyEventC7 {
    pub id: u64,
    pub actor: u64,
    pub peer: u64,
    pub day: u32,
    pub kind: u32,
    pub amount: u32,
}
#[repr(C)]
pub struct FamilyEventSummaryV7 {
    pub counts: [u64; 12],
    pub oldest_id: u64,
    pub newest_id: u64,
    pub retained: u32,
}
#[repr(C)]
pub struct ConceptionSummaryV7 {
    pub attempts: u64,
    pub failed: u64,
    pub pregnancies: u64,
}
#[repr(C)]
pub struct ProgressV7 {
    pub core: ProgressV4,
    pub births: u32,
    pub family_events: u64,
}
#[repr(C)]
pub struct UpgradeReceiptV7 {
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
pub extern "C" fn originai_v7_version() -> u32 {
    7
}
/// # Safety
/// out fresh writable aligned caller handle storage, disjoint from all worlds.
#[no_mangle]
pub unsafe extern "C" fn originai_v7_create(
    seed: u64,
    mode: u32,
    count: u32,
    out: *mut *mut WorldV3,
) -> u32 {
    guarded(|| {
        check(out)?;
        let w = match mode {
            0 if count == 5 => WorldV3::canonical_v7(seed),
            1 => WorldV3::synthetic_region_v7(seed, count as usize)?,
            _ => return Err(V3Error::Invalid),
        };
        unsafe { put(out, Box::into_raw(Box::new(w))) }
    })
}
/// # Safety
/// Live exclusive v7 handle; never use after successful close.
#[no_mangle]
pub unsafe extern "C" fn originai_v7_close(handle: *mut WorldV3) -> u32 {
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
        /// Live exclusive v7 handle; caller-owned aligned disjoint pointer storage.
        #[no_mangle]pub unsafe extern "C" fn $name(handle:*mut WorldV3,$($arg:$t),*)->u32{
            guarded(||{let $w=unsafe{world(handle)?};$body})
        }
    }
}
op!(originai_v7_population(out:*mut PopulationV4)|w|{
    let mut tiers=[0;5];for e in w.entities().filter(|e|e.life()==Life::Alive){tiers[e.cognition_v4().ok_or(V3Error::BadSave)?.tier as usize]+=1;}
    unsafe{put(out,PopulationV4{next_entity_id:w.next_entity_id(),total_records:w.population_size() as u32,living_entities:w.get_living_entities() as u32,living_humans:w.get_living_humans(),completed_day:w.completed_day(),pending_days:w.pending_days(),game_over:u32::from(w.game_over()),tiers})}
});
op!(originai_v7_advance(days:u32,budget:u32,out:*mut ProgressV7)|w|{
    check(out)?;let old=w.aggregate_work_v4();let records=w.population_size();let events:u64=w.family_event_counts_v5().unwrap().iter().sum();
    let p=w.advance(days,budget)?;let total=w.aggregate_work_v4();let new_events:u64=w.family_event_counts_v5().unwrap().iter().sum();
    unsafe{put(out,ProgressV7{core:ProgressV4{completed_day:p.completed_day,actor_steps:p.actor_steps,work_used:p.work_used,pending_days:p.pending_days,
        in_progress_day:p.in_progress_day.unwrap_or(0),loaded_chunks:w.loaded_chunks() as u32,modified_chunks:w.modified_chunks() as u32,aggregate_work:(total-old) as u32,aggregate_total:total},
        births:(w.population_size()-records) as u32,family_events:new_events-events})}
});
op!(originai_v7_entity(id:u64,out:*mut EntityV3)|w|{
    let e=w.entity(id).ok_or(V3Error::Invalid)?;let(k,d)=match e.species(){SpeciesId::Human=>(1,0),SpeciesId::SyntheticOther(n)=>(2,n)};let p=e.position();let dest=e.destination().unwrap_or(Position::ORIGIN);
    unsafe{put(out,EntityV3{id,species_kind:k,species_detail:d,life:life(e.life()),age_years:e.age_years(),x:p.x,y:p.y,has_destination:u32::from(e.destination().is_some()),destination_x:dest.x,destination_y:dest.y,
        health:u32::from(e.health()),fatigue:u32::from(e.fatigue()),lod:e.cognition_v4().ok_or(V3Error::BadSave)?.tier as u32,skill:u32::from(e.mind().skill()),name_len:e.name().len() as u32,inventory:RES.map(|r|e.inventory(r)),name_utf8:named(e.name())?})}
});
op!(originai_v7_human(id:u64,out:*mut HumanV7)|w|{
    let e=w.entity(id).ok_or(V3Error::Invalid)?;let p=w.human_profile_v5(id).ok_or(V3Error::Invalid)?;
    let mut guardians=[0;2];for(i,&g)in p.guardians.iter().enumerate(){guardians[i]=g;}
    unsafe{put(out,HumanV7{id,parents:p.parents.unwrap_or([0;2]),guardians,age:e.age_years(),
        stage:match life_stage_v5(e.age_years()){LifeStageV5::Infant=>1,LifeStageV5::YoungChild=>2,LifeStageV5::Child=>3,LifeStageV5::Adolescent=>4,LifeStageV5::Adult=>5,LifeStageV5::Elder=>6},
        role:match p.role{HumanRole::Gestational=>1,HumanRole::Donor=>2,HumanRole::Unspecified=>3},
        romantic_drive:u32::from(p.romantic_drive),parenthood_drive:u32::from(p.parenthood_drive),relationship_count:p.romance.len() as u32,birth_present:u32::from(p.birth_day.is_some()),birth_day:p.birth_day.unwrap_or(0),guardian_count:p.guardians.len() as u32,former_guardian_count:p.former_guardians.len() as u32})}
});
op!(originai_v7_romance(id:u64,index:u32,out:*mut RomanceV7)|w|{
    let r=w.human_profile_v5(id).and_then(|p|p.romance.get(index as usize)).ok_or(V3Error::Invalid)?;
    unsafe{put(out,RomanceV7{peer:r.peer,meetings:u32::from(r.meetings),attraction:u32::from(r.attraction),affection:u32::from(r.affection),trust:u32::from(r.trust),first_contact:r.first_contact,last_contact:r.last_contact,
        choice:match r.choice{RomanceChoice::Undecided=>0,RomanceChoice::Interested=>1,RomanceChoice::Love=>2,RomanceChoice::Declined=>3,RomanceChoice::Withdrawn=>4},choice_day:r.choice_day,
        parenthood:match r.parenthood{ParenthoodChoice::Undecided=>0,ParenthoodChoice::Willing=>1,ParenthoodChoice::Declined=>2,ParenthoodChoice::Postponed=>3},parenthood_day:r.parenthood_day,mutual:u32::from(w.mutually_in_love_v5(id,r.peer)),commitment:match r.commitment{CommitmentChoice::Undecided=>0,CommitmentChoice::Willing=>1,CommitmentChoice::Declined=>2,CommitmentChoice::Withdrawn=>3},commitment_day:r.commitment_day,mutual_commitment:u32::from(w.mutually_committed_v5(id,r.peer))})}
});
op!(originai_v7_parenthood_gate(a:u64,b:u64,out:*mut u32)|w|{
    if a==b||w.entity(a).is_none()||w.entity(b).is_none(){return Err(V3Error::Invalid);}
    let result=match w.parenthood_gate_v5(a,b){ParenthoodGateV5::Eligible=>1,ParenthoodGateV5::NotHuman=>2,ParenthoodGateV5::NotAdult=>3,ParenthoodGateV5::NotLiving=>4,
        ParenthoodGateV5::CloseKin=>5,ParenthoodGateV5::NotMutualLove=>6,ParenthoodGateV5::NotSharedIntent=>7,ParenthoodGateV5::IncompatibleBiology=>8,ParenthoodGateV5::HealthOrNeeds=>9,ParenthoodGateV5::NotCoLocated=>10,ParenthoodGateV5::StaleIntent=>11,ParenthoodGateV5::RecentCoercion=>12};
    unsafe{put(out,result)}
});
op!(originai_v7_offer_guardianship(adult:u64,child:u64,out:*mut u32)|w|{
    check(out)?;let r=w.offer_guardianship_v5(adult,child)?;
    unsafe{put(out,match r{GuardianReplyV5::Accepted=>1,GuardianReplyV5::RefusedCapacity=>2,GuardianReplyV5::RefusedAdult=>3,GuardianReplyV5::RefusedChild=>4,GuardianReplyV5::RefusedHealth=>5})}
});
op!(originai_v7_refuse_coercion(a:u64,b:u64)|w|{w.refuse_coercion_v5(a,b)});
op!(originai_v7_conceptions(out:*mut ConceptionSummaryV7)|w|{
    let(attempts,failed,pregnancies)=w.conception_counts_v5().ok_or(V3Error::Invalid)?;
    unsafe{put(out,ConceptionSummaryV7{attempts,failed,pregnancies})}
});
op!(originai_v7_pregnancy(id:u64,out:*mut PregnancyRecordV7)|w|{
    let p=w.pregnancy_v5(id).ok_or(V3Error::Invalid)?;unsafe{put(out,pregnancy_record(Some(p)))}
});
op!(originai_v7_active_pregnancy(actor:u64,out:*mut PregnancyRecordV7)|w|{
    if w.human_profile_v5(actor).is_none(){return Err(V3Error::Invalid);}
    unsafe{put(out,pregnancy_record(w.active_pregnancy_v5(actor)))}
});
op!(originai_v7_family_events(out:*mut FamilyEventSummaryV7)|w|{
    let counts=w.family_event_counts_v5().ok_or(V3Error::Invalid)?;
    let mut oldest=0;let mut newest=0;let mut retained=0;
    for e in w.family_events_v5(){if retained==0{oldest=e.id;}newest=e.id;retained+=1;}
    unsafe{put(out,FamilyEventSummaryV7{counts,oldest_id:oldest,newest_id:newest,retained})}
});
op!(originai_v7_family_event(id:u64,out:*mut FamilyEventC7)|w|{
    let e=w.family_events_v5().find(|e|e.id==id).ok_or(V3Error::Invalid)?;
    unsafe{put(out,FamilyEventC7{id:e.id,actor:e.actor,peer:e.peer,day:e.day,kind:u32::from(e.kind as u8)+1,amount:e.amount})}
});
op!(originai_v7_interest(enabled:u32,x:i32,y:i32,detailed:u32,local:u32,settlement:u32,regional:u32)|w|{
    if enabled>1{return Err(V3Error::Invalid);}w.configure_interest_v4(InterestV4{focus:(enabled==1).then_some(Position{x,y}),detailed,local,settlement,regional})
});
op!(originai_v7_gather(actor:u64,r:u32,amount:u32)|w|{w.gather(actor,resource(r)?,amount)});
op!(originai_v7_transfer(from:u64,to:u64,r:u32,amount:u32)|w|{w.transfer(from,to,resource(r)?,amount)});
op!(originai_v7_deposit(actor:u64,settlement:u64,r:u32,amount:u32)|w|{w.deposit(actor,settlement,resource(r)?,amount)});
op!(originai_v7_withdraw(actor:u64,settlement:u64,r:u32,amount:u32)|w|{w.withdraw(actor,settlement,resource(r)?,amount)});
op!(originai_v7_build(actor:u64,settlement:u64,kind:u32)|w|{w.propose_structure(actor,settlement,structure(kind)?)});
op!(originai_v7_cancel_build(actor:u64,settlement:u64)|w|{w.cancel_structure(actor,settlement)});
op!(originai_v7_spawn_synthetic(kind:u32,detail:u32,age:u32,x:i32,y:i32,out:*mut u64)|w|{
    check(out)?;let id=w.spawn_synthetic(species(kind,detail)?,age,Position{x,y})?;unsafe{put(out,id)}
});
op!(originai_v7_retire_synthetic(id:u64)|w|{w.retire_synthetic(id)});
op!(originai_v7_establish(actor:u64,name:*const u8,len:u32,out:*mut u64)|w|{
    check(name)?;check(out)?;if len==0||len>80{return Err(V3Error::Invalid);}
    let name=std::str::from_utf8(unsafe{std::slice::from_raw_parts(name,len as usize)}).map_err(|_|V3Error::Invalid)?;
    let id=w.establish_settlement(actor,name)?;unsafe{put(out,id)}
});
op!(originai_v7_invite(settlement:u64,actor:u64,out:*mut u32)|w|{
    check(out)?;let accepted=w.invite_member(settlement,actor)?;unsafe{put(out,u32::from(accepted))}
});
op!(originai_v7_leave(actor:u64)|w|{w.leave_settlement(actor)});
op!(originai_v7_offer_travel(actor:u64,x:i32,y:i32,out:*mut u32)|w|{
    check(out)?;let r=w.offer_destination(actor,Position{x,y})?;unsafe{put(out,match r{TravelReply::Accepted=>1,TravelReply::RefusedHealth=>2,TravelReply::RefusedScarcity=>3,TravelReply::RefusedWeather=>4,TravelReply::RefusedPreference=>5,TravelReply::RefusedNoRoute=>6})}
});
op!(originai_v7_offer_migration(actor:u64,destination:u64,out:*mut u32)|w|{
    check(out)?;let r=w.offer_migration_v4(actor,destination)?;unsafe{put(out,match r{MigrationReply::Accepted=>1,MigrationReply::RefusedHealth=>2,MigrationReply::RefusedPreference=>3,MigrationReply::RefusedNoRoute=>4,MigrationReply::RefusedExisting=>5})}
});
op!(originai_v7_post_supply(actor:u64,settlement:u64,r:u32,amount:u32,priority:u32,out:*mut u64)|w|{
    check(out)?;let id=w.post_supply_v4(actor,settlement,resource(r)?,amount,u8::try_from(priority).map_err(|_|V3Error::Invalid)?)?;unsafe{put(out,id)}
});
op!(originai_v7_cancel_supply(actor:u64,task:u64)|w|{w.cancel_supply_v4(actor,task)});
op!(originai_v7_abandon_task(actor:u64)|w|{w.abandon_task_v4(actor)});
op!(originai_v7_chunk(x:i32,y:i32,out:*mut ChunkV3)|w|{
    check(out)?;let c=w.query_chunk(ChunkCoord{x,y})?;unsafe{put(out,ChunkV3{x,y,terrain:terrain(c.terrain),travel_cost:c.terrain.travel_cost().map_or(0,u32::from),capacity:c.capacity,available:c.available})}
});
op!(originai_v7_settlement(id:u64,out:*mut SettlementV3)|w|{
    let s=w.settlement(id).ok_or(V3Error::Invalid)?;let p=s.position();let(kind,work,required)=s.project().map_or((0,0,0),|p|(match p.kind(){StructureKind::BasicShelter=>1,StructureKind::BasicStorage=>2},p.completed_work(),p.required_work()));
    unsafe{put(out,SettlementV3{id,x:p.x,y:p.y,member_count:s.members().count() as u32,capacity:s.capacity(),shelter:u32::from(s.has_shelter()),storage:u32::from(s.has_storage()),project_kind:kind,project_work:work,project_required:required,name_len:s.name().len() as u32,stock:RES.map(|r|s.stock(r)),name_utf8:named(s.name())?})}
});
op!(originai_v7_execution(out:*mut ExecutionV4)|w|{
    unsafe{put(out,ExecutionV4{workers:1,parallel_supported:0,route_cache_entries:w.route_cache_size() as u32,route_cache_limit:128,loaded_chunks:w.loaded_chunks() as u32,chunk_cache_limit:MAX_CACHED_CHUNKS as u32})}
});
op!(originai_v7_set_workers(count:u32)|_w|{if count==1{Ok(())}else{Err(V3Error::Invalid)}});
op!(originai_v7_clear_caches() | w | {
    w.clear_route_cache();
    w.unload_cached_chunks();
    Ok(())
});
op!(originai_v7_hash(out:*mut u8)|w|{
    check(out)?;let h=hash_bytes(&w.hash()?)?;unsafe{ptr::copy_nonoverlapping(h.as_ptr(),out,64);}Ok(())
});
op!(originai_v7_save(format:u32,buffer:*mut u8,capacity:u32,out_len:*mut u32)|w|{
    check(out_len)?;if buffer.is_null()&&capacity!=0{return Err(V3Error::Invalid);}
    let bytes=match format{0=>w.to_compact_v7()?,1=>w.to_json()?,_=>return Err(V3Error::Invalid)};
    unsafe{put(out_len,bytes.len() as u32)?;}if buffer.is_null(){return Ok(());}
    if (capacity as usize)<bytes.len(){return Err(V3Error::Capacity);}
    unsafe{ptr::copy_nonoverlapping(bytes.as_ptr(),buffer,bytes.len());}Ok(())
});
/// # Safety
/// bytes readable len, out fresh aligned disjoint caller storage.
#[no_mangle]
pub unsafe extern "C" fn originai_v7_load(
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
        let w = if b.starts_with(&COMPACT_MAGIC_V7) {
            WorldV3::from_compact_v7(b)?
        } else {
            WorldV3::from_json(b)?
        };
        if w.spatial_version() != 7 {
            return Err(V3Error::BadSave);
        }
        unsafe { put(out, Box::into_raw(Box::new(w))) }
    })
}
/// # Safety
/// bytes readable; out/receipt fresh writable aligned disjoint.
#[no_mangle]
pub unsafe extern "C" fn originai_v7_migrate(
    bytes: *const u8,
    len: u32,
    out: *mut *mut WorldV3,
    receipt: *mut UpgradeReceiptV7,
) -> u32 {
    match catch_unwind(AssertUnwindSafe(|| -> Result<u32, V3Error> {
        check(bytes)?;
        check(out)?;
        check(receipt)?;
        if len == 0 || len as usize > MAX_SAVE_BYTES {
            return Err(V3Error::Capacity);
        }
        let b = unsafe { std::slice::from_raw_parts(bytes, len as usize) };
        let (w, r) = match migrate_to_v7(b) {
            Ok(x) => x,
            Err(MigrationV7Error::BadSave) => return Ok(BAD_SAVE),
            Err(MigrationV7Error::Capacity) => return Ok(CAPACITY),
            Err(MigrationV7Error::NonSpatialHistory) => return Ok(9),
            Err(MigrationV7Error::UnsafeBoundary) => return Ok(10),
            Err(MigrationV7Error::AlreadyModern) => return Ok(11),
            Err(MigrationV7Error::NotCanonical) => return Ok(12),
        };
        let old = hash_bytes(&r.source_hash)?;
        let new = hash_bytes(&r.spatial_hash)?;
        unsafe {
            put(
                receipt,
                UpgradeReceiptV7 {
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
pub struct HumanGenomeC7 {
    pub appearance_seed: u64,
    pub physical: [u32; 8],
    pub temperament: [u32; 5],
    pub founder_lineage_mask: u32,
}
op!(originai_v7_genome(id:u64,out:*mut HumanGenomeC7)|w|{
    let g=w.genome_v5(id).ok_or(V3Error::Invalid)?;
    unsafe{put(out,HumanGenomeC7{appearance_seed:g.appearance_seed,physical:g.physical.map(u32::from),temperament:g.temperament.map(u32::from),founder_lineage_mask:u32::from(g.founder_lineage_mask)})}
});
op!(originai_v7_bottleneck_unresolved(out:*mut u32)|w|{
    unsafe{put(out,u32::from(w.founder_bottleneck_unresolved_v5().ok_or(V3Error::Invalid)?))}
});
op!(originai_v7_former_guardian(actor:u64,index:u32,out:*mut u64)|w|{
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
pub struct RecipeC7 {
    pub raw: [u32; 6],
    pub input: [u32; GOODS_COUNT],
    pub output: [u32; GOODS_COUNT],
    pub labor: u32,
    pub skill: u32,
    pub needs_tool: u32,
    pub special: u32,
}
#[repr(C)]
pub struct ProcessingC7 {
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
pub struct GoodsC7 {
    pub amounts: [u32; GOODS_COUNT],
    pub tool_uses: u32,
    pub food_exposure: u32,
    pub spoiled: u64,
}
#[repr(C)]
pub struct EconomyTotalsC7 {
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
pub struct ConditionC7 {
    pub present: u32,
    pub durability: u32,
    pub built_day: u32,
    pub last_inspection: u32,
    pub repairs: u32,
    pub material: [u32; 6],
}
#[repr(C)]
#[derive(Default)]
pub struct CropC7 {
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
pub struct UtilityC7 {
    pub last_heat_day: u32,
    pub heat_jobs: u32,
    pub treatment_jobs: u32,
}
op!(originai_v7_recipe(id:u32,out:*mut RecipeC7)|_w|{
 let r=recipe_v6(id)?;
 unsafe{put(out,RecipeC7{raw:r.raw(),input:r.inputs(),output:r.outputs(),labor:r.labor(),skill:u32::from(r.skill()),needs_tool:u32::from(r.needs_tool()),special:u32::from(r.structural_job()||r.farm_job())})}
});
op!(originai_v7_processing_count(out:*mut u32)|w|{unsafe{put(out,w.processing_jobs_v6().count() as u32)}});
op!(originai_v7_offer_processing(actor:u64,settlement:u64,recipe:u32,priority:u32,out:*mut u64)|w|{
 check(out)?;let priority=u8::try_from(priority).map_err(|_|V3Error::Invalid)?;
 let id=w.offer_processing_v6(actor,settlement,recipe_v6(recipe)?,priority)?;unsafe{put(out,id)}
});
op!(originai_v7_cancel_processing(actor:u64,id:u64)|w|{w.cancel_processing_v6(actor,id)});
op!(originai_v7_processing(id:u64,out:*mut ProcessingC7)|w|{
 let j=w.processing_job_v6(id).ok_or(V3Error::Invalid)?;
 let r=RECIPES_V6.iter().position(|r|*r==j.recipe).ok_or(V3Error::BadSave)? as u32;
 let state=match j.state{ProcessingStateV6::Open=>1,ProcessingStateV6::Completed=>2,ProcessingStateV6::Cancelled=>3};
 unsafe{put(out,ProcessingC7{id:j.id,settlement:j.settlement,worker:j.worker.unwrap_or(0),recipe:r,state,priority:u32::from(j.priority),posted_day:j.posted_day,progress:j.progress,required:j.required,lease_until:j.lease_until,refusals:j.refusals,releases:j.releases,result_units:j.result_units,raw:j.raw,goods:j.goods})}
});
op!(originai_v7_goods(settlement:u64,out:*mut GoodsC7)|w|{
 let quantities=w.goods_stock_v6(settlement).ok_or(V3Error::Invalid)?;
 let(t,e,s)=w.storage_metrics_v6(settlement).ok_or(V3Error::Invalid)?;
 unsafe{put(out,GoodsC7{amounts:quantities,tool_uses:t,food_exposure:e,spoiled:s})}
});
op!(originai_v7_personal_goods(actor:u64,out:*mut GoodsC7)|w|{
 let amounts=w.personal_goods_v6(actor).ok_or(V3Error::Invalid)?;
 unsafe{put(out,GoodsC7{amounts,tool_uses:0,food_exposure:0,spoiled:0})}
});
op!(originai_v7_withdraw_good(actor:u64,settlement:u64,good:u32,amount:u32)|w|{w.withdraw_good_v6(actor,settlement,good_v6(good)?,amount)});
op!(originai_v7_deposit_good(actor:u64,settlement:u64,good:u32,amount:u32)|w|{w.deposit_good_v6(actor,settlement,good_v6(good)?,amount)});
op!(originai_v7_transfer_good(from:u64,to:u64,good:u32,amount:u32)|w|{w.transfer_good_v6(from,to,good_v6(good)?,amount)});
op!(originai_v7_economy_totals(out:*mut EconomyTotalsC7)|w|{
 let(p,s,c,u)=w.processing_totals_v6().ok_or(V3Error::Invalid)?;
 let(inputs,salvage,discard)=w.structural_totals_v6().ok_or(V3Error::Invalid)?;
 let(seed,failed,crop,water)=w.agriculture_totals_v6().ok_or(V3Error::Invalid)?;
 unsafe{put(out,EconomyTotalsC7{raw_processed:p,raw_spoiled:s,created:c,used:u,structural_inputs:inputs,structural_salvage:salvage,structural_discard:discard,sown_seeds:seed,failed_crops:failed,cultivated_food:crop,irrigation_water:water,potable_consumed:w.potable_consumed_v6()})}
});
op!(originai_v7_condition(settlement:u64,kind:u32,out:*mut ConditionC7)|w|{
 if w.settlement(settlement).is_none(){return Err(V3Error::Invalid);}
 let c=w.condition_v6(settlement,structure(kind)?).map_or_else(ConditionC7::default,|c|ConditionC7{present:1,durability:u32::from(c.durability),built_day:c.built_day,last_inspection:c.last_inspection,repairs:c.repairs,material:c.material});
 unsafe{put(out,c)}
});
op!(originai_v7_crop(settlement:u64,out:*mut CropC7)|w|{
 if w.settlement(settlement).is_none(){return Err(V3Error::Invalid);}
 let c=w.farm_plot_v6(settlement).map_or_else(CropC7::default,|c|CropC7{present:1,planted_day:c.planted_day,last_growth_day:c.last_growth_day,growth:u32::from(c.growth),moisture:u32::from(c.moisture),health:u32::from(c.health),fertility:u32::from(c.fertility),irrigated:c.irrigated,dry_days:u32::from(c.dry_days),ripe:u32::from(c.ripe()),yield_units:c.yield_units()});
 unsafe{put(out,c)}
});
op!(originai_v7_utilities(settlement:u64,out:*mut UtilityC7)|w|{
 let u=w.utilities_v6(settlement).ok_or(V3Error::Invalid)?;
 unsafe{put(out,UtilityC7{last_heat_day:u.last_heat_day,heat_jobs:u.heat_jobs,treatment_jobs:u.treatment_jobs})}
});

#[repr(C)]
pub struct BarterLegC7 {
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
fn barter_leg_out_c6(l: BarterLegV6) -> BarterLegC7 {
    let (kind, asset) = match l.asset {
        BarterAssetV6::Raw(r) => (0, r as u32),
        BarterAssetV6::Good(g) => (1, g as u32),
    };
    BarterLegC7 {
        kind,
        asset,
        amount: l.amount,
    }
}
#[repr(C)]
pub struct BarterC7 {
    pub id: u64,
    pub maker: u64,
    pub receiver: u64,
    pub offered: BarterLegC7,
    pub requested: BarterLegC7,
    pub posted_day: u32,
    pub expires_day: u32,
    pub resolved: u32,
    pub resolved_day: u32,
    pub status: u32,
}
op!(originai_v7_barter_count(out:*mut u32)|w|{unsafe{put(out,w.barter_offers_v6().count() as u32)}});
op!(originai_v7_offer_barter(maker:u64,receiver:u64,off_kind:u32,off_asset:u32,off_amount:u32,req_kind:u32,req_asset:u32,req_amount:u32,out:*mut u64)|w|{
    check(out)?;let offered=barter_leg_c6(off_kind,off_asset,off_amount)?;let requested=barter_leg_c6(req_kind,req_asset,req_amount)?;
    let id=w.offer_barter_v6(maker,receiver,offered,requested)?;unsafe{put(out,id)}
});
op!(originai_v7_cancel_barter(maker:u64,id:u64)|w|{w.cancel_barter_v6(maker,id)});
op!(originai_v7_barter(id:u64,out:*mut BarterC7)|w|{
    let o=w.barter_offer_v6(id).ok_or(V3Error::Invalid)?;
    let status=match o.status{
        BarterStatusV6::Pending=>1,BarterStatusV6::Accepted=>2,BarterStatusV6::MakerRefused=>3,
        BarterStatusV6::ReceiverRefused=>4,BarterStatusV6::Unavailable=>5,BarterStatusV6::Cancelled=>6,
        BarterStatusV6::Expired=>7,BarterStatusV6::Separated=>8,BarterStatusV6::ParticipantEnded=>9,
    };
    unsafe{put(out,BarterC7{id:o.id,maker:o.maker,receiver:o.receiver,offered:barter_leg_out_c6(o.offered),requested:barter_leg_out_c6(o.requested),posted_day:o.posted_day,expires_day:o.expires_day,resolved:u32::from(o.resolved_day.is_some()),resolved_day:o.resolved_day.unwrap_or(0),status})}
});

#[repr(C)]
#[derive(Default)]
pub struct CouncilC7 {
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
pub struct VoteC7 {
    pub voter: u64,
    pub candidate: u64,
    pub yes: u32,
}
#[repr(C)]
pub struct CouncilEventC7 {
    pub id: u64,
    pub settlement: u64,
    pub actor: u64,
    pub day: u32,
    pub kind: u32,
    pub amount: u32,
}
#[repr(C)]
pub struct CouncilEventsC7 {
    pub counts: [u64; 10],
    pub oldest: u64,
    pub newest: u64,
    pub retained: u32,
}
#[repr(C)]
#[derive(Default)]
pub struct PracticeC7 {
    pub origin_settlement: u64,
    pub learned_from: u64,
    pub level: u32,
    pub evidence_days: u32,
    pub transmissions: u32,
    pub last_present: u32,
    pub last_observed: u32,
}
#[repr(C)]
pub struct PersonCultureC7 {
    pub practices: [PracticeC7; 2],
}
#[repr(C)]
pub struct CommunityCultureC7 {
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
op!(originai_v7_form_council(actor:u64,settlement:u64)|w|{w.form_council_v7(actor,settlement)});
op!(originai_v7_propose_policy(actor:u64,settlement:u64,policy:u32)|w|{w.propose_policy_v7(actor,settlement,policy_c7(policy)?)});
op!(originai_v7_request_council_exit(actor:u64,settlement:u64,out:*mut u32)|w|{
    check(out)?;let accepted=w.request_council_exit_v7(actor,settlement)?;unsafe{put(out,u32::from(accepted))}
});
op!(originai_v7_council(settlement:u64,out:*mut CouncilC7)|w|{
    if w.settlement(settlement).is_none(){return Err(V3Error::Invalid);}
    let o=w.council_v7(settlement).map_or_else(CouncilC7::default,|c|CouncilC7{
        settlement:c.settlement,organizer:c.organizer,leader:c.leader.unwrap_or(0),formed_day:c.formed_day,members:c.members.len() as u32,opted_out:c.opted_out.len() as u32,term_ends:c.term_ends,next_election:c.next_election,
        election_present:u32::from(c.election.is_some()),election_closes:c.election.as_ref().map_or(0,|e|e.closes),candidates:c.election.as_ref().map_or(0,|e|e.candidates.len() as u32),election_votes:c.election.as_ref().map_or(0,|e|e.votes.len() as u32),
        last_election_day:c.last_election.as_ref().map_or(0,|e|e.day),last_electorate:c.last_election.as_ref().map_or(0,|e|e.electorate),last_winner:c.last_election.as_ref().and_then(|e|e.winner).unwrap_or(0),last_votes:c.last_election.as_ref().map_or(0,|e|e.votes.len() as u32),confidence:c.confidence_percent(),
        policy:c.policy as u32,policy_ballot_present:u32::from(c.policy_ballot.is_some()),proposed_policy:c.policy_ballot.as_ref().map_or(0,|b|b.policy as u32),policy_closes:c.policy_ballot.as_ref().map_or(0,|b|b.closes),policy_votes:c.policy_ballot.as_ref().map_or(0,|b|b.votes.len() as u32),
        last_policy_day:c.last_policy.as_ref().map_or(0,|r|r.day),last_policy_adopted:u32::from(c.last_policy.as_ref().is_some_and(|r|r.adopted)),adopted_policies:c.adopted_policies,rejected_policies:c.rejected_policies,present:1});
    unsafe{put(out,o)}
});
op!(originai_v7_council_member(settlement:u64,index:u32,out:*mut u64)|w|{
    let id=w.council_v7(settlement).and_then(|c|c.members.iter().nth(index as usize)).copied().ok_or(V3Error::Invalid)?;
    unsafe{put(out,id)}
});
op!(originai_v7_election_vote(settlement:u64,last:u32,index:u32,out:*mut VoteC7)|w|{
    let c=w.council_v7(settlement).ok_or(V3Error::Invalid)?;
    let votes=match last{0=>c.election.as_ref().map(|e|&e.votes),1=>c.last_election.as_ref().map(|e|&e.votes),_=>None}.ok_or(V3Error::Invalid)?;
    let (&voter,&candidate)=votes.iter().nth(index as usize).ok_or(V3Error::Invalid)?;
    unsafe{put(out,VoteC7{voter,candidate,yes:1})}
});
op!(originai_v7_policy_vote(settlement:u64,last:u32,index:u32,out:*mut VoteC7)|w|{
    let c=w.council_v7(settlement).ok_or(V3Error::Invalid)?;
    let votes=match last{0=>c.policy_ballot.as_ref().map(|e|&e.votes),1=>c.last_policy.as_ref().map(|e|&e.votes),_=>None}.ok_or(V3Error::Invalid)?;
    let (&voter,&yes)=votes.iter().nth(index as usize).ok_or(V3Error::Invalid)?;
    unsafe{put(out,VoteC7{voter,candidate:0,yes:u32::from(yes)})}
});
op!(originai_v7_council_events(out:*mut CouncilEventsC7)|w|{
    let mut events=w.council_events_v7();let first=events.next().map_or(0,|e|e.id);let mut newest=first;let mut retained=u32::from(first!=0);
    for e in events{newest=e.id;retained+=1;}
    let counts=w.council_event_counts_v7().ok_or(V3Error::Invalid)?;
    unsafe{put(out,CouncilEventsC7{counts,oldest:first,newest,retained})}
});
op!(originai_v7_council_event(id:u64,out:*mut CouncilEventC7)|w|{
    let e=w.council_events_v7().find(|e|e.id==id).ok_or(V3Error::Invalid)?;
    unsafe{put(out,CouncilEventC7{id:e.id,settlement:e.settlement,actor:e.actor,day:e.day,kind:e.kind as u32,amount:e.amount})}
});
op!(originai_v7_person_culture(actor:u64,out:*mut PersonCultureC7)|w|{
    if w.entity(actor).is_none(){return Err(V3Error::Invalid);}
    let practices=w.person_culture_v7(actor).map_or_else(||[PracticeC7::default(),PracticeC7::default()],|c|c.practices.map(|r|PracticeC7{origin_settlement:r.origin_settlement.unwrap_or(0),learned_from:r.learned_from.unwrap_or(0),level:u32::from(r.level),evidence_days:r.evidence_days,transmissions:r.transmissions,last_present:u32::from(r.last_observed.is_some()),last_observed:r.last_observed.unwrap_or(0)}));
    unsafe{put(out,PersonCultureC7{practices})}
});
op!(originai_v7_community_culture(settlement:u64,out:*mut CommunityCultureC7)|w|{
    let c=w.community_culture_v7(settlement).ok_or(V3Error::Invalid)?;
    unsafe{put(out,CommunityCultureC7{participation_days:c.participation_days,transmitted:c.transmitted,cross_community_exposures:c.cross_community_exposures})}
});

#[repr(C)]
pub struct TreatyC7 {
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
op!(originai_v7_treaty_count(out:*mut u32)|w|{unsafe{put(out,w.treaties_v7().count() as u32)}});
op!(originai_v7_propose_welcome_treaty(a:u64,b:u64,out:*mut u64)|w|{
    check(out)?;let id=w.propose_welcome_treaty_v7(a,b)?;unsafe{put(out,id)}
});
op!(originai_v7_treaty(id:u64,out:*mut TreatyC7)|w|{
    let t=w.treaty_v7(id).ok_or(V3Error::Invalid)?;
    let status=match t.status{TreatyStatusV7::Pending=>1,TreatyStatusV7::LeaderRefused=>2,TreatyStatusV7::Rejected=>3,TreatyStatusV7::Ratified=>4,TreatyStatusV7::Expired=>5,TreatyStatusV7::Dissolved=>6};
    unsafe{put(out,TreatyC7{id:t.id,settlements:t.settlements,leaders:t.leaders,contact_x:t.contact.x,contact_y:t.contact.y,posted_day:t.posted_day,closes_day:t.closes_day,status,
        resolved_present:u32::from(t.resolved_day.is_some()),resolved_day:t.resolved_day.unwrap_or(0),ratified_present:u32::from(t.ratified_day.is_some()),ratified_day:t.ratified_day.unwrap_or(0),ends_day:t.ends_day.unwrap_or(0),
        electorate:t.electorate,votes:t.votes.each_ref().map(|v|v.len() as u32),active:u32::from(w.active_treaty_v7(t.settlements[0],t.settlements[1],w.completed_day()))})}
});
op!(originai_v7_treaty_vote(id:u64,side:u32,index:u32,out:*mut VoteC7)|w|{
    let (&voter,&yes)=w.treaty_v7(id).and_then(|t|t.votes.get(side as usize)).and_then(|v|v.iter().nth(index as usize)).ok_or(V3Error::Invalid)?;
    unsafe{put(out,VoteC7{voter,candidate:0,yes:u32::from(yes)})}
});
