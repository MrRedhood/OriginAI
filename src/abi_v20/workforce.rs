//! JSON boundary for the Godot workforce provider. A session owns its ledger.
//! Numeric world seeds and generation counters cross the boundary as strings.
use crate::world_v3::population::{
    eras::{
        district::{
            careers::{profession, professions, Post},
            linked::RegionalWorld,
            magic::spells,
            Stores,
        },
        Assets, Stop,
    },
    Population, Stock,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    ffi::{c_char, CString},
    panic::{catch_unwind, AssertUnwindSafe},
    ptr,
};
#[derive(Default)]
pub struct Session(Option<RegionalWorld>);
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum LegacyStartMode {
    Realistic,
    LowFantasy,
    HighFantasy,
}
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    Catalog,
    Spellbook,
    Start {
        seed: String,
        region: u32,
        count: u32,
        assets: Assets,
        stores: Stores,
        // Old clients may send a known mode; all new sessions use unified rules.
        #[serde(default, rename = "mode")]
        _legacy_mode: Option<LegacyStartMode>,
    },
    Post {
        vacancy: Post,
    },
    Availability {
        building: u32,
        open: bool,
    },
    Tick,
    View {
        offset: usize,
        limit: usize,
    },
    Save,
    Load {
        hex: String,
    },
}
impl Session {
    fn execute(&mut self, q: Request) -> Result<Value, Stop> {
        match q {
            Request::Spellbook => {
                let m = self.0.as_ref().ok_or(Stop::Invalid)?.district().magic();
                return Ok(
                    json!({"ok":true,"spells":spells(),"known":spells().iter().filter(|s|m.unlocked(s)).map(|s|s.id).collect::<Vec<_>>() }),
                );
            }
            Request::Catalog => return Ok(json!({"ok":true,"roles":professions()})),
            Request::Start {
                seed,
                region,
                count,
                assets,
                stores,
                ..
            } => {
                if self.0.is_some() || !(1..=100000).contains(&count) {
                    return Err(Stop::Invalid);
                }
                let seed = seed.parse::<i64>().map_err(|_| Stop::Invalid)?;
                let mut w = Population::synthetic(seed as u64, count.into(), region)
                    .map_err(|_| Stop::Invalid)?;
                w.supply(
                    region,
                    Stock {
                        food: stores.food,
                        water: stores.water,
                    },
                )
                .map_err(|_| Stop::Limit)?;
                let active =
                    RegionalWorld::activate(w, region, assets, stores.timber, stores.tools)?;

                self.0 = Some(active);
                return Ok(json!({"ok":true}));
            }
            Request::Load { hex } => {
                if self.0.is_some() || !hex.len().is_multiple_of(2) || !hex.is_ascii() {
                    return Err(Stop::Invalid);
                }
                let bytes = (0..hex.len())
                    .step_by(2)
                    .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| Stop::Corrupt))
                    .collect::<Result<Vec<_>, _>>()?;
                self.0 = Some(RegionalWorld::load(&bytes)?);
                return Ok(json!({"ok":true}));
            }
            _ => {}
        }
        let world = self.0.as_mut().ok_or(Stop::Invalid)?;
        match q {
            Request::Post { vacancy } => world.post(vacancy)?,
            Request::Availability { building, open } => world.set_workplace(building, open)?,
            Request::Tick => {
                let (r, _) = world.tick(1)?;
                return Ok(
                    json!({"ok":true,"day":r.day.to_string(),"magic":world.district().magic(),"spells":r.spells,"shifts":r.professional_shifts,"care":r.care_visits,
 "workers":r.workers,"food":r.stores.food.to_string(),"water":r.stores.water.to_string(),
 "meals":r.meals,"drinks":r.drinks,"successions":r.successions}),
                );
            }
            Request::View { offset, limit } => {
                let d = world.district();
                if !(1..=1024).contains(&limit) || offset > d.residents().len() {
                    return Err(Stop::Invalid);
                }
                let mut rows = Vec::new();
                for (i, c) in d.residents().iter().enumerate().skip(offset).take(limit) {
                    let job = d.career(i).map(|(p, j)| {
                        json!({"building":p.building,"definition":p.definition,
 "profession":p.profession,"title":profession(p.profession).unwrap().name,
 "distance":p.meters,"progress":j.progress,"phase":j.phase,"shifts":j.shifts,"tenure":j.tenure})
                    });
                    rows.push(json!({"slot":c.identity.slot.to_string(),"generation":c.identity.generation.to_string(),
 "region":c.identity.region,"age":c.identity.age_years,"fatigue":c.fatigue,"job":job}));
                }
                return Ok(
                    json!({"ok":true,"seed":world.world_seed().to_string(),"magic":d.magic(),"rows":rows,"count":d.residents().len(),"day":d.day().to_string(),"posts":d.workplaces()}),
                );
            }
            Request::Save => {
                use std::fmt::Write;
                let bytes = world.save()?;
                let mut hex = String::with_capacity(2 * bytes.len());
                for b in bytes {
                    write!(hex, "{b:02x}").unwrap();
                }
                return Ok(json!({"ok":true,"hex":hex}));
            }
            _ => return Err(Stop::Invalid),
        }
        Ok(json!({"ok":true}))
    }
}
#[no_mangle]
pub extern "C" fn originai_v20_workforce_create() -> *mut Session {
    Box::into_raw(Box::new(Session::default()))
}
/// # Safety
/// The session must be live and exclusive. Input points to len readable UTF-8
/// bytes. Release the returned string once with originai_v20_workforce_free.
#[no_mangle]
pub unsafe extern "C" fn originai_v20_workforce_request(
    s: *mut Session,
    input: *const u8,
    len: u32,
) -> *mut c_char {
    if s.is_null() || !s.is_aligned() || input.is_null() || len > 96 * 1024 * 1024 {
        return ptr::null_mut();
    }
    catch_unwind(AssertUnwindSafe(|| {
        let result =
            serde_json::from_slice(unsafe { std::slice::from_raw_parts(input, len as usize) })
                .map_err(|_| Stop::Invalid)
                .and_then(|v| unsafe { &mut *s }.execute(v))
                .unwrap_or_else(|e| json!({"ok":false,"error":format!("{e:?}")}));
        CString::new(result.to_string()).unwrap().into_raw()
    }))
    .unwrap_or(ptr::null_mut())
}
/// # Safety
/// Only pass a live response from this library, once.
#[no_mangle]
pub unsafe extern "C" fn originai_v20_workforce_free(s: *mut c_char) {
    if !s.is_null() {
        unsafe { drop(CString::from_raw(s)) }
    }
}
/// # Safety
/// Only pass an exclusive live session from this library, once.
#[no_mangle]
pub unsafe extern "C" fn originai_v20_workforce_close(s: *mut Session) {
    if !s.is_null() {
        unsafe { drop(Box::from_raw(s)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_start_modes_use_identical_unified_sessions() {
        let base = json!({"op":"start","seed":"42","region":4,"count":5,
            "assets":{"farms":1,"wells":1,"workshops":1,"trees":1},
            "stores":{"food":100,"water":100,"timber":10,"tools":10}});
        let mut session = Session::default();
        session
            .execute(serde_json::from_value(base.clone()).unwrap())
            .unwrap();
        let expected = session.execute(Request::Save).unwrap();
        for mode in ["realistic", "low_fantasy", "high_fantasy"] {
            let mut input = base.clone();
            input["mode"] = json!(mode);
            let mut legacy = Session::default();
            legacy
                .execute(serde_json::from_value(input).unwrap())
                .unwrap();
            assert_eq!(legacy.execute(Request::Save).unwrap(), expected);
        }
        let mut invalid = base;
        invalid["mode"] = json!("unknown");
        assert!(serde_json::from_value::<Request>(invalid).is_err());
    }
}
