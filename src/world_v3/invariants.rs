//! Invariants that specifically target scheduler checkpoints and canon.
use super::*;

fn near_ascension() -> WorldV3 {
    let mut w = WorldV3::canonical(19);
    w.day = YEAR32 - 1;
    for e in w.entities.values_mut() {
        e.age_years += 31;
        e.last_update = w.day;
        e.medical = HealthState::new(w.day);
    }
    w
}

#[test]
fn year32_atomic_guardians_renewal_and_extinction() {
    let mut w = near_ascension();
    let original = w.query_chunk(Position::ORIGIN.chunk()).unwrap();
    let p = w.advance(1, 1).unwrap();
    assert_eq!(p.work_used, 1);
    assert_eq!(p.actor_steps, 0);
    assert_eq!(w.completed_day(), YEAR32);
    assert!(w.game_over());
    assert_eq!(w.get_living_humans(), 0);
    assert_eq!(p.pending_days, 0);
    for (id, age) in [(1, 50), (2, 60), (3, 55), (4, 57), (5, 62)] {
        let actor = w.entity(id).unwrap();
        assert_eq!(actor.age_years(), age);
        assert_eq!(actor.life(), Life::Guardian);
    }
    let renewed = w.query_chunk(Position::ORIGIN.chunk()).unwrap();
    for i in 0..6 {
        assert_eq!(renewed.capacity[i], original.capacity[i] * 2);
        assert!(renewed.available[i] >= original.available[i]);
        assert!(renewed.available[i] <= renewed.capacity[i]);
    }
    assert!(
        renewed.available[1] > original.available[1]
            || renewed.available[0] > original.available[0]
            || renewed.available[2] > original.available[2]
    );
    assert!(w.valid());
    let copied = WorldV3::from_json(&w.to_json().unwrap()).unwrap();
    assert_eq!(copied.hash().unwrap(), w.hash().unwrap());
}
#[test]
fn partial_founder_loss_boundary_refuses_without_queue_mutation() {
    let mut w = near_ascension();
    w.entities.get_mut(&2).unwrap().health = 0;
    w.finish_life(2, Life::Dead).unwrap();
    assert!(!w.game_over());
    let before = w.hash().unwrap();
    assert_eq!(w.advance(1, 1), Err(V3Error::UnresolvedCanon));
    assert_eq!(w.hash().unwrap(), before);
    assert_eq!(w.completed_day(), YEAR32 - 1);
}
#[test]
fn rehashed_corruption_cannot_forge_partial_scheduler_cursor() {
    let mut w = WorldV3::canonical(7);
    w.advance(2, 1).unwrap();
    assert_eq!(w.cursor.as_ref().unwrap().after, 1);
    let mut forged = w.clone();
    forged.entities.get_mut(&2).unwrap().last_update = 1;
    forged.entities.get_mut(&2).unwrap().medical = HealthState::new(1);
    assert!(matches!(
        WorldV3::from_json(&forged.to_json().unwrap()),
        Err(V3Error::BadSave)
    ));
    let mut forged = w.clone();
    forged.cursor.as_mut().unwrap().after = 2;
    assert!(matches!(
        WorldV3::from_json(&forged.to_json().unwrap()),
        Err(V3Error::BadSave)
    ));
    let mut forged = w.clone();
    forged.cursor.as_mut().unwrap().day = 2;
    assert!(matches!(
        WorldV3::from_json(&forged.to_json().unwrap()),
        Err(V3Error::BadSave)
    ));
    let mut forged = w.clone();
    forged.next_id += 1;
    assert!(matches!(
        WorldV3::from_json(&forged.to_json().unwrap()),
        Err(V3Error::BadSave)
    ));
}
#[test]
fn completed_day_and_nonhuman_continue_deterministically_through_last_human_death() {
    let mut w = WorldV3::synthetic(9, 1).unwrap();
    w.spawn_synthetic(SpeciesId::SyntheticOther(17), 4, Position::ORIGIN)
        .unwrap();
    // A near-fatal actor with an impossibly exhausted test fixture; use a real
    // death lifecycle event and compare partial-day validation explicitly.
    w.advance(2, 1).unwrap();
    // The first actor has been processed on day 1.
    w.entities.get_mut(&1).unwrap().health = 0;
    w.finish_life(1, Life::Dead).unwrap();
    assert!(w.game_over());
    assert!(w.cursor.is_some());
    let mut split = WorldV3::from_json(&w.to_json().unwrap()).unwrap();
    w.advance(0, u32::MAX).unwrap();
    while split.pending_days() > 0 {
        split.advance(0, 1).unwrap();
    }
    assert_eq!(split.hash().unwrap(), w.hash().unwrap());
    assert_eq!(w.completed_day(), 1);
    assert_eq!(w.entities[&2].last_update, 1);
    assert_eq!(w.pending_days(), 0);
}
