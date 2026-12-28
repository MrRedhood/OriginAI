//! Separate synthetic district handles. Never cast a spatial WorldV3 handle.
use super::{check, guarded, put, V3Error};
use crate::world_v3::population::{
    eras::{
        district::{District, Stores},
        Assets, Projection, Stop,
    },
    Population,
};
use std::{collections::BTreeMap, ptr};
fn error(s: Stop) -> V3Error {
    match s {
        Stop::Invalid => V3Error::Invalid,
        Stop::Corrupt => V3Error::BadSave,
        Stop::Limit => V3Error::Capacity,
        _ => V3Error::Insufficient,
    }
}
fn assets([farms, wells, workshops, trees]: [u64; 4]) -> Assets {
    Assets {
        farms,
        wells,
        workshops,
        trees,
    }
}
fn capacities(a: Assets) -> [u64; 4] {
    [a.farms, a.wells, a.workshops, a.trees]
}
fn stock([food, water, timber, tools]: [u64; 4]) -> Stores {
    Stores {
        food,
        water,
        timber,
        tools,
    }
}
fn amounts(s: Stores) -> [u64; 4] {
    [s.food, s.water, s.timber, s.tools]
}
fn wide(n: u128) -> [u64; 2] {
    [n as u64, (n >> 64) as u64]
}
#[repr(C)]
pub struct Config {
    pub seed: u64,
    pub years: [u64; 2],
    pub population: u64,
    pub first: u64,
    pub total: [u64; 4],
    pub local: [u64; 4],
    pub stores: [u64; 4],
    pub region: u32,
    pub count: u32,
}
#[repr(C)]
pub struct Status {
    pub day: [u64; 2],
    pub first: u64,
    pub installed: [u64; 4],
    pub online: [u64; 4],
    pub stores: [u64; 4],
    pub region: u32,
    pub count: u32,
}
#[repr(C)]
pub struct Day {
    pub day: [u64; 2],
    pub workers: [u64; 4],
    pub stores: [u64; 4],
    pub surplus: [u64; 4],
    pub meals: u64,
    pub drinks: u64,
    pub successions: u32,
    pub reserved: u32,
}
#[repr(C)]
pub struct Person {
    pub slot: u64,
    pub generation: [u64; 2],
    pub age: u32,
    pub completions: u32,
    pub experience: [u16; 4],
    pub goal: u8,
    pub commitment: u8,
    pub intended: u8,
    pub performed: u8,
    pub hunger: u8,
    pub thirst: u8,
    pub fatigue: u8,
    pub reserved: u8,
    pub personality: [u8; 12],
    pub region: u32,
}
macro_rules! call{
 ($name:ident($($a:ident:$t:ty),*) $body:block)=>{
 /// # Safety
 /// Supply live exclusive district handles and aligned, valid, disjoint caller buffers
 /// of the declared lengths. Close each owned handle exactly once.
 #[no_mangle]
 pub unsafe extern "C" fn $name($($a:$t),*)->u32{guarded(||$body)}
 }
}
call!(originai_v20_district_create(config:*const Config,out:*mut *mut District){
 check(config)?;check(out)?;
 let c=unsafe{&*config};
 let w=Population::synthetic(c.seed,c.population,c.region).map_err(|_|V3Error::Invalid)?;
 let mut p=Projection::from_population(&w,BTreeMap::from([(c.region,assets(c.total))])).map_err(error)?;
 p.advance_years((u128::from(c.years[1])<<64)|u128::from(c.years[0])).map_err(error)?;
 let d=p.district(c.region,c.first,c.count,assets(c.local),stock(c.stores)).map_err(error)?;
 unsafe{put(out,Box::into_raw(Box::new(d)))}
});
call!(originai_v20_district_status(handle:*const District,out:*mut Status){
 check(handle)?;
 let d=unsafe{&*handle};let first=d.residents()[0].identity;
 let (a,b)=d.facilities();
 unsafe{put(out,Status{day:wide(d.day()),first:first.slot,installed:capacities(a),online:capacities(b),stores:amounts(d.stores()),region:first.region,count:d.residents().len() as u32})}
});
call!(originai_v20_district_read(handle:*const District,offset:u32,rows:*mut Person,capacity:u32,written:*mut u32){
 check(handle)?;check(rows)?;check(written)?;
 if !(1..=1024).contains(&capacity){return Err(V3Error::Invalid)}
 let src=unsafe{&*handle}.residents().get(offset as usize..).ok_or(V3Error::Invalid)?;
 let count=src.len().min(capacity as usize);
 for (i,c) in src[..count].iter().enumerate(){
 let t=&c.traits;
 let row=Person{slot:c.identity.slot,generation:wide(c.identity.generation),age:c.identity.age_years as u32,completions:c.completions,
 experience:c.experience,goal:c.goal as u8,commitment:c.commitment,intended:c.intended as u8,performed:c.performed as u8,
 hunger:c.hunger,thirst:c.thirst,fatigue:c.fatigue,reserved:0,region:c.identity.region,
 personality:[t.curiosity,t.courage,t.sociability,t.empathy,t.cooperation,t.independence,t.ambition,t.patience,t.adaptability,t.risk_tolerance,t.sensitivity,t.trust_disposition]};
 unsafe{rows.add(i).write(row)}
 }
 unsafe{put(written,count as u32)}
});
call!(originai_v20_district_tick(handle:*mut District,threads:u32,out:*mut Day){
 check(handle)?;check(out)?;
 let r=unsafe{&mut *handle}.tick_with_threads(threads as usize).map_err(error)?;
 unsafe{put(out,Day{day:wide(r.day),workers:r.workers,stores:amounts(r.stores),surplus:amounts(r.surplus),meals:r.meals,drinks:r.drinks,successions:r.successions,reserved:0})}
});
call!(originai_v20_district_online(handle:*mut District,values:*const [u64;4]){
 check(handle)?;check(values)?;
 unsafe{&mut *handle}.set_online(assets(unsafe{*values})).map_err(error)
});
call!(originai_v20_district_deliver(from:*mut District,to:*mut District,values:*const [u64;4]){
 check(from)?;check(to)?;check(values)?;
 if from==to{return Err(V3Error::Invalid)}
 unsafe{&mut *from}.deliver(unsafe{&mut *to},stock(unsafe{*values})).map_err(error)
});
call!(originai_v20_district_save(handle:*const District,out:*mut u8,capacity:u32,needed:*mut u32){
 check(handle)?;check(needed)?;
 let data=unsafe{&*handle}.save().map_err(error)?;
 unsafe{put(needed,data.len() as u32)?}
 if capacity==0 && out.is_null(){return Ok(())}
 if (capacity as usize)<data.len(){return Err(V3Error::Capacity)}
 check(out)?;
 unsafe{ptr::copy_nonoverlapping(data.as_ptr(),out,data.len())}
 Ok(())
});
call!(originai_v20_district_load(data:*const u8,len:u32,out:*mut *mut District){
 check(data)?;check(out)?;
 if len>32*1024*1024{return Err(V3Error::BadSave)}
 let d=District::load(unsafe{std::slice::from_raw_parts(data,len as usize)}).map_err(error)?;
 unsafe{put(out,Box::into_raw(Box::new(d)))}
});
call!(originai_v20_district_close(handle:*mut District){
 check(handle)?;
 unsafe{drop(Box::from_raw(handle))};
 Ok(())
});
