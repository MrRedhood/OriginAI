//! Version-10 opaque C ABI for actual human lifecycle and world progression.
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
    if w.spatial_version() != 10 {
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
pub struct HumanV10 {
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
pub struct RomanceV10 {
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
pub struct PregnancyRecordV10 {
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
fn pregnancy_record(p: Option<&PregnancyV5>) -> PregnancyRecordV10 {
    p.map_or_else(PregnancyRecordV10::default, |p| PregnancyRecordV10 {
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
pub struct FamilyEventC10 {
    pub id: u64,
    pub actor: u64,
    pub peer: u64,
    pub day: u32,
    pub kind: u32,
    pub amount: u32,
}
#[repr(C)]
pub struct FamilyEventSummaryV10 {
    pub counts: [u64; 12],
    pub oldest_id: u64,
    pub newest_id: u64,
    pub retained: u32,
}
#[repr(C)]
pub struct ConceptionSummaryV10 {
    pub attempts: u64,
    pub failed: u64,
    pub pregnancies: u64,
}
#[repr(C)]
pub struct ProgressV10 {
    pub core: ProgressV4,
    pub births: u32,
    pub family_events: u64,
}
#[repr(C)]
pub struct UpgradeReceiptV10 {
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
pub extern "C" fn originai_v10_version() -> u32 {
    10
}
/// # Safety
/// out fresh writable aligned caller handle storage, disjoint from all worlds.
#[no_mangle]
pub unsafe extern "C" fn originai_v10_create(
    seed: u64,
    mode: u32,
    count: u32,
    out: *mut *mut WorldV3,
) -> u32 {
    guarded(|| {
        check(out)?;
        let w = match mode {
            0 if count == 5 => WorldV3::canonical_v10(seed),
            1 => WorldV3::synthetic_region_v10(seed, count as usize)?,
            _ => return Err(V3Error::Invalid),
        };
        unsafe { put(out, Box::into_raw(Box::new(w))) }
    })
}
/// # Safety
/// Live exclusive v10 handle; never use after successful close.
#[no_mangle]
pub unsafe extern "C" fn originai_v10_close(handle: *mut WorldV3) -> u32 {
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
        /// Live exclusive v10 handle; caller-owned aligned disjoint pointer storage.
        #[no_mangle]pub unsafe extern "C" fn $name(handle:*mut WorldV3,$($arg:$t),*)->u32{
            guarded(||{let $w=unsafe{world(handle)?};$body})
        }
    }
}
op!(originai_v10_population(out:*mut PopulationV4)|w|{
    let mut tiers=[0;5];for e in w.entities().filter(|e|e.life()==Life::Alive){tiers[e.cognition_v4().ok_or(V3Error::BadSave)?.tier as usize]+=1;}
    unsafe{put(out,PopulationV4{next_entity_id:w.next_entity_id(),total_records:w.population_size() as u32,living_entities:w.get_living_entities() as u32,living_humans:w.get_living_humans(),completed_day:w.completed_day(),pending_days:w.pending_days(),game_over:u32::from(w.game_over()),tiers})}
});
op!(originai_v10_advance(days:u32,budget:u32,out:*mut ProgressV10)|w|{
    check(out)?;let old=w.aggregate_work_v4();let records=w.population_size();let events:u64=w.family_event_counts_v5().unwrap().iter().sum();
    let p=w.advance(days,budget)?;let total=w.aggregate_work_v4();let new_events:u64=w.family_event_counts_v5().unwrap().iter().sum();
    unsafe{put(out,ProgressV10{core:ProgressV4{completed_day:p.completed_day,actor_steps:p.actor_steps,work_used:p.work_used,pending_days:p.pending_days,
        in_progress_day:p.in_progress_day.unwrap_or(0),loaded_chunks:w.loaded_chunks() as u32,modified_chunks:w.modified_chunks() as u32,aggregate_work:(total-old) as u32,aggregate_total:total},
        births:(w.population_size()-records) as u32,family_events:new_events-events})}
});
op!(originai_v10_entity(id:u64,out:*mut EntityV3)|w|{
    let e=w.entity(id).ok_or(V3Error::Invalid)?;let(k,d)=match e.species(){SpeciesId::Human=>(1,0),SpeciesId::SyntheticOther(n)=>(2,n)};let p=e.position();let dest=e.destination().unwrap_or(Position::ORIGIN);
    unsafe{put(out,EntityV3{id,species_kind:k,species_detail:d,life:life(e.life()),age_years:e.age_years(),x:p.x,y:p.y,has_destination:u32::from(e.destination().is_some()),destination_x:dest.x,destination_y:dest.y,
        health:u32::from(e.health()),fatigue:u32::from(e.fatigue()),lod:e.cognition_v4().ok_or(V3Error::BadSave)?.tier as u32,skill:u32::from(e.mind().skill()),name_len:e.name().len() as u32,inventory:RES.map(|r|e.inventory(r)),name_utf8:named(e.name())?})}
});
op!(originai_v10_human(id:u64,out:*mut HumanV10)|w|{
    let e=w.entity(id).ok_or(V3Error::Invalid)?;let p=w.human_profile_v5(id).ok_or(V3Error::Invalid)?;
    let mut guardians=[0;2];for(i,&g)in p.guardians.iter().enumerate(){guardians[i]=g;}
    unsafe{put(out,HumanV10{id,parents:p.parents.unwrap_or([0;2]),guardians,age:e.age_years(),
        stage:match life_stage_v5(e.age_years()){LifeStageV5::Infant=>1,LifeStageV5::YoungChild=>2,LifeStageV5::Child=>3,LifeStageV5::Adolescent=>4,LifeStageV5::Adult=>5,LifeStageV5::Elder=>6},
        role:match p.role{HumanRole::Gestational=>1,HumanRole::Donor=>2,HumanRole::Unspecified=>3},
        romantic_drive:u32::from(p.romantic_drive),parenthood_drive:u32::from(p.parenthood_drive),relationship_count:p.romance.len() as u32,birth_present:u32::from(p.birth_day.is_some()),birth_day:p.birth_day.unwrap_or(0),guardian_count:p.guardians.len() as u32,former_guardian_count:p.former_guardians.len() as u32})}
});
op!(originai_v10_romance(id:u64,index:u32,out:*mut RomanceV10)|w|{
    let r=w.human_profile_v5(id).and_then(|p|p.romance.get(index as usize)).ok_or(V3Error::Invalid)?;
    unsafe{put(out,RomanceV10{peer:r.peer,meetings:u32::from(r.meetings),attraction:u32::from(r.attraction),affection:u32::from(r.affection),trust:u32::from(r.trust),first_contact:r.first_contact,last_contact:r.last_contact,
        choice:match r.choice{RomanceChoice::Undecided=>0,RomanceChoice::Interested=>1,RomanceChoice::Love=>2,RomanceChoice::Declined=>3,RomanceChoice::Withdrawn=>4},choice_day:r.choice_day,
        parenthood:match r.parenthood{ParenthoodChoice::Undecided=>0,ParenthoodChoice::Willing=>1,ParenthoodChoice::Declined=>2,ParenthoodChoice::Postponed=>3},parenthood_day:r.parenthood_day,mutual:u32::from(w.mutually_in_love_v5(id,r.peer)),commitment:match r.commitment{CommitmentChoice::Undecided=>0,CommitmentChoice::Willing=>1,CommitmentChoice::Declined=>2,CommitmentChoice::Withdrawn=>3},commitment_day:r.commitment_day,mutual_commitment:u32::from(w.mutually_committed_v5(id,r.peer))})}
});
op!(originai_v10_parenthood_gate(a:u64,b:u64,out:*mut u32)|w|{
    if a==b||w.entity(a).is_none()||w.entity(b).is_none(){return Err(V3Error::Invalid);}
    let result=match w.parenthood_gate_v5(a,b){ParenthoodGateV5::Eligible=>1,ParenthoodGateV5::NotHuman=>2,ParenthoodGateV5::NotAdult=>3,ParenthoodGateV5::NotLiving=>4,
        ParenthoodGateV5::CloseKin=>5,ParenthoodGateV5::NotMutualLove=>6,ParenthoodGateV5::NotSharedIntent=>7,ParenthoodGateV5::IncompatibleBiology=>8,ParenthoodGateV5::HealthOrNeeds=>9,ParenthoodGateV5::NotCoLocated=>10,ParenthoodGateV5::StaleIntent=>11,ParenthoodGateV5::RecentCoercion=>12};
    unsafe{put(out,result)}
});
op!(originai_v10_offer_guardianship(adult:u64,child:u64,out:*mut u32)|w|{
    check(out)?;let r=w.offer_guardianship_v5(adult,child)?;
    unsafe{put(out,match r{GuardianReplyV5::Accepted=>1,GuardianReplyV5::RefusedCapacity=>2,GuardianReplyV5::RefusedAdult=>3,GuardianReplyV5::RefusedChild=>4,GuardianReplyV5::RefusedHealth=>5})}
});
op!(originai_v10_refuse_coercion(a:u64,b:u64)|w|{w.refuse_coercion_v5(a,b)});
op!(originai_v10_conceptions(out:*mut ConceptionSummaryV10)|w|{
    let(attempts,failed,pregnancies)=w.conception_counts_v5().ok_or(V3Error::Invalid)?;
    unsafe{put(out,ConceptionSummaryV10{attempts,failed,pregnancies})}
});
op!(originai_v10_pregnancy(id:u64,out:*mut PregnancyRecordV10)|w|{
    let p=w.pregnancy_v5(id).ok_or(V3Error::Invalid)?;unsafe{put(out,pregnancy_record(Some(p)))}
});
op!(originai_v10_active_pregnancy(actor:u64,out:*mut PregnancyRecordV10)|w|{
    if w.human_profile_v5(actor).is_none(){return Err(V3Error::Invalid);}
    unsafe{put(out,pregnancy_record(w.active_pregnancy_v5(actor)))}
});
op!(originai_v10_family_events(out:*mut FamilyEventSummaryV10)|w|{
    let counts=w.family_event_counts_v5().ok_or(V3Error::Invalid)?;
    let mut oldest=0;let mut newest=0;let mut retained=0;
    for e in w.family_events_v5(){if retained==0{oldest=e.id;}newest=e.id;retained+=1;}
    unsafe{put(out,FamilyEventSummaryV10{counts,oldest_id:oldest,newest_id:newest,retained})}
});
op!(originai_v10_family_event(id:u64,out:*mut FamilyEventC10)|w|{
    let e=w.family_events_v5().find(|e|e.id==id).ok_or(V3Error::Invalid)?;
    unsafe{put(out,FamilyEventC10{id:e.id,actor:e.actor,peer:e.peer,day:e.day,kind:u32::from(e.kind as u8)+1,amount:e.amount})}
});
op!(originai_v10_interest(enabled:u32,x:i32,y:i32,detailed:u32,local:u32,settlement:u32,regional:u32)|w|{
    if enabled>1{return Err(V3Error::Invalid);}w.configure_interest_v4(InterestV4{focus:(enabled==1).then_some(Position{x,y}),detailed,local,settlement,regional})
});
op!(originai_v10_gather(actor:u64,r:u32,amount:u32)|w|{w.gather(actor,resource(r)?,amount)});
op!(originai_v10_transfer(from:u64,to:u64,r:u32,amount:u32)|w|{w.transfer(from,to,resource(r)?,amount)});
op!(originai_v10_deposit(actor:u64,settlement:u64,r:u32,amount:u32)|w|{w.deposit(actor,settlement,resource(r)?,amount)});
op!(originai_v10_withdraw(actor:u64,settlement:u64,r:u32,amount:u32)|w|{w.withdraw(actor,settlement,resource(r)?,amount)});
op!(originai_v10_build(actor:u64,settlement:u64,kind:u32)|w|{w.propose_structure(actor,settlement,structure(kind)?)});
op!(originai_v10_cancel_build(actor:u64,settlement:u64)|w|{w.cancel_structure(actor,settlement)});
op!(originai_v10_spawn_synthetic(kind:u32,detail:u32,age:u32,x:i32,y:i32,out:*mut u64)|w|{
    check(out)?;let id=w.spawn_synthetic(species(kind,detail)?,age,Position{x,y})?;unsafe{put(out,id)}
});
op!(originai_v10_retire_synthetic(id:u64)|w|{w.retire_synthetic(id)});
op!(originai_v10_establish(actor:u64,name:*const u8,len:u32,out:*mut u64)|w|{
    check(name)?;check(out)?;if len==0||len>80{return Err(V3Error::Invalid);}
    let name=std::str::from_utf8(unsafe{std::slice::from_raw_parts(name,len as usize)}).map_err(|_|V3Error::Invalid)?;
    let id=w.establish_settlement(actor,name)?;unsafe{put(out,id)}
});
op!(originai_v10_invite(settlement:u64,actor:u64,out:*mut u32)|w|{
    check(out)?;let accepted=w.invite_member(settlement,actor)?;unsafe{put(out,u32::from(accepted))}
});
op!(originai_v10_leave(actor:u64)|w|{w.leave_settlement(actor)});
op!(originai_v10_offer_travel(actor:u64,x:i32,y:i32,out:*mut u32)|w|{
    check(out)?;let r=w.offer_destination(actor,Position{x,y})?;unsafe{put(out,match r{TravelReply::Accepted=>1,TravelReply::RefusedHealth=>2,TravelReply::RefusedScarcity=>3,TravelReply::RefusedWeather=>4,TravelReply::RefusedPreference=>5,TravelReply::RefusedNoRoute=>6})}
});
op!(originai_v10_offer_migration(actor:u64,destination:u64,out:*mut u32)|w|{
    check(out)?;let r=w.offer_migration_v4(actor,destination)?;unsafe{put(out,match r{MigrationReply::Accepted=>1,MigrationReply::RefusedHealth=>2,MigrationReply::RefusedPreference=>3,MigrationReply::RefusedNoRoute=>4,MigrationReply::RefusedExisting=>5})}
});
op!(originai_v10_post_supply(actor:u64,settlement:u64,r:u32,amount:u32,priority:u32,out:*mut u64)|w|{
    check(out)?;let id=w.post_supply_v4(actor,settlement,resource(r)?,amount,u8::try_from(priority).map_err(|_|V3Error::Invalid)?)?;unsafe{put(out,id)}
});
op!(originai_v10_cancel_supply(actor:u64,task:u64)|w|{w.cancel_supply_v4(actor,task)});
op!(originai_v10_abandon_task(actor:u64)|w|{w.abandon_task_v4(actor)});
op!(originai_v10_chunk(x:i32,y:i32,out:*mut ChunkV3)|w|{
    check(out)?;let c=w.query_chunk(ChunkCoord{x,y})?;unsafe{put(out,ChunkV3{x,y,terrain:terrain(c.terrain),travel_cost:c.terrain.travel_cost().map_or(0,u32::from),capacity:c.capacity,available:c.available})}
});
op!(originai_v10_settlement(id:u64,out:*mut SettlementV3)|w|{
    let s=w.settlement(id).ok_or(V3Error::Invalid)?;let p=s.position();let(kind,work,required)=s.project().map_or((0,0,0),|p|(match p.kind(){StructureKind::BasicShelter=>1,StructureKind::BasicStorage=>2},p.completed_work(),p.required_work()));
    unsafe{put(out,SettlementV3{id,x:p.x,y:p.y,member_count:s.members().count() as u32,capacity:s.capacity(),shelter:u32::from(s.has_shelter()),storage:u32::from(s.has_storage()),project_kind:kind,project_work:work,project_required:required,name_len:s.name().len() as u32,stock:RES.map(|r|s.stock(r)),name_utf8:named(s.name())?})}
});
op!(originai_v10_execution(out:*mut ExecutionV4)|w|{
    unsafe{put(out,ExecutionV4{workers:1,parallel_supported:0,route_cache_entries:w.route_cache_size() as u32,route_cache_limit:128,loaded_chunks:w.loaded_chunks() as u32,chunk_cache_limit:MAX_CACHED_CHUNKS as u32})}
});
op!(originai_v10_set_workers(count:u32)|_w|{if count==1{Ok(())}else{Err(V3Error::Invalid)}});
op!(originai_v10_clear_caches() | w | {
    w.clear_route_cache();
    w.unload_cached_chunks();
    Ok(())
});
op!(originai_v10_hash(out:*mut u8)|w|{
    check(out)?;let h=hash_bytes(&w.hash()?)?;unsafe{ptr::copy_nonoverlapping(h.as_ptr(),out,64);}Ok(())
});
op!(originai_v10_save(format:u32,buffer:*mut u8,capacity:u32,out_len:*mut u32)|w|{
    check(out_len)?;if buffer.is_null()&&capacity!=0{return Err(V3Error::Invalid);}
    let bytes=match format{0=>w.to_compact_v10()?,1=>w.to_json()?,_=>return Err(V3Error::Invalid)};
    unsafe{put(out_len,bytes.len() as u32)?;}if buffer.is_null(){return Ok(());}
    if (capacity as usize)<bytes.len(){return Err(V3Error::Capacity);}
    unsafe{ptr::copy_nonoverlapping(bytes.as_ptr(),buffer,bytes.len());}Ok(())
});
/// # Safety
/// bytes readable len, out fresh aligned disjoint caller storage.
#[no_mangle]
pub unsafe extern "C" fn originai_v10_load(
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
        let w = if b.starts_with(&COMPACT_MAGIC_V10) {
            WorldV3::from_compact_v10(b)?
        } else {
            WorldV3::from_json(b)?
        };
        if w.spatial_version() != 10 {
            return Err(V3Error::BadSave);
        }
        unsafe { put(out, Box::into_raw(Box::new(w))) }
    })
}
/// # Safety
/// bytes readable; out/receipt fresh writable aligned disjoint.
#[no_mangle]
pub unsafe extern "C" fn originai_v10_migrate(
    bytes: *const u8,
    len: u32,
    out: *mut *mut WorldV3,
    receipt: *mut UpgradeReceiptV10,
) -> u32 {
    match catch_unwind(AssertUnwindSafe(|| -> Result<u32, V3Error> {
        check(bytes)?;
        check(out)?;
        check(receipt)?;
        if len == 0 || len as usize > MAX_SAVE_BYTES {
            return Err(V3Error::Capacity);
        }
        let b = unsafe { std::slice::from_raw_parts(bytes, len as usize) };
        let (w, r) = match migrate_to_v10(b) {
            Ok(x) => x,
            Err(MigrationV10Error::BadSave) => return Ok(BAD_SAVE),
            Err(MigrationV10Error::Capacity) => return Ok(CAPACITY),
            Err(MigrationV10Error::NonSpatialHistory) => return Ok(9),
            Err(MigrationV10Error::UnsafeBoundary) => return Ok(10),
            Err(MigrationV10Error::AlreadyModern) => return Ok(11),
            Err(MigrationV10Error::NotCanonical) => return Ok(12),
        };
        let old = hash_bytes(&r.source_hash)?;
        let new = hash_bytes(&r.spatial_hash)?;
        unsafe {
            put(
                receipt,
                UpgradeReceiptV10 {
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
pub struct HumanGenomeC10 {
    pub appearance_seed: u64,
    pub physical: [u32; 8],
    pub temperament: [u32; 5],
    pub founder_lineage_mask: u32,
}
op!(originai_v10_genome(id:u64,out:*mut HumanGenomeC10)|w|{
    let g=w.genome_v5(id).ok_or(V3Error::Invalid)?;
    unsafe{put(out,HumanGenomeC10{appearance_seed:g.appearance_seed,physical:g.physical.map(u32::from),temperament:g.temperament.map(u32::from),founder_lineage_mask:u32::from(g.founder_lineage_mask)})}
});
op!(originai_v10_bottleneck_unresolved(out:*mut u32)|w|{
    unsafe{put(out,u32::from(w.founder_bottleneck_unresolved_v5().ok_or(V3Error::Invalid)?))}
});
op!(originai_v10_former_guardian(actor:u64,index:u32,out:*mut u64)|w|{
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
pub struct RecipeC10 {
    pub raw: [u32; 6],
    pub input: [u32; GOODS_COUNT],
    pub output: [u32; GOODS_COUNT],
    pub labor: u32,
    pub skill: u32,
    pub needs_tool: u32,
    pub special: u32,
}
#[repr(C)]
pub struct ProcessingC10 {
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
pub struct GoodsC10 {
    pub amounts: [u32; GOODS_COUNT],
    pub tool_uses: u32,
    pub food_exposure: u32,
    pub spoiled: u64,
}
#[repr(C)]
pub struct EconomyTotalsC10 {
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
pub struct ConditionC10 {
    pub present: u32,
    pub durability: u32,
    pub built_day: u32,
    pub last_inspection: u32,
    pub repairs: u32,
    pub material: [u32; 6],
}
#[repr(C)]
#[derive(Default)]
pub struct CropC10 {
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
pub struct UtilityC10 {
    pub last_heat_day: u32,
    pub heat_jobs: u32,
    pub treatment_jobs: u32,
}
op!(originai_v10_recipe(id:u32,out:*mut RecipeC10)|_w|{
 let r=recipe_v6(id)?;
 unsafe{put(out,RecipeC10{raw:r.raw(),input:r.inputs(),output:r.outputs(),labor:r.labor(),skill:u32::from(r.skill()),needs_tool:u32::from(r.needs_tool()),special:u32::from(r.structural_job()||r.farm_job())})}
});
op!(originai_v10_processing_count(out:*mut u32)|w|{unsafe{put(out,w.processing_jobs_v6().count() as u32)}});
op!(originai_v10_offer_processing(actor:u64,settlement:u64,recipe:u32,priority:u32,out:*mut u64)|w|{
 check(out)?;let priority=u8::try_from(priority).map_err(|_|V3Error::Invalid)?;
 let id=w.offer_processing_v6(actor,settlement,recipe_v6(recipe)?,priority)?;unsafe{put(out,id)}
});
op!(originai_v10_cancel_processing(actor:u64,id:u64)|w|{w.cancel_processing_v6(actor,id)});
op!(originai_v10_processing(id:u64,out:*mut ProcessingC10)|w|{
 let j=w.processing_job_v6(id).ok_or(V3Error::Invalid)?;
 let r=RECIPES_V6.iter().position(|r|*r==j.recipe).ok_or(V3Error::BadSave)? as u32;
 let state=match j.state{ProcessingStateV6::Open=>1,ProcessingStateV6::Completed=>2,ProcessingStateV6::Cancelled=>3};
 unsafe{put(out,ProcessingC10{id:j.id,settlement:j.settlement,worker:j.worker.unwrap_or(0),recipe:r,state,priority:u32::from(j.priority),posted_day:j.posted_day,progress:j.progress,required:j.required,lease_until:j.lease_until,refusals:j.refusals,releases:j.releases,result_units:j.result_units,raw:j.raw,goods:j.goods})}
});
op!(originai_v10_goods(settlement:u64,out:*mut GoodsC10)|w|{
 let quantities=w.goods_stock_v6(settlement).ok_or(V3Error::Invalid)?;
 let(t,e,s)=w.storage_metrics_v6(settlement).ok_or(V3Error::Invalid)?;
 unsafe{put(out,GoodsC10{amounts:quantities,tool_uses:t,food_exposure:e,spoiled:s})}
});
op!(originai_v10_personal_goods(actor:u64,out:*mut GoodsC10)|w|{
 let amounts=w.personal_goods_v6(actor).ok_or(V3Error::Invalid)?;
 unsafe{put(out,GoodsC10{amounts,tool_uses:0,food_exposure:0,spoiled:0})}
});
op!(originai_v10_withdraw_good(actor:u64,settlement:u64,good:u32,amount:u32)|w|{w.withdraw_good_v6(actor,settlement,good_v6(good)?,amount)});
op!(originai_v10_deposit_good(actor:u64,settlement:u64,good:u32,amount:u32)|w|{w.deposit_good_v6(actor,settlement,good_v6(good)?,amount)});
op!(originai_v10_transfer_good(from:u64,to:u64,good:u32,amount:u32)|w|{w.transfer_good_v6(from,to,good_v6(good)?,amount)});
op!(originai_v10_economy_totals(out:*mut EconomyTotalsC10)|w|{
 let(p,s,c,u)=w.processing_totals_v6().ok_or(V3Error::Invalid)?;
 let(inputs,salvage,discard)=w.structural_totals_v6().ok_or(V3Error::Invalid)?;
 let(seed,failed,crop,water)=w.agriculture_totals_v6().ok_or(V3Error::Invalid)?;
 unsafe{put(out,EconomyTotalsC10{raw_processed:p,raw_spoiled:s,created:c,used:u,structural_inputs:inputs,structural_salvage:salvage,structural_discard:discard,sown_seeds:seed,failed_crops:failed,cultivated_food:crop,irrigation_water:water,potable_consumed:w.potable_consumed_v6()})}
});
op!(originai_v10_condition(settlement:u64,kind:u32,out:*mut ConditionC10)|w|{
 if w.settlement(settlement).is_none(){return Err(V3Error::Invalid);}
 let c=w.condition_v6(settlement,structure(kind)?).map_or_else(ConditionC10::default,|c|ConditionC10{present:1,durability:u32::from(c.durability),built_day:c.built_day,last_inspection:c.last_inspection,repairs:c.repairs,material:c.material});
 unsafe{put(out,c)}
});
op!(originai_v10_crop(settlement:u64,out:*mut CropC10)|w|{
 if w.settlement(settlement).is_none(){return Err(V3Error::Invalid);}
 let c=w.farm_plot_v6(settlement).map_or_else(CropC10::default,|c|CropC10{present:1,planted_day:c.planted_day,last_growth_day:c.last_growth_day,growth:u32::from(c.growth),moisture:u32::from(c.moisture),health:u32::from(c.health),fertility:u32::from(c.fertility),irrigated:c.irrigated,dry_days:u32::from(c.dry_days),ripe:u32::from(c.ripe()),yield_units:c.yield_units()});
 unsafe{put(out,c)}
});
op!(originai_v10_utilities(settlement:u64,out:*mut UtilityC10)|w|{
 let u=w.utilities_v6(settlement).ok_or(V3Error::Invalid)?;
 unsafe{put(out,UtilityC10{last_heat_day:u.last_heat_day,heat_jobs:u.heat_jobs,treatment_jobs:u.treatment_jobs})}
});

#[repr(C)]
pub struct BarterLegC10 {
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
fn barter_leg_out_c6(l: BarterLegV6) -> BarterLegC10 {
    let (kind, asset) = match l.asset {
        BarterAssetV6::Raw(r) => (0, r as u32),
        BarterAssetV6::Good(g) => (1, g as u32),
    };
    BarterLegC10 {
        kind,
        asset,
        amount: l.amount,
    }
}
#[repr(C)]
pub struct BarterC10 {
    pub id: u64,
    pub maker: u64,
    pub receiver: u64,
    pub offered: BarterLegC10,
    pub requested: BarterLegC10,
    pub posted_day: u32,
    pub expires_day: u32,
    pub resolved: u32,
    pub resolved_day: u32,
    pub status: u32,
}
op!(originai_v10_barter_count(out:*mut u32)|w|{unsafe{put(out,w.barter_offers_v6().count() as u32)}});
op!(originai_v10_offer_barter(maker:u64,receiver:u64,off_kind:u32,off_asset:u32,off_amount:u32,req_kind:u32,req_asset:u32,req_amount:u32,out:*mut u64)|w|{
    check(out)?;let offered=barter_leg_c6(off_kind,off_asset,off_amount)?;let requested=barter_leg_c6(req_kind,req_asset,req_amount)?;
    let id=w.offer_barter_v6(maker,receiver,offered,requested)?;unsafe{put(out,id)}
});
op!(originai_v10_cancel_barter(maker:u64,id:u64)|w|{w.cancel_barter_v6(maker,id)});
op!(originai_v10_barter(id:u64,out:*mut BarterC10)|w|{
    let o=w.barter_offer_v6(id).ok_or(V3Error::Invalid)?;
    let status=match o.status{
        BarterStatusV6::Pending=>1,BarterStatusV6::Accepted=>2,BarterStatusV6::MakerRefused=>3,
        BarterStatusV6::ReceiverRefused=>4,BarterStatusV6::Unavailable=>5,BarterStatusV6::Cancelled=>6,
        BarterStatusV6::Expired=>7,BarterStatusV6::Separated=>8,BarterStatusV6::ParticipantEnded=>9,
    };
    unsafe{put(out,BarterC10{id:o.id,maker:o.maker,receiver:o.receiver,offered:barter_leg_out_c6(o.offered),requested:barter_leg_out_c6(o.requested),posted_day:o.posted_day,expires_day:o.expires_day,resolved:u32::from(o.resolved_day.is_some()),resolved_day:o.resolved_day.unwrap_or(0),status})}
});

#[repr(C)]
#[derive(Default)]
pub struct CouncilC10 {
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
pub struct VoteC10 {
    pub voter: u64,
    pub candidate: u64,
    pub yes: u32,
}
#[repr(C)]
pub struct CouncilEventC10 {
    pub id: u64,
    pub settlement: u64,
    pub actor: u64,
    pub day: u32,
    pub kind: u32,
    pub amount: u32,
}
#[repr(C)]
pub struct CouncilEventsC10 {
    pub counts: [u64; 10],
    pub oldest: u64,
    pub newest: u64,
    pub retained: u32,
}
#[repr(C)]
#[derive(Default)]
pub struct PracticeC10 {
    pub origin_settlement: u64,
    pub learned_from: u64,
    pub level: u32,
    pub evidence_days: u32,
    pub transmissions: u32,
    pub last_present: u32,
    pub last_observed: u32,
}
#[repr(C)]
pub struct PersonCultureC10 {
    pub practices: [PracticeC10; 2],
}
#[repr(C)]
pub struct CommunityCultureC10 {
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
op!(originai_v10_form_council(actor:u64,settlement:u64)|w|{w.form_council_v7(actor,settlement)});
op!(originai_v10_propose_policy(actor:u64,settlement:u64,policy:u32)|w|{w.propose_policy_v7(actor,settlement,policy_c7(policy)?)});
op!(originai_v10_request_council_exit(actor:u64,settlement:u64,out:*mut u32)|w|{
    check(out)?;let accepted=w.request_council_exit_v7(actor,settlement)?;unsafe{put(out,u32::from(accepted))}
});
op!(originai_v10_council(settlement:u64,out:*mut CouncilC10)|w|{
    if w.settlement(settlement).is_none(){return Err(V3Error::Invalid);}
    let o=w.council_v7(settlement).map_or_else(CouncilC10::default,|c|CouncilC10{
        settlement:c.settlement,organizer:c.organizer,leader:c.leader.unwrap_or(0),formed_day:c.formed_day,members:c.members.len() as u32,opted_out:c.opted_out.len() as u32,term_ends:c.term_ends,next_election:c.next_election,
        election_present:u32::from(c.election.is_some()),election_closes:c.election.as_ref().map_or(0,|e|e.closes),candidates:c.election.as_ref().map_or(0,|e|e.candidates.len() as u32),election_votes:c.election.as_ref().map_or(0,|e|e.votes.len() as u32),
        last_election_day:c.last_election.as_ref().map_or(0,|e|e.day),last_electorate:c.last_election.as_ref().map_or(0,|e|e.electorate),last_winner:c.last_election.as_ref().and_then(|e|e.winner).unwrap_or(0),last_votes:c.last_election.as_ref().map_or(0,|e|e.votes.len() as u32),confidence:c.confidence_percent(),
        policy:c.policy as u32,policy_ballot_present:u32::from(c.policy_ballot.is_some()),proposed_policy:c.policy_ballot.as_ref().map_or(0,|b|b.policy as u32),policy_closes:c.policy_ballot.as_ref().map_or(0,|b|b.closes),policy_votes:c.policy_ballot.as_ref().map_or(0,|b|b.votes.len() as u32),
        last_policy_day:c.last_policy.as_ref().map_or(0,|r|r.day),last_policy_adopted:u32::from(c.last_policy.as_ref().is_some_and(|r|r.adopted)),adopted_policies:c.adopted_policies,rejected_policies:c.rejected_policies,present:1});
    unsafe{put(out,o)}
});
op!(originai_v10_council_member(settlement:u64,index:u32,out:*mut u64)|w|{
    let id=w.council_v7(settlement).and_then(|c|c.members.iter().nth(index as usize)).copied().ok_or(V3Error::Invalid)?;
    unsafe{put(out,id)}
});
op!(originai_v10_election_vote(settlement:u64,last:u32,index:u32,out:*mut VoteC10)|w|{
    let c=w.council_v7(settlement).ok_or(V3Error::Invalid)?;
    let votes=match last{0=>c.election.as_ref().map(|e|&e.votes),1=>c.last_election.as_ref().map(|e|&e.votes),_=>None}.ok_or(V3Error::Invalid)?;
    let (&voter,&candidate)=votes.iter().nth(index as usize).ok_or(V3Error::Invalid)?;
    unsafe{put(out,VoteC10{voter,candidate,yes:1})}
});
op!(originai_v10_policy_vote(settlement:u64,last:u32,index:u32,out:*mut VoteC10)|w|{
    let c=w.council_v7(settlement).ok_or(V3Error::Invalid)?;
    let votes=match last{0=>c.policy_ballot.as_ref().map(|e|&e.votes),1=>c.last_policy.as_ref().map(|e|&e.votes),_=>None}.ok_or(V3Error::Invalid)?;
    let (&voter,&yes)=votes.iter().nth(index as usize).ok_or(V3Error::Invalid)?;
    unsafe{put(out,VoteC10{voter,candidate:0,yes:u32::from(yes)})}
});
op!(originai_v10_council_events(out:*mut CouncilEventsC10)|w|{
    let mut events=w.council_events_v7();let first=events.next().map_or(0,|e|e.id);let mut newest=first;let mut retained=u32::from(first!=0);
    for e in events{newest=e.id;retained+=1;}
    let counts=w.council_event_counts_v7().ok_or(V3Error::Invalid)?;
    unsafe{put(out,CouncilEventsC10{counts,oldest:first,newest,retained})}
});
op!(originai_v10_council_event(id:u64,out:*mut CouncilEventC10)|w|{
    let e=w.council_events_v7().find(|e|e.id==id).ok_or(V3Error::Invalid)?;
    unsafe{put(out,CouncilEventC10{id:e.id,settlement:e.settlement,actor:e.actor,day:e.day,kind:e.kind as u32,amount:e.amount})}
});
op!(originai_v10_person_culture(actor:u64,out:*mut PersonCultureC10)|w|{
    if w.entity(actor).is_none(){return Err(V3Error::Invalid);}
    let practices=w.person_culture_v7(actor).map_or_else(||[PracticeC10::default(),PracticeC10::default()],|c|c.practices.map(|r|PracticeC10{origin_settlement:r.origin_settlement.unwrap_or(0),learned_from:r.learned_from.unwrap_or(0),level:u32::from(r.level),evidence_days:r.evidence_days,transmissions:r.transmissions,last_present:u32::from(r.last_observed.is_some()),last_observed:r.last_observed.unwrap_or(0)}));
    unsafe{put(out,PersonCultureC10{practices})}
});
op!(originai_v10_community_culture(settlement:u64,out:*mut CommunityCultureC10)|w|{
    let c=w.community_culture_v7(settlement).ok_or(V3Error::Invalid)?;
    unsafe{put(out,CommunityCultureC10{participation_days:c.participation_days,transmitted:c.transmitted,cross_community_exposures:c.cross_community_exposures})}
});

#[repr(C)]
pub struct TreatyC10 {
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
op!(originai_v10_treaty_count(out:*mut u32)|w|{unsafe{put(out,w.treaties_v7().count() as u32)}});
op!(originai_v10_propose_welcome_treaty(a:u64,b:u64,out:*mut u64)|w|{
    check(out)?;let id=w.propose_welcome_treaty_v7(a,b)?;unsafe{put(out,id)}
});
op!(originai_v10_treaty(id:u64,out:*mut TreatyC10)|w|{
    let t=w.treaty_v7(id).ok_or(V3Error::Invalid)?;
    let status=match t.status{TreatyStatusV7::Pending=>1,TreatyStatusV7::LeaderRefused=>2,TreatyStatusV7::Rejected=>3,TreatyStatusV7::Ratified=>4,TreatyStatusV7::Expired=>5,TreatyStatusV7::Dissolved=>6};
    unsafe{put(out,TreatyC10{id:t.id,settlements:t.settlements,leaders:t.leaders,contact_x:t.contact.x,contact_y:t.contact.y,posted_day:t.posted_day,closes_day:t.closes_day,status,
        resolved_present:u32::from(t.resolved_day.is_some()),resolved_day:t.resolved_day.unwrap_or(0),ratified_present:u32::from(t.ratified_day.is_some()),ratified_day:t.ratified_day.unwrap_or(0),ends_day:t.ends_day.unwrap_or(0),
        electorate:t.electorate,votes:t.votes.each_ref().map(|v|v.len() as u32),active:u32::from(w.active_treaty_v7(t.settlements[0],t.settlements[1],w.completed_day()))})}
});
op!(originai_v10_treaty_vote(id:u64,side:u32,index:u32,out:*mut VoteC10)|w|{
    let (&voter,&yes)=w.treaty_v7(id).and_then(|t|t.votes.get(side as usize)).and_then(|v|v.iter().nth(index as usize)).ok_or(V3Error::Invalid)?;
    unsafe{put(out,VoteC10{voter,candidate:0,yes:u32::from(yes)})}
});

#[repr(C)]
#[derive(Default)]
pub struct ObservationC10 {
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
fn observation_c8(o: Option<&SurveyObservationV8>) -> ObservationC10 {
    o.map_or_else(ObservationC10::default, |o| ObservationC10 {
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
pub struct ExpeditionC10 {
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
    pub observation: ObservationC10,
}
#[repr(C)]
pub struct ResearchC10 {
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
pub struct SurveyTechnologyC10 {
    pub research: u64,
    pub learned_day: u32,
    pub survey_days: u32,
    pub present: u32,
}
op!(originai_v10_expedition_count(out:*mut u32)|w|{unsafe{put(out,w.expeditions_v8().count() as u32)}});
op!(originai_v10_offer_expedition(actor:u64,x:i32,y:i32,r:u32,out:*mut u64)|w|{
    check(out)?;let id=w.offer_expedition_v8(actor,Position{x,y},resource(r)?)?;unsafe{put(out,id)}
});
op!(originai_v10_cancel_expedition(actor:u64)|w|{w.cancel_expedition_v8(actor)});
op!(originai_v10_expedition(id:u64,out:*mut ExpeditionC10)|w|{
    let e=w.expedition_v8(id).ok_or(V3Error::Invalid)?;
    let status=match e.status{ExpeditionStatusV8::Refused=>1,ExpeditionStatusV8::Outbound=>2,ExpeditionStatusV8::Surveying=>3,ExpeditionStatusV8::Returning=>4,
        ExpeditionStatusV8::Completed=>5,ExpeditionStatusV8::Abandoned=>6,ExpeditionStatusV8::ParticipantEnded=>7};
    let consent=e.consent.map_or(0,|r|match r{TravelReply::Accepted=>1,TravelReply::RefusedHealth=>2,TravelReply::RefusedScarcity=>3,TravelReply::RefusedWeather=>4,TravelReply::RefusedPreference=>5,TravelReply::RefusedNoRoute=>6});
    unsafe{put(out,ExpeditionC10{id:e.id,actor:e.actor,settlement:e.settlement,x:e.target.x,y:e.target.y,resource:e.resource as u32,posted_day:e.posted_day,
        route_steps:e.route_steps,supply_required:e.supply_required,initial_food:e.initial_food,initial_water:e.initial_water,consent,status,
        arrived_present:u32::from(e.arrived_day.is_some()),arrived_day:e.arrived_day.unwrap_or(0),ended_present:u32::from(e.ended_day.is_some()),ended_day:e.ended_day.unwrap_or(0),
        required_survey_days:e.required_survey_days,survey_progress:e.survey_progress,food_used:e.food_used,water_used:e.water_used,aborted:u32::from(e.aborted),observation:observation_c8(e.observation.as_ref())})}
});
op!(originai_v10_archive_count(settlement:u64,out:*mut u32)|w|{
    if w.settlement(settlement).is_none(){return Err(V3Error::Invalid);}
    unsafe{put(out,w.survey_archive_v8(settlement).count() as u32)}
});
op!(originai_v10_archive_observation(settlement:u64,index:u32,out:*mut ObservationC10)|w|{
    let o=w.survey_archive_v8(settlement).nth(index as usize).ok_or(V3Error::Invalid)?;unsafe{put(out,observation_c8(Some(o)))}
});
op!(originai_v10_research_count(out:*mut u32)|w|{unsafe{put(out,w.research_records_v8().count() as u32)}});
op!(originai_v10_propose_survey_research(actor:u64,settlement:u64,first:u64,second:u64,out:*mut u64)|w|{
    check(out)?;let id=w.propose_survey_research_v8(actor,settlement,first,second)?;unsafe{put(out,id)}
});
op!(originai_v10_cancel_survey_research(actor:u64,id:u64)|w|{w.cancel_survey_research_v8(actor,id)});
op!(originai_v10_research(id:u64,out:*mut ResearchC10)|w|{
    let r=w.research_v8(id).ok_or(V3Error::Invalid)?;
    let status=match r.status{ResearchStatusV8::Open=>1,ResearchStatusV8::Validated=>2,ResearchStatusV8::Failed=>3,ResearchStatusV8::Cancelled=>4,ResearchStatusV8::Expired=>5};
    let trial_present=u32::from(r.trial_samples[0].is_some())|(u32::from(r.trial_samples[1].is_some())<<1);
    unsafe{put(out,ResearchC10{id:r.id,settlement:r.settlement,proposer:r.proposer,observations:r.observations,lead:r.lead.unwrap_or(0),trial_workers:r.trial_workers.map(|x|x.unwrap_or(0)),
        trial_samples:r.trial_samples.map(|x|x.unwrap_or(0)),validator:r.validator.unwrap_or(0),posted_day:r.posted_day,status,progress:r.progress,reserved:r.reserved,
        ended_present:u32::from(r.ended_day.is_some()),ended_day:r.ended_day.unwrap_or(0),last_work_present:u32::from(r.last_work_day.is_some()),last_work_day:r.last_work_day.unwrap_or(0),trial_present,refusals:r.refusals})}
});
op!(originai_v10_survey_technology(settlement:u64,out:*mut SurveyTechnologyC10)|w|{
    if w.settlement(settlement).is_none(){return Err(V3Error::Invalid);}
    let t=w.survey_technology_v8(settlement).map_or_else(SurveyTechnologyC10::default,|t|SurveyTechnologyC10{research:t.research,learned_day:t.learned_day,survey_days:t.survey_days,present:1});
    unsafe{put(out,t)}
});

#[repr(C)]
#[derive(Default)]
pub struct ScienceAgendaC10 {
    pub settlement: u64,
    pub proposer: u64,
    pub target_x: i32,
    pub target_y: i32,
    pub resource: u32,
    pub configured_day: u32,
    pub present: u32,
}
op!(originai_v10_configure_science_agenda(actor:u64,settlement:u64,x:i32,y:i32,r:u32)|w|{w.configure_science_agenda_v8(actor,settlement,Position{x,y},resource(r)?)});
op!(originai_v10_clear_science_agenda(actor:u64,settlement:u64)|w|{w.clear_science_agenda_v8(actor,settlement)});
op!(originai_v10_science_agenda(settlement:u64,out:*mut ScienceAgendaC10)|w|{
    if w.settlement(settlement).is_none(){return Err(V3Error::Invalid);}
    let a=w.science_agenda_v8(settlement).map_or_else(ScienceAgendaC10::default,|a|ScienceAgendaC10{settlement:a.settlement,proposer:a.proposer,target_x:a.target.x,target_y:a.target.y,resource:a.resource as u32,configured_day:a.configured_day,present:1});
    unsafe{put(out,a)}
});

#[repr(C)]
#[derive(Default)]
pub struct TrailEdgeC10 {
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
pub struct TrailSummaryC10 {
    pub total_steps: u64,
    pub omitted_steps: u64,
    pub recorded_edges: u32,
    pub established_edges: u32,
    pub enabled: u32,
}
op!(originai_v10_enable_footpaths() | w | { w.enable_footpaths_v8() });
op!(originai_v10_footpath_summary(out:*mut TrailSummaryC10)|w|{
    let summary=w.footpath_summary_v8().map_or_else(TrailSummaryC10::default,|s|TrailSummaryC10{
        total_steps:s.total_steps,omitted_steps:s.omitted_steps,recorded_edges:s.recorded_edges,established_edges:s.established_edges,enabled:1});
    unsafe{put(out,summary)}
});
op!(originai_v10_footpath(ax:i32,ay:i32,bx:i32,by:i32,out:*mut TrailEdgeC10)|w|{
    let a=Position{x:ax,y:ay};let b=Position{x:bx,y:by};
    w.footpath_travel_cost_v8(a,b)?;
    let edge=w.footpath_v8(a,b).map_or_else(TrailEdgeC10::default,|t|TrailEdgeC10{
        traversals:t.traversals,from_x:t.from.x,from_y:t.from.y,to_x:t.to.x,to_y:t.to.y,last_day:t.last_day,
        wear:u32::from(t.effective_wear(w.footpath_observation_day_v8())),present:1});
    unsafe{put(out,edge)}
});
op!(originai_v10_footpath_cost(ax:i32,ay:i32,bx:i32,by:i32,out:*mut u32)|w|{
    let cost=w.footpath_travel_cost_v8(Position{x:ax,y:ay},Position{x:bx,y:by})?;
    unsafe{put(out,u32::from(cost))}
});

#[repr(C)]
pub struct EcologyC10 {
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
pub struct DiseaseC10 {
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
pub struct DiseasePopulationC10 {
    pub stages: [u32; 4],
}
#[repr(C)]
pub struct DiseaseEventsC10 {
    pub counts: [u64; 9],
    pub oldest: u64,
    pub newest: u64,
    pub retained: u32,
}
#[repr(C)]
pub struct DiseaseEventC10 {
    pub id: u64,
    pub actor: u64,
    pub peer: u64,
    pub day: u32,
    pub kind: u32,
}
#[repr(C)]
pub struct SanitationC10 {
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
pub struct SanitationServiceC10 {
    pub spent_total: u64,
    pub active: u32,
    pub next_day_active: u32,
    pub reserved: u32,
}
op!(originai_v10_ecology_cells(out:*mut u32)|w|{unsafe{put(out,w.ecology_cells_v9() as u32)}});
op!(originai_v10_ecology(x:i32,y:i32,out:*mut EcologyC10)|w|{
    let e=w.ecology_snapshot_v9(ChunkCoord{x,y})?;
    unsafe{put(out,EcologyC10{x,y,day:e.day,known:u32::from(e.known),vegetation:u32::from(e.vegetation),wildlife_support:u32::from(e.wildlife_support),
        effective_capacity:e.effective_capacity,available:e.available,harvested_since:e.harvested_since,damage:e.damage,recovery:e.recovery})}
});
op!(originai_v10_disease(actor:u64,out:*mut DiseaseC10)|w|{
    let stage=match w.disease_stage_v9(actor).ok_or(V3Error::Invalid)?{DiseaseStageV9::Susceptible=>1,DiseaseStageV9::Exposed=>2,DiseaseStageV9::Infectious=>3,DiseaseStageV9::Recovered=>4};
    let c=w.disease_case_v9(actor);
    let(source,source_actor)=c.map_or((0,0),|c|match c.source{ExposureV9::Environment=>(1,0),ExposureV9::LocalContact(p)=>(2,p)});
    unsafe{put(out,DiseaseC10{actor,source_actor,exposed_x:c.map_or(0,|c|c.exposed_position.x),exposed_y:c.map_or(0,|c|c.exposed_position.y),stage,case_present:u32::from(c.is_some()),source,
        exposed_day:c.map_or(0,|c|c.exposed_day),infectious_present:u32::from(c.is_some_and(|c|c.infectious_day.is_some())),infectious_day:c.and_then(|c|c.infectious_day).unwrap_or(0),
        recovered_present:u32::from(c.is_some_and(|c|c.recovered_day.is_some())),recovered_day:c.and_then(|c|c.recovered_day).unwrap_or(0),immune_until:c.and_then(|c|c.immune_until).unwrap_or(0),treated_days:c.map_or(0,|c|c.treated_days)})}
});
op!(originai_v10_disease_population(out:*mut DiseasePopulationC10)|w|{
    unsafe{put(out,DiseasePopulationC10{stages:w.disease_population_v9().ok_or(V3Error::Invalid)?})}
});
op!(originai_v10_disease_events(out:*mut DiseaseEventsC10)|w|{
    let mut events=w.disease_events_v9();let oldest=events.next().map_or(0,|e|e.id);let mut newest=oldest;let mut retained=u32::from(oldest!=0);
    for e in events{retained+=1;newest=e.id;}
    unsafe{put(out,DiseaseEventsC10{counts:w.disease_event_counts_v9().ok_or(V3Error::Invalid)?,oldest,newest,retained})}
});
op!(originai_v10_disease_event(id:u64,out:*mut DiseaseEventC10)|w|{
    let e=w.disease_events_v9().find(|e|e.id==id).ok_or(V3Error::Invalid)?;
    unsafe{put(out,DiseaseEventC10{id:e.id,actor:e.actor,peer:e.peer.unwrap_or(0),day:e.day,kind:e.kind as u32})}
});
op!(originai_v10_sanitation_count(out:*mut u32)|w|{unsafe{put(out,w.sanitation_jobs_v9().count() as u32)}});
op!(originai_v10_offer_sanitation(actor:u64,settlement:u64,out:*mut u64)|w|{
    check(out)?;let id=w.offer_sanitation_v9(actor,settlement)?;unsafe{put(out,id)}
});
op!(originai_v10_cancel_sanitation(actor:u64,id:u64)|w|{w.cancel_sanitation_v9(actor,id)});
op!(originai_v10_sanitation(id:u64,out:*mut SanitationC10)|w|{
    let j=w.sanitation_job_v9(id).ok_or(V3Error::Invalid)?;
    let status=match j.status{SanitationStatusV9::Open=>1,SanitationStatusV9::Completed=>2,SanitationStatusV9::Cancelled=>3,SanitationStatusV9::Expired=>4};
    unsafe{put(out,SanitationC10{id:j.id,settlement:j.settlement,proposer:j.proposer,worker:j.worker.unwrap_or(0),posted_day:j.posted_day,status,
        ended_present:u32::from(j.ended_day.is_some()),ended_day:j.ended_day.unwrap_or(0),refusals:j.refusals})}
});
op!(originai_v10_sanitation_service(settlement:u64,out:*mut SanitationServiceC10)|w|{
    if w.settlement(settlement).is_none(){return Err(V3Error::Invalid);}
    let day=w.completed_day();
    unsafe{put(out,SanitationServiceC10{spent_total:w.sanitation_spent_v9(),active:u32::from(w.sanitation_service_v9(settlement,day)),
        next_day_active:u32::from(w.sanitation_service_v9(settlement,day.saturating_add(1))),reserved:w.sanitation_reserved_mass_v9(settlement)})}
});

// Additive file checkpoint ABI. Existing buffer APIs and world layouts unchanged.
#[repr(C)]
pub struct CheckpointSlotC10 {
    pub generation: u64,
    pub compact_bytes: u64,
    pub completed_day: u32,
    pub pending_days: u32,
    pub status: u32,
    pub reason: u32,
    pub state_hash: [u8; 64],
}
impl Default for CheckpointSlotC10 {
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
pub struct CheckpointReportC10 {
    pub slots: [CheckpointSlotC10; 2],
    pub selected: CheckpointSlotC10,
    pub prior_generation: u64,
    pub selected_present: u32,
    pub selected_slot: u32,
    pub invalid_peer: u32,
    pub durability_uncertain: u32,
}
fn checkpoint_meta_c9(m: &CheckpointMetaV9) -> Result<CheckpointSlotC10, V3Error> {
    Ok(CheckpointSlotC10 {
        generation: m.generation,
        compact_bytes: m.compact_bytes,
        completed_day: m.completed_day,
        pending_days: m.pending_days,
        status: 1,
        reason: 0,
        state_hash: hash_bytes(&m.state_hash)?,
    })
}
fn checkpoint_slot_c9(s: &CheckpointSlotV9) -> Result<CheckpointSlotC10, V3Error> {
    Ok(match s {
        CheckpointSlotV9::Missing => CheckpointSlotC10::default(),
        CheckpointSlotV9::Valid(m) => checkpoint_meta_c9(m)?,
        CheckpointSlotV9::Invalid(reason) => CheckpointSlotC10 {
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
fn checkpoint_report_c9(p: &CheckpointInspectionV9) -> Result<CheckpointReportC10, V3Error> {
    Ok(CheckpointReportC10 {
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
/// Live exclusive v10 handle, UTF-8 directory path readable for len bytes,
/// writable aligned disjoint report. On status16 only generation/slot is known.
#[no_mangle]
pub unsafe extern "C" fn originai_v10_checkpoint_save(
    handle: *mut WorldV3,
    path: *const u8,
    len: u32,
    out: *mut CheckpointReportC10,
) -> u32 {
    checkpoint_call_c9(|| {
        check(out)?;
        let w = unsafe { world(handle)? };
        let dir = unsafe { checkpoint_path_c9(path, len)? };
        match w.save_checkpoint_v10(dir) {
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
                let r = CheckpointReportC10 {
                    selected: CheckpointSlotC10 {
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
pub unsafe extern "C" fn originai_v10_checkpoint_load(
    path: *const u8,
    len: u32,
    out: *mut *mut WorldV3,
    report: *mut CheckpointReportC10,
) -> u32 {
    checkpoint_call_c9(|| {
        check(out)?;
        check(report)?;
        let dir = unsafe { checkpoint_path_c9(path, len)? };
        match WorldV3::load_checkpoint_v10(dir) {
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
pub unsafe extern "C" fn originai_v10_checkpoint_inspect(
    path: *const u8,
    len: u32,
    out: *mut CheckpointReportC10,
) -> u32 {
    checkpoint_call_c9(|| {
        check(out)?;
        let dir = unsafe { checkpoint_path_c9(path, len)? };
        match WorldV3::inspect_checkpoint_v10(dir) {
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
pub struct CargoC10 {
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
pub struct CargoTotalsC10 {
    pub delivered: [u64; 6],
}
op!(originai_v10_offer_cargo(actor:u64,receiver:u64,resource_id:u32,amount:u32,out:*mut u64)|w|{
    check(out)?;let id=w.offer_cargo_v10(actor,receiver,resource(resource_id)?,amount)?;unsafe{put(out,id)}
});
op!(originai_v10_cancel_cargo(actor:u64)|w|{w.cancel_cargo_v10(actor)});
op!(originai_v10_cargo_count(out:*mut u32)|w|{unsafe{put(out,w.cargos_v10().count() as u32)}});
op!(originai_v10_cargo(id:u64,out:*mut CargoC10)|w|{
    let j=w.cargo_v10(id).ok_or(V3Error::Invalid)?;
    let consent=match j.consent{TravelReply::Accepted=>1,TravelReply::RefusedHealth=>2,TravelReply::RefusedScarcity=>3,
        TravelReply::RefusedWeather=>4,TravelReply::RefusedPreference=>5,TravelReply::RefusedNoRoute=>6};
    let status=match j.status{CargoStatusV10::CarrierRefused=>1,CargoStatusV10::Outbound=>2,CargoStatusV10::Delivered=>3,
        CargoStatusV10::ReceiverRefused=>4,CargoStatusV10::DestinationFull=>5,CargoStatusV10::Abandoned=>6,CargoStatusV10::ParticipantEnded=>7};
    unsafe{put(out,CargoC10{id:j.id,actor:j.actor,receiver:j.receiver,source:j.source,destination:j.destination,resource:j.resource as u32,
        amount:j.amount,posted_day:j.posted_day,route_steps:j.route_steps,consent,status,ended_present:u32::from(j.ended_day.is_some()),
        ended_day:j.ended_day.unwrap_or(0),end_x:j.end_position.map_or(0,|p|p.x),end_y:j.end_position.map_or(0,|p|p.y),receiver_present:u32::from(j.receiver_present)})}
});
op!(originai_v10_cargo_totals(out:*mut CargoTotalsC10)|w|{unsafe{put(out,CargoTotalsC10{delivered:w.cargo_delivered_v10().ok_or(V3Error::Invalid)?})}});

#[repr(C)]
pub struct CargoAutonomyC10 {
    pub enabled: u32,
    pub remembered_contacts: u32,
}
#[repr(C)]
pub struct CargoContactC10 {
    pub peer: u64,
    pub settlement: u64,
    pub observed_day: u32,
    pub present: u32,
}
#[repr(C)]
pub struct CargoProvenanceC10 {
    pub autonomous: u32,
    pub contact_present: u32,
    pub contact_day: u32,
}
op!(originai_v10_set_cargo_autonomy(enabled:u32)|w|{
    match enabled{0=>w.set_cargo_autonomy_v10(false),1=>w.set_cargo_autonomy_v10(true),_=>Err(V3Error::Invalid)}
});
op!(originai_v10_cargo_autonomy(out:*mut CargoAutonomyC10)|w|{
    let(enabled,remembered_contacts)=w.cargo_autonomy_v10().ok_or(V3Error::Invalid)?;
    unsafe{put(out,CargoAutonomyC10{enabled:u32::from(enabled),remembered_contacts})}
});
op!(originai_v10_cargo_contact(actor:u64,out:*mut CargoContactC10)|w|{
    if w.entity(actor).is_none(){return Err(V3Error::Invalid);}
    let c=w.cargo_contact_v10(actor);
    unsafe{put(out,CargoContactC10{peer:c.map_or(0,|v|v.peer),settlement:c.map_or(0,|v|v.settlement),
        observed_day:c.map_or(0,|v|v.observed_day),present:u32::from(c.is_some())})}
});
op!(originai_v10_cargo_provenance(id:u64,out:*mut CargoProvenanceC10)|w|{
    let j=w.cargo_v10(id).ok_or(V3Error::Invalid)?;
    unsafe{put(out,CargoProvenanceC10{autonomous:u32::from(j.autonomous),contact_present:u32::from(j.contact_day.is_some()),contact_day:j.contact_day.unwrap_or(0)})}
});

#[repr(C)]
pub struct RecordCapacityC10 {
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
pub unsafe extern "C" fn originai_v10_create_reserved(
    seed: u64,
    count: u32,
    record_limit: u32,
    out: *mut *mut WorldV3,
) -> u32 {
    guarded(|| {
        check(out)?;
        let w =
            WorldV3::synthetic_region_with_record_limit_v10(seed, count as usize, record_limit)?;
        unsafe { put(out, Box::into_raw(Box::new(w))) }
    })
}
op!(originai_v10_configure_record_limit(record_limit:u32)|w|{w.configure_record_limit_v10(record_limit)});
op!(originai_v10_record_capacity(out:*mut RecordCapacityC10)|w|{
    let c=w.record_capacity_v10();
    unsafe{put(out,RecordCapacityC10{total_records:c.total_records,living:c.living,ready_births:c.ready_births,
        initial_limit:c.initial_limit,living_limit:c.living_limit,lifetime_limit:c.lifetime_limit,opted_in:u32::from(c.opted_in)})}
});
// Explicit additive persistence-format API, not a different world-state ABI.
#[repr(C)]
pub struct DictionaryPreflightC11 {
    pub raw_bytes: u64,
    pub compressed_bytes: u64,
    pub container_bytes: u64,
    pub result: u32,
}
#[no_mangle]
pub extern "C" fn originai_v10_dictionary_format_v11() -> u32 {
    11
}
op!(originai_v10_dictionary_raw_bytes_v11(out:*mut u64)|w|{
    check(out)?;unsafe{put(out,w.dictionary_raw_bytes_v11()?)}
});
op!(originai_v10_dictionary_preflight_v11(out:*mut DictionaryPreflightC11)|w|{
    check(out)?;
    let m=match w.dictionary_preflight_v11()?{
        CompactPreflightV10::Fits(m)=>DictionaryPreflightC11{raw_bytes:m.raw_bytes,compressed_bytes:m.compressed_bytes,container_bytes:m.container_bytes,result:0},
        status=>DictionaryPreflightC11{raw_bytes:0,compressed_bytes:0,container_bytes:0,result:match status{
            CompactPreflightV10::RawLimit=>1,CompactPreflightV10::CompressedLimit=>2,CompactPreflightV10::OtherLimit=>3,
            CompactPreflightV10::EncodingFailure=>4,CompactPreflightV10::Fits(_)=>unreachable!()}},
    };
    unsafe{put(out,m)}
});
op!(originai_v10_dictionary_save_v11(buffer:*mut u8,capacity:u32,out_len:*mut u32)|w|{
    check(out_len)?;if buffer.is_null(){
        if capacity!=0{return Err(V3Error::Invalid);}
        let m=w.write_compact_dictionary_v11(&mut std::io::sink()).map_err(|e|if e.kind()==std::io::ErrorKind::FileTooLarge{V3Error::Capacity}else{V3Error::BadSave})?;
        return unsafe{put(out_len,m.container_bytes as u32)};
    }
    let bytes=w.to_compact_dictionary_v11()?;
    unsafe{put(out_len,bytes.len() as u32)?;}
    if (capacity as usize)<bytes.len(){return Err(V3Error::Capacity);}
    unsafe{ptr::copy_nonoverlapping(bytes.as_ptr(),buffer,bytes.len());}Ok(())
});
/// # Safety
/// bytes readable len; out fresh writable aligned disjoint existing v10 handle.
#[no_mangle]
pub unsafe extern "C" fn originai_v10_dictionary_load_v11(
    bytes: *const u8,
    len: u32,
    out: *mut *mut WorldV3,
) -> u32 {
    guarded(|| {
        check(bytes)?;
        check(out)?;
        if len == 0 || len as usize > MAX_COMPACT_BYTES_V4 {
            return Err(V3Error::Capacity);
        }
        let b = unsafe { std::slice::from_raw_parts(bytes, len as usize) };
        let w = WorldV3::from_compact_dictionary_v11(b)?;
        unsafe { put(out, Box::into_raw(Box::new(w))) }
    })
}
/// # Safety
/// Live exclusive v10 handle, UTF-8 directory path readable for len bytes,
/// writable aligned disjoint report. On status16 only generation/slot is known.
#[no_mangle]
pub unsafe extern "C" fn originai_v10_dictionary_checkpoint_save_v11(
    handle: *mut WorldV3,
    path: *const u8,
    len: u32,
    out: *mut CheckpointReportC10,
) -> u32 {
    checkpoint_call_c9(|| {
        check(out)?;
        let w = unsafe { world(handle)? };
        let dir = unsafe { checkpoint_path_c9(path, len)? };
        match w.save_checkpoint_dictionary_v11(dir) {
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
                let r = CheckpointReportC10 {
                    selected: CheckpointSlotC10 {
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
pub unsafe extern "C" fn originai_v10_dictionary_checkpoint_load_v11(
    path: *const u8,
    len: u32,
    out: *mut *mut WorldV3,
    report: *mut CheckpointReportC10,
) -> u32 {
    checkpoint_call_c9(|| {
        check(out)?;
        check(report)?;
        let dir = unsafe { checkpoint_path_c9(path, len)? };
        match WorldV3::load_checkpoint_dictionary_v11(dir) {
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
pub unsafe extern "C" fn originai_v10_dictionary_checkpoint_inspect_v11(
    path: *const u8,
    len: u32,
    out: *mut CheckpointReportC10,
) -> u32 {
    checkpoint_call_c9(|| {
        check(out)?;
        let dir = unsafe { checkpoint_path_c9(path, len)? };
        match WorldV3::inspect_checkpoint_dictionary_v11(dir) {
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
