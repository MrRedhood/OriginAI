//! Additive v4 C ABI. Handles are opaque/exclusive; no Rust or C++ layout escapes.
use crate::{
    abi_v3::{ChunkV3, EntityV3, HealthV3, KnowledgeV3, SettlementV3, WeatherV3},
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
const NO_ROUTE: u32 = 5;
const INSUFFICIENT: u32 = 6;
const UNRESOLVED: u32 = 7;
const BAD_SAVE: u32 = 8;
fn code(e: V3Error) -> u32 {
    match e {
        V3Error::Invalid => INVALID,
        V3Error::Busy => BUSY,
        V3Error::Capacity => CAPACITY,
        V3Error::NoRoute => NO_ROUTE,
        V3Error::Insufficient => INSUFFICIENT,
        V3Error::UnresolvedCanon => UNRESOLVED,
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
    if w.spatial_version() != 4 {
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
fn species(kind: u32, detail: u32) -> Result<SpeciesId, V3Error> {
    match (kind, detail) {
        (1, 0) => Ok(SpeciesId::Human),
        (2, n) if n > 0 => Ok(SpeciesId::SyntheticOther(n)),
        _ => Err(V3Error::Invalid),
    }
}
fn structure(kind: u32) -> Result<StructureKind, V3Error> {
    match kind {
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
fn life(l: Life) -> u32 {
    match l {
        Life::Alive => 1,
        Life::Dead => 2,
        Life::Guardian => 3,
        Life::RetiredSynthetic => 4,
    }
}
fn goal(g: SpatialGoal) -> u32 {
    u32::from(g as u8) + 1
}
fn reason(r: DecisionCause) -> u32 {
    match r {
        DecisionCause::FoodScarcity => 1,
        DecisionCause::WaterScarcity => 2,
        DecisionCause::MedicalNeed => 3,
        DecisionCause::Weather => 4,
        DecisionCause::Fatigue => 5,
        DecisionCause::ExistingJourney => 6,
        DecisionCause::LocalOpportunity => 7,
        DecisionCause::Purpose => 8,
        DecisionCause::Preference => 9,
    }
}
fn plan_status(s: PlanStatus) -> u32 {
    match s {
        PlanStatus::Active => 1,
        PlanStatus::Completed => 2,
        PlanStatus::Postponed => 3,
        PlanStatus::Abandoned => 4,
    }
}
fn migration_reply(r: MigrationReply) -> u32 {
    match r {
        MigrationReply::Accepted => 1,
        MigrationReply::RefusedHealth => 2,
        MigrationReply::RefusedPreference => 3,
        MigrationReply::RefusedNoRoute => 4,
        MigrationReply::RefusedExisting => 5,
    }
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
fn utf8(name: &str) -> Result<[u8; 80], V3Error> {
    if name.len() > 80 {
        return Err(V3Error::BadSave);
    }
    let mut out = [0; 80];
    out[..name.len()].copy_from_slice(name.as_bytes());
    Ok(out)
}
fn hash_bytes(h: &str) -> Result<[u8; 64], V3Error> {
    h.as_bytes().try_into().map_err(|_| V3Error::BadSave)
}
#[repr(C)]
pub struct PopulationV4 {
    pub next_entity_id: u64,
    pub total_records: u32,
    pub living_entities: u32,
    pub living_humans: u32,
    pub completed_day: u32,
    pub pending_days: u32,
    pub game_over: u32,
    pub tiers: [u32; 5],
}
#[repr(C)]
pub struct ProgressV4 {
    pub completed_day: u32,
    pub actor_steps: u32,
    pub work_used: u32,
    pub pending_days: u32,
    pub in_progress_day: u32,
    pub loaded_chunks: u32,
    pub modified_chunks: u32,
    pub aggregate_work: u32,
    pub aggregate_total: u64,
}
#[repr(C)]
#[derive(Default)]
pub struct PlanV4 {
    pub partner: u64,
    pub present: u32,
    pub goal: u32,
    pub alternative: u32,
    pub cause: u32,
    pub status: u32,
    pub score: i32,
    pub margin: i32,
    pub start_day: u32,
    pub evaluated_day: u32,
    pub has_target: u32,
    pub x: i32,
    pub y: i32,
    pub progress: u32,
    pub required: u32,
    pub attempts: u32,
}
#[repr(C)]
pub struct MindV4 {
    pub traits: [u32; 12],
    pub moods: [u32; 10],
    pub tier: u32,
    pub tier_transitions: u32,
    pub cognition_steps: u32,
    pub relationships: u32,
    pub known_settlements: u32,
    pub plan_switches: u32,
    pub purpose_goal: u32,
    pub purpose_start: u32,
    pub purpose_review: u32,
    pub purpose_progress: u32,
    pub purpose_required: u32,
    pub recent_peer: u64,
    pub recent_day: u32,
    pub recent_outcome: u32,
}
#[repr(C)]
pub struct RelationshipV4 {
    pub peer: u64,
    pub familiarity: u32,
    pub trust: u32,
    pub friendship: u32,
    pub respect: u32,
    pub cooperation: u32,
    pub conflicts: u32,
    pub rivalry: u32,
    pub last_contact: u32,
    pub death_known: u32,
}
#[repr(C)]
pub struct TaskRecordV4 {
    pub id: u64,
    pub settlement: u64,
    pub kind: u32,
    pub resource_or_structure: u32,
    pub state: u32,
    pub priority: u32,
    pub required: u32,
    pub progress: u32,
    pub posted_day: u32,
    pub refusals: u32,
    pub releases: u32,
    pub workers: u32,
    pub worker_ids: [u64; 4],
}
#[repr(C)]
#[derive(Default)]
pub struct WorkerRecordV4 {
    pub actor: u64,
    pub task: u64,
    pub present: u32,
    pub phase: u32,
    pub accepted_day: u32,
    pub expiry_day: u32,
    pub failures: u32,
}
#[repr(C)]
#[derive(Default)]
pub struct MigrationRecordV4 {
    pub from: u64,
    pub destination: u64,
    pub offer_destination: u64,
    pub present: u32,
    pub status: u32,
    pub offer_day: u32,
    pub offer_reply: u32,
    pub start_day: u32,
    pub last_day: u32,
    pub finished_day: u32,
    pub stalled_days: u32,
    pub traversed: u32,
    pub remaining: u32,
    pub x: i32,
    pub y: i32,
    pub next_x: i32,
    pub next_y: i32,
}
#[repr(C)]
#[derive(Default)]
pub struct SummaryV4 {
    pub personal_stock: [u64; 6],
    pub gathered: [u64; 6],
    pub consumed: [u64; 6],
    pub known_capacity: [u64; 6],
    pub available: [u64; 6],
    pub communal_stock: [u64; 6],
    pub health_sum: u64,
    pub kind: u32,
    pub complete: u32,
    pub day: u32,
    pub resource_day: u32,
    pub living: u32,
    pub humans: u32,
    pub shortages: u32,
    pub exposed: u32,
    pub migrants: u32,
    pub deaths: u32,
    pub labor: u32,
    pub tiers: [u32; 5],
    pub regions: u32,
    pub settlements: u32,
    pub modified_chunks: u32,
    pub extinct: u32,
    pub renewal: u32,
    pub onsite: u32,
    pub project_progress: u32,
    pub project_required: u32,
    pub shelter: u32,
    pub weather_danger: u32,
    pub supply_proposals: u32,
    pub event_kind: u32,
    pub event_day: u32,
    pub event_occurrences: u32,
}
impl SummaryV4 {
    fn people(&mut self, p: &DailyPeopleV4) {
        self.day = p.day;
        self.personal_stock = p.personal_stock;
        self.gathered = p.gathered;
        self.consumed = p.consumed;
        self.health_sum = p.health_sum;
        self.living = p.living;
        self.humans = p.humans;
        self.shortages = p.shortages;
        self.exposed = p.exposed;
        self.migrants = p.migrants;
        self.deaths = p.deaths;
        self.labor = p.labor;
        self.tiers = p.tiers;
    }
}
#[repr(C)]
pub struct MigrationReceiptC4 {
    pub source_version: u32,
    pub spatial_version: u32,
    pub completed_day: u32,
    pub pending_days: u32,
    pub entity_records: u32,
    pub initialized_positions: u32,
    pub gathered: [u64; 6],
    pub consumed: [u64; 6],
    pub source_hash: [u8; 64],
    pub spatial_hash: [u8; 64],
}
#[no_mangle]
pub extern "C" fn originai_v4_version() -> u32 {
    4
}
/// # Safety
/// out is fresh caller-owned, aligned writable handle storage.
#[no_mangle]
pub unsafe extern "C" fn originai_v4_create(
    seed: u64,
    mode: u32,
    count: u32,
    out: *mut *mut WorldV3,
) -> u32 {
    guarded(|| {
        check(out)?;
        let w = match mode {
            0 if count == 5 => WorldV3::canonical_v4(seed),
            1 => WorldV3::synthetic_region_v4(seed, count as usize)?,
            _ => return Err(V3Error::Invalid),
        };
        unsafe { put(out, Box::into_raw(Box::new(w))) }
    })
}
/// # Safety
/// Live exclusive handle, never use after successful close.
#[no_mangle]
pub unsafe extern "C" fn originai_v4_close(handle: *mut WorldV3) -> u32 {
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
        /// Handle is live and exclusive. Every pointer is caller-owned, readable/writable as declared, aligned and disjoint.
        #[no_mangle]pub unsafe extern "C" fn $name(handle:*mut WorldV3,$($arg:$t),*)->u32{
            guarded(||{let $w=unsafe{world(handle)?};$body})
        }
    }
}
op!(originai_v4_population(out:*mut PopulationV4)|w|{
    let mut tiers=[0;5];for e in w.entities().filter(|e|e.life()==Life::Alive){tiers[e.cognition_v4().ok_or(V3Error::BadSave)?.tier as usize]+=1;}
    unsafe{put(out,PopulationV4{next_entity_id:w.next_entity_id(),total_records:w.population_size() as u32,living_entities:w.get_living_entities() as u32,living_humans:w.get_living_humans(),
        completed_day:w.completed_day(),pending_days:w.pending_days(),game_over:u32::from(w.game_over()),tiers})}
});
op!(originai_v4_advance(days:u32,budget:u32,out:*mut ProgressV4)|w|{
    check(out)?;let old=w.aggregate_work_v4();let p=w.advance(days,budget)?;let total=w.aggregate_work_v4();
    unsafe{put(out,ProgressV4{completed_day:p.completed_day,actor_steps:p.actor_steps,work_used:p.work_used,pending_days:p.pending_days,in_progress_day:p.in_progress_day.unwrap_or(0),loaded_chunks:w.loaded_chunks() as u32,modified_chunks:w.modified_chunks() as u32,aggregate_work:(total-old) as u32,aggregate_total:total})}
});
op!(originai_v4_entity(id:u64,out:*mut EntityV3)|w|{
    let e=w.entity(id).ok_or(V3Error::Invalid)?;let (k,d)=match e.species(){SpeciesId::Human=>(1,0),SpeciesId::SyntheticOther(n)=>(2,n)};
    let p=e.position();let dest=e.destination().unwrap_or(Position::ORIGIN);
    unsafe{put(out,EntityV3{id,species_kind:k,species_detail:d,life:life(e.life()),age_years:e.age_years(),x:p.x,y:p.y,
        has_destination:u32::from(e.destination().is_some()),destination_x:dest.x,destination_y:dest.y,health:u32::from(e.health()),fatigue:u32::from(e.fatigue()),
        lod:e.cognition_v4().ok_or(V3Error::BadSave)?.tier as u32,skill:u32::from(e.mind().skill()),name_len:e.name().len() as u32,inventory:RES.map(|r|e.inventory(r)),name_utf8:utf8(e.name())?})}
});
op!(originai_v4_mind(id:u64,out:*mut MindV4)|w|{
    let e=w.entity(id).ok_or(V3Error::Invalid)?;let c=e.cognition_v4().ok_or(V3Error::BadSave)?;
    let p=c.purpose;let event=c.recent_social;
    unsafe{put(out,MindV4{traits:e.mind().personality().inputs().map(u32::from),moods:e.mind().emotions().inputs().map(u32::from),tier:c.tier as u32,tier_transitions:c.tier_transitions,cognition_steps:e.mind().cognition_steps(),
        relationships:c.relationships.len() as u32,known_settlements:c.known_settlements.len() as u32,plan_switches:c.plan_switches,
        purpose_goal:p.map_or(0,|p|goal(p.goal)),purpose_start:p.map_or(0,|p|p.start_day),purpose_review:p.map_or(0,|p|p.review_day),purpose_progress:p.map_or(0,|p|u32::from(p.progress)),purpose_required:p.map_or(0,|p|u32::from(p.required)),
        recent_peer:event.map_or(0,|e|e.peer),recent_day:event.map_or(0,|e|e.day),recent_outcome:event.map_or(0,|e|match e.outcome{SocialOutcome::Observed=>1,SocialOutcome::Lesson=>2,SocialOutcome::Aid=>3,SocialOutcome::Refusal=>4})})}
});
op!(originai_v4_plan(id:u64,selector:u32,out:*mut PlanV4)|w|{
    let c=w.entity(id).and_then(Entity::cognition_v4).ok_or(V3Error::Invalid)?;
    let p=match selector{0=>c.plan,1=>c.last_completed,2=>c.last_interrupted,_=>return Err(V3Error::Invalid)};
    let record=if let Some(p)=p{let t=p.target.unwrap_or(Position::ORIGIN);PlanV4{partner:p.partner.unwrap_or(0),present:1,goal:goal(p.goal),alternative:goal(p.alternative),cause:reason(p.cause),status:plan_status(p.status),
        score:p.score,margin:p.margin,start_day:p.start_day,evaluated_day:p.evaluated_day,has_target:u32::from(p.target.is_some()),x:t.x,y:t.y,progress:u32::from(p.progress),required:u32::from(p.required),attempts:u32::from(p.attempts)}}else{PlanV4::default()};
    unsafe{put(out,record)}
});
op!(originai_v4_relationship(id:u64,index:u32,out:*mut RelationshipV4)|w|{
    let e=w.entity(id).and_then(Entity::cognition_v4).and_then(|c|c.relationships.get(index as usize)).ok_or(V3Error::Invalid)?;
    unsafe{put(out,RelationshipV4{peer:e.peer,familiarity:u32::from(e.familiarity),trust:u32::from(e.trust),friendship:u32::from(e.friendship),respect:u32::from(e.respect),cooperation:u32::from(e.cooperation),conflicts:u32::from(e.conflicts),rivalry:u32::from(e.rivalry),last_contact:e.last_contact,death_known:u32::from(e.death_known)})}
});
op!(originai_v4_known_settlement(id:u64,index:u32,out:*mut u64)|w|{
    let value=w.entity(id).and_then(Entity::cognition_v4).and_then(|c|c.known_settlements.get(index as usize)).copied().ok_or(V3Error::Invalid)?;unsafe{put(out,value)}
});
op!(originai_v4_summary(kind:u32,x:i32,y:i32,id:u64,out:*mut SummaryV4)|w|{
    let mut r=SummaryV4{kind,..Default::default()};
    let planet=w.planet_v4().ok_or(V3Error::Invalid)?;
    match kind{
        0=>{r.people(&planet.people);r.complete=u32::from(planet.completed);r.resource_day=planet.resource_day;r.regions=planet.regions;r.settlements=planet.settlements;r.modified_chunks=planet.modified_chunks;r.known_capacity=planet.known_capacity;r.available=planet.available;r.communal_stock=planet.communal_stock;r.extinct=u32::from(planet.extinct);r.renewal=u32::from(planet.renewal);}
        1=>{let s=w.region_v4(RegionCoord{x,y}).ok_or(V3Error::Invalid)?;r.people(&s.people);r.complete=u32::from(planet.completed&&planet.people.day==r.day);r.resource_day=r.day;r.settlements=s.settlements;r.modified_chunks=s.modified_chunks;r.known_capacity=s.known_capacity;r.available=s.available;r.communal_stock=s.settlement_stock;
            if let Some(e)=s.last_event{r.event_day=e.day;r.event_occurrences=e.occurrences;r.event_kind=match e.kind{RegionEventKind::Scarcity=>1,RegionEventKind::Exposure=>2,RegionEventKind::Migration=>3,RegionEventKind::Stable=>4};}}
        2=>{let s=w.settlement_daily_v4(id).ok_or(V3Error::Invalid)?;r.people(&s.people);r.complete=u32::from(planet.completed&&planet.people.day==r.day);r.resource_day=r.day;r.onsite=s.onsite;r.communal_stock=s.stock;r.project_progress=s.project_progress;r.project_required=s.project_required;r.shelter=u32::from(s.shelter);r.weather_danger=u32::from(s.weather_danger);r.supply_proposals=s.supply_proposals;}
        _=>return Err(V3Error::Invalid),
    }
    unsafe{put(out,r)}
});
op!(originai_v4_task_count(out:*mut u32)|w|{unsafe{put(out,w.tasks_v4().count() as u32)}});
op!(originai_v4_task(id:u64,out:*mut TaskRecordV4)|w|{
    let t=w.task_v4(id).ok_or(V3Error::Invalid)?;let (kind,value)=match t.kind{TaskKindV4::Build(s)=>(1,if s==StructureKind::BasicShelter{1}else{2}),TaskKindV4::Supply(r)=>(2,r as u32)};
    let mut worker_ids=[0;4];for (i,&id) in t.workers.iter().enumerate(){worker_ids[i]=id;}
    unsafe{put(out,TaskRecordV4{id,settlement:t.settlement,kind,resource_or_structure:value,state:match t.state{TaskStateV4::Open=>1,TaskStateV4::Completed=>2,TaskStateV4::Cancelled=>3},priority:u32::from(t.priority),required:t.required,progress:t.progress,posted_day:t.posted_day,refusals:t.refusals,releases:t.releases,workers:t.workers.len() as u32,worker_ids})}
});
op!(originai_v4_worker(actor:u64,out:*mut WorkerRecordV4)|w|{
    if w.entity(actor).is_none(){return Err(V3Error::Invalid);}
    let r=w.worker_v4(actor).map_or_else(WorkerRecordV4::default,|l|WorkerRecordV4{actor,task:l.task,present:1,phase:match l.phase{WorkerPhase::Acquire=>1,WorkerPhase::Deliver=>2,WorkerPhase::Labor=>3},accepted_day:l.accepted_day,expiry_day:l.expiry_day,failures:u32::from(l.failures)});
    unsafe{put(out,r)}
});
op!(originai_v4_migration(id:u64,out:*mut MigrationRecordV4)|w|{
    if w.entity(id).is_none(){return Err(V3Error::Invalid);}
    let mut r=MigrationRecordV4::default();
    if let Some(m)=w.migration_v4(id){r.present=1;r.from=m.from.unwrap_or(0);r.destination=m.destination;r.status=match m.status{MigrationStatus::Travelling=>1,MigrationStatus::Arrived=>2,MigrationStatus::Abandoned=>3};
        r.start_day=m.start_day;r.last_day=m.last_day;r.finished_day=m.finished_day.unwrap_or(0);r.stalled_days=u32::from(m.stalled_days);r.traversed=u32::from(m.traversed);r.remaining=m.remaining.len() as u32;r.x=m.target.x;r.y=m.target.y;
        if let Some(p)=m.remaining.front(){r.next_x=p.x;r.next_y=p.y;}
    }
    if let Some(o)=w.last_migration_offer_v4(id){r.offer_day=o.day;r.offer_destination=o.destination;r.offer_reply=migration_reply(o.reply);}
    unsafe{put(out,r)}
});
op!(originai_v4_interest(enabled:u32,x:i32,y:i32,detailed:u32,local:u32,settlement:u32,regional:u32)|w|{
    if enabled>1{return Err(V3Error::Invalid);}w.configure_interest_v4(InterestV4{focus:(enabled==1).then_some(Position{x,y}),detailed,local,settlement,regional})
});
op!(originai_v4_offer_travel(actor:u64,x:i32,y:i32,out:*mut u32)|w|{
    check(out)?;let r=w.offer_destination(actor,Position{x,y})?;unsafe{put(out,travel_reply(r))}
});
op!(originai_v4_offer_migration(actor:u64,destination:u64,out:*mut u32)|w|{
    check(out)?;let r=w.offer_migration_v4(actor,destination)?;unsafe{put(out,migration_reply(r))}
});
op!(originai_v4_post_supply(actor:u64,settlement:u64,res:u32,amount:u32,priority:u32,out:*mut u64)|w|{
    check(out)?;let p=u8::try_from(priority).map_err(|_|V3Error::Invalid)?;let id=w.post_supply_v4(actor,settlement,resource(res)?,amount,p)?;unsafe{put(out,id)}
});
op!(originai_v4_cancel_supply(actor:u64,id:u64)|w|{w.cancel_supply_v4(actor,id)});
op!(originai_v4_abandon_task(actor:u64)|w|{w.abandon_task_v4(actor)});
op!(originai_v4_gather(actor:u64,res:u32,amount:u32)|w|{w.gather(actor,resource(res)?,amount)});
op!(originai_v4_transfer(from:u64,to:u64,res:u32,amount:u32)|w|{w.transfer(from,to,resource(res)?,amount)});
op!(originai_v4_deposit(actor:u64,settlement:u64,res:u32,amount:u32)|w|{w.deposit(actor,settlement,resource(res)?,amount)});
op!(originai_v4_withdraw(actor:u64,settlement:u64,res:u32,amount:u32)|w|{w.withdraw(actor,settlement,resource(res)?,amount)});
op!(originai_v4_build(actor:u64,settlement:u64,kind:u32)|w|{w.propose_structure(actor,settlement,structure(kind)?)});
op!(originai_v4_cancel_build(actor:u64,settlement:u64)|w|{w.cancel_structure(actor,settlement)});
op!(originai_v4_spawn_synthetic(kind:u32,detail:u32,age:u32,x:i32,y:i32,out:*mut u64)|w|{
    check(out)?;let id=w.spawn_synthetic(species(kind,detail)?,age,Position{x,y})?;unsafe{put(out,id)}
});
op!(originai_v4_retire_synthetic(id:u64)|w|{w.retire_synthetic(id)});
op!(originai_v4_establish(actor:u64,name:*const u8,len:u32,out:*mut u64)|w|{
    check(name)?;check(out)?;if len==0||len>80{return Err(V3Error::Invalid);}
    let name=std::str::from_utf8(unsafe{std::slice::from_raw_parts(name,len as usize)}).map_err(|_|V3Error::Invalid)?;
    let id=w.establish_settlement(actor,name)?;unsafe{put(out,id)}
});
op!(originai_v4_invite(settlement:u64,actor:u64,out:*mut u32)|w|{
    check(out)?;let accepted=w.invite_member(settlement,actor)?;unsafe{put(out,u32::from(accepted))}
});
op!(originai_v4_leave(actor:u64)|w|{w.leave_settlement(actor)});
op!(originai_v4_hash(out:*mut u8)|w|{
    check(out)?;let h=hash_bytes(&w.hash()?)?;unsafe{ptr::copy_nonoverlapping(h.as_ptr(),out,64);}Ok(())
});
op!(originai_v4_save(format:u32,buffer:*mut u8,capacity:u32,out_len:*mut u32)|w|{
    check(out_len)?;if buffer.is_null()&&capacity!=0{return Err(V3Error::Invalid);}
    let bytes=match format{0=>w.to_compact_v4()?,1=>w.to_json()?,_=>return Err(V3Error::Invalid)};
    unsafe{put(out_len,bytes.len() as u32)?;}
    if buffer.is_null(){return Ok(());}
    if (capacity as usize)<bytes.len(){return Err(V3Error::Capacity);}
    unsafe{ptr::copy_nonoverlapping(bytes.as_ptr(),buffer,bytes.len());}Ok(())
});
/// # Safety
/// bytes is a readable range, out fresh disjoint writable handle storage.
#[no_mangle]
pub unsafe extern "C" fn originai_v4_load(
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
        let w = if b.starts_with(&COMPACT_MAGIC_V4) {
            WorldV3::from_compact_v4(b)?
        } else {
            WorldV3::from_json(b)?
        };
        if w.spatial_version() != 4 {
            return Err(V3Error::BadSave);
        }
        unsafe { put(out, Box::into_raw(Box::new(w))) }
    })
}
/// # Safety
/// bytes is readable; outputs are aligned, disjoint and fresh. No mutation on migration refusal.
#[no_mangle]
pub unsafe extern "C" fn originai_v4_migrate(
    bytes: *const u8,
    len: u32,
    out: *mut *mut WorldV3,
    receipt: *mut MigrationReceiptC4,
) -> u32 {
    match catch_unwind(AssertUnwindSafe(|| -> Result<u32, V3Error> {
        check(bytes)?;
        check(out)?;
        check(receipt)?;
        if len == 0 || len as usize > MAX_SAVE_BYTES {
            return Err(V3Error::Capacity);
        }
        let b = unsafe { std::slice::from_raw_parts(bytes, len as usize) };
        let (w, r) = match migrate_to_v4(b) {
            Ok(x) => x,
            Err(MigrationV4Error::InvalidSnapshot) => return Ok(BAD_SAVE),
            Err(MigrationV4Error::Capacity) => return Ok(CAPACITY),
            Err(MigrationV4Error::NonSpatialHistory) => return Ok(9),
            Err(MigrationV4Error::PartialSpatialDay) => return Ok(10),
            Err(MigrationV4Error::AlreadyModern) => return Ok(11),
            Err(MigrationV4Error::NotCanonical) => return Ok(12),
        };
        let old = hash_bytes(&r.source_hash)?;
        let new = hash_bytes(&r.spatial_hash)?;
        unsafe {
            put(
                receipt,
                MigrationReceiptC4 {
                    source_version: r.source_version,
                    spatial_version: r.spatial_version,
                    completed_day: r.completed_day,
                    pending_days: r.pending_days,
                    entity_records: r.entity_records,
                    initialized_positions: u32::from(r.initialized_positions),
                    gathered: r.gathered,
                    consumed: r.consumed,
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

op!(originai_v4_chunk(x:i32,y:i32,out:*mut ChunkV3)|w|{
    check(out)?;let c=w.query_chunk(ChunkCoord{x,y})?;
    unsafe{put(out,ChunkV3{x,y,terrain:terrain(c.terrain),travel_cost:c.terrain.travel_cost().map_or(0,u32::from),capacity:c.capacity,available:c.available})}
});
op!(originai_v4_weather(x:i32,y:i32,day:u32,out:*mut WeatherV3)|w|{
    let a=w.weather_at(Position{x,y},day)?;
    unsafe{put(out,WeatherV3{temperature_deci_c:i32::from(a.temperature_deci_c),rainfall_mm:u32::from(a.rainfall_mm),wind_kmh:u32::from(a.wind_kmh),drought:u32::from(a.drought),storm:u32::from(a.storm),heat_exposure:u32::from(a.heat_exposure),cold_exposure:u32::from(a.cold_exposure)})}
});
op!(originai_v4_health(id:u64,out:*mut HealthV3)|w|{
    let a=w.entity(id).ok_or(V3Error::Invalid)?;let s=a.health_state();let e=s.last_effects();
    unsafe{put(out,HealthV3{health:u32::from(a.health()),injury:u32::from(s.injury()),illness:u32::from(s.illness()),day:e.day,hunger_damage:u32::from(e.hunger_damage),thirst_damage:u32::from(e.thirst_damage),exposure_damage:u32::from(e.exposure_damage),injury_damage:u32::from(e.injury_damage),illness_damage:u32::from(e.illness_damage),new_injury:u32::from(e.new_injury),new_illness:u32::from(e.new_illness),injury_recovered:u32::from(e.injury_recovered),illness_recovered:u32::from(e.illness_recovered),health_recovered:u32::from(e.health_recovered),medicine_used:u32::from(e.medicine_used)})}
});
op!(originai_v4_knowledge_count(id:u64,out:*mut u32)|w|{
    let e=w.entity(id).ok_or(V3Error::Invalid)?;unsafe{put(out,e.mind().knowledge().len() as u32)}
});
op!(originai_v4_knowledge(id:u64,index:u32,out:*mut KnowledgeV3)|w|{
    let f=w.entity(id).and_then(|e|e.mind().knowledge().get(index as usize)).ok_or(V3Error::Invalid)?;
    let(kind,value)=match f.kind{FactKind::Terrain(t)=>(1,terrain(t)),FactKind::Resource(r)=>(2,r as u32)};
    unsafe{put(out,KnowledgeV3{learned_from_id:f.learned_from.unwrap_or(0),x:f.position.x,y:f.position.y,kind,value,confidence:u32::from(f.confidence),first_day:f.first_day,last_day:f.last_day})}
});
op!(originai_v4_settlement(id:u64,out:*mut SettlementV3)|w|{
    let s=w.settlement(id).ok_or(V3Error::Invalid)?;let p=s.position();
    let(kind,work,required)=s.project().map_or((0,0,0),|p|(match p.kind(){StructureKind::BasicShelter=>1,StructureKind::BasicStorage=>2},p.completed_work(),p.required_work()));
    unsafe{put(out,SettlementV3{id,x:p.x,y:p.y,member_count:s.members().count() as u32,capacity:s.capacity(),shelter:u32::from(s.has_shelter()),storage:u32::from(s.has_storage()),project_kind:kind,project_work:work,project_required:required,name_len:s.name().len() as u32,stock:RES.map(|r|s.stock(r)),name_utf8:utf8(s.name())?})}
});
#[repr(C)]
pub struct ExecutionV4 {
    pub workers: u32,
    pub parallel_supported: u32,
    pub route_cache_entries: u32,
    pub route_cache_limit: u32,
    pub loaded_chunks: u32,
    pub chunk_cache_limit: u32,
}
op!(originai_v4_execution(out:*mut ExecutionV4)|w|{
    unsafe{put(out,ExecutionV4{workers:1,parallel_supported:0,route_cache_entries:w.route_cache_size() as u32,route_cache_limit:128,loaded_chunks:w.loaded_chunks() as u32,chunk_cache_limit:MAX_CACHED_CHUNKS as u32})}
});
op!(originai_v4_clear_caches() | w | {
    w.clear_route_cache();
    w.unload_cached_chunks();
    Ok(())
});

// No decorative worker-count setting: only the actual deterministic single
// owner execution is supported, and all other requested counts are rejected.
op!(originai_v4_set_workers(count:u32)|_w|{if count!=1{Err(V3Error::Invalid)}else{Ok(())}});

// Append to src/abi_v4.rs. Host supplies real platform telemetry; engine does
// not pretend to monitor Android from a headless native library.
fn pressure_budget(request: u32, flags: u32) -> Result<u32, V3Error> {
    if flags & !7 != 0 {
        return Err(V3Error::Invalid);
    }
    let mut budget = request;
    if flags & 1 != 0 {
        budget = budget.min(512);
    }
    if flags & 2 != 0 {
        budget = budget.min(256);
    }
    if flags & 4 != 0 {
        budget = budget.min(1024);
    }
    Ok(budget)
}
/// # Safety
/// out is caller-owned writable aligned storage.
#[no_mangle]
pub unsafe extern "C" fn originai_v4_recommend_budget(
    request: u32,
    flags: u32,
    out: *mut u32,
) -> u32 {
    guarded(|| {
        let budget = pressure_budget(request, flags)?;
        unsafe { put(out, budget) }
    })
}
op!(originai_v4_advance_constrained(days:u32,requested:u32,flags:u32,out:*mut ProgressV4)|w|{
    check(out)?;let budget=pressure_budget(requested,flags)?;
    if flags&1!=0{w.clear_route_cache();w.unload_cached_chunks();}
    let old=w.aggregate_work_v4();let p=w.advance(days,budget)?;let total=w.aggregate_work_v4();
    // Under memory pressure the caller receives a clean derived cache at each
    // yield. These caches do not affect any authoritative state or canonical hash.
    if flags&1!=0{w.clear_route_cache();w.unload_cached_chunks();}
    unsafe{put(out,ProgressV4{completed_day:p.completed_day,actor_steps:p.actor_steps,work_used:p.work_used,pending_days:p.pending_days,
        in_progress_day:p.in_progress_day.unwrap_or(0),loaded_chunks:w.loaded_chunks() as u32,modified_chunks:w.modified_chunks() as u32,
        aggregate_work:(total-old) as u32,aggregate_total:total})}
});

// Four cumulative coalesced event counts, caller-owned output.
op!(originai_v4_event_counts(kind:u32,x:i32,y:i32,out:*mut u64)|w|{
    check(out)?;let region=match kind{0=>None,1=>Some(RegionCoord{x,y}),_=>return Err(V3Error::Invalid)};
    let counts=w.event_counts_v4(region).ok_or(V3Error::Invalid)?;
    unsafe{ptr::copy_nonoverlapping(counts.as_ptr(),out,4);}Ok(())
});
