use super::*;
use crate::World;
fn conditions() -> Situation {
    Situation {
        day: 1,
        food: 16,
        water: 16,
        danger: 0,
        shelter: 50,
        partner: Some(2),
        order: None,
        noise: 0,
    }
}
#[test]
fn traits_change_action_for_identical_inputs() {
    let mut m = Mind::new(42, 1);
    let before = m.clone();
    let a = m.plan(conditions()).unwrap();
    assert_eq!(m, before); // native planner receives a copy
    m.personality = Personality::seeded(42, 2);
    let b = m.plan(conditions()).unwrap();
    assert_ne!(a.goal, b.goal);
}
#[test]
fn emotions_shift_choice_and_recover_deterministically() {
    let mut m = Mind::new(1, 1);
    let s = Situation {
        danger: 60,
        ..conditions()
    };
    let before = m.plan(s).unwrap().goal;
    for day in 1..=30 {
        m.record(day, Kind::Warning, Some(2), 0);
    }
    // Keep memory constant while testing mood alone.
    let afraid = m.plan(s).unwrap().goal;
    m.emotions.fear = 12;
    assert_eq!(before, m.plan(s).unwrap().goal);
    assert_eq!(afraid, Goal::AvoidDanger);
    assert_ne!(afraid, before);
    m.record(31, Kind::Loss, Some(2), 0);
    assert!(m.emotions.grief > 0);
    let mut copy = m.clone();
    for x in [&mut m, &mut copy] {
        for _ in 0..120 {
            x.emotions.morning(&x.personality, false, false);
        }
    }
    assert_eq!(m.emotions, copy.emotions);
    assert_eq!(m.emotions.grief, 0);
    let old = m.emotions.clone();
    m.emotions.morning(&m.personality, true, true);
    assert!(m.emotions.loneliness > old.loneliness && m.emotions.stress > old.stress);
    m.record(32, Kind::Harvest, None, 1);
    assert!(m.emotions.confidence > old.confidence);
}
#[test]
fn learning_and_failure_change_route_and_priority() {
    let mut m = Mind::new(2, 1);
    let s = Situation {
        water: 0,
        ..conditions()
    };
    let unknown = m.plan(s).unwrap();
    assert_eq!((unknown.goal, unknown.destination), (Goal::FindWater, 0));
    m.history.remember(m.id, 1, Kind::Tip, Some(2), 2);
    assert_eq!(m.plan(s).unwrap().destination, 2);
    let balanced = Situation { food: 0, ..s };
    assert_eq!(m.plan(balanced).unwrap().goal, Goal::FindWater);
    for day in 2..7 {
        m.history.remember(m.id, day, Kind::Empty, None, 2);
    }
    assert_eq!(m.plan(balanced).unwrap().goal, Goal::FindFood);
    assert_eq!(m.history.entries[1].occurrences, 5);
}
#[test]
fn memory_pressure_retains_major_events_with_stable_ids() {
    let mut m = Mind::new(42, 1);
    m.record(1, Kind::Loss, Some(3), 0);
    m.record(2, Kind::Discovery, None, 1);
    let first = m.history.entries.clone();
    for d in 3..1000 {
        m.history.decay();
        let k = [
            Kind::Rejected,
            Kind::Aid,
            Kind::Tip,
            Kind::Lesson,
            Kind::Warning,
        ][d as usize % 5];
        m.record(d, k, Some(2 + d % 4), (d % 3) as u8);
    }
    let entries = &m.history.entries;
    assert_eq!(entries.len(), MEMORY_LIMIT);
    assert_eq!(entries[..2], first);
    assert!(entries.windows(2).all(|p| p[0].id < p[1].id));
    assert!(m.emotions.inputs().iter().all(|&e| e <= 100));
}
#[test]
fn adaptation_requires_repetition_and_cooldown() {
    let mut m = Mind::new(8, 4);
    let start = m.personality.cooperation;
    for day in 1..90 {
        m.record(day, Kind::Aid, Some(3), 0);
    }
    assert_eq!(m.personality.cooperation, start);
    for day in 90..180 {
        m.record(day, Kind::Aid, Some(3), 0);
    }
    assert_eq!(m.personality.cooperation, start + 1);
}
#[test]
fn prior_goal_has_inertia_but_cannot_override_thirst() {
    let mut m = Mind::new(3, 1);
    let s = conditions();
    let a = m.plan(s).unwrap();
    m.decision = Some(a);
    let b = m.plan(s).unwrap();
    assert!(b.priority > a.priority && b.tenure == 2);
    let c = m
        .plan(Situation {
            water: 0,
            order: Some(Action::Rest),
            ..s
        })
        .unwrap();
    assert_eq!(a.purpose, c.purpose);
    assert_eq!(
        (c.goal, c.reply, c.tenure),
        (Goal::FindWater, Some(Reply::Refused), 1)
    );
    m.fatigue = 95;
    assert_eq!(m.plan(s).unwrap().goal, Goal::Recover);
}
#[test]
fn information_requires_local_contact_and_changes_destination() {
    let mut society = Society::new(11);
    let w = World::autonomous(11, Scenario::FiveFounders);
    society.minds[0].place = 2;
    society.minds[0].record(1, Kind::Discovery, None, 2);
    society.communicate(2, w.founders(), false, false);
    assert!(society.messages.is_empty());
    society.minds[1].place = 2;
    society.communicate(2, w.founders(), false, false);
    assert_eq!(society.messages.len(), 1);
    let s = Situation {
        water: 0,
        ..conditions()
    };
    assert_eq!(society.minds[1].plan(s).unwrap().destination, 2);
    assert_eq!(society.minds[2].plan(s).unwrap().destination, 0);
    assert!(society.minds[1].edge(1).is_some() && society.minds[0].edge(2).is_none());
}
#[test]
fn exhaustion_can_refuse_help_and_repeated_cooperation_creates_grief() {
    let mut s = Society::new(5);
    let w = World::autonomous(5, Scenario::FiveFounders);
    for m in &mut s.minds[2..] {
        m.place = 1;
    }
    s.minds[1].fatigue = 100;
    let trust = s.minds[0].emotions.trust;
    s.communicate(1, w.founders(), true, false);
    assert!(s
        .messages
        .iter()
        .any(|e| e.from == 2 && e.to == 1 && e.signal == Signal::Decline));
    assert!(s.minds[0].emotions.trust < trust);
    for day in 2..70 {
        s.minds[1].fatigue = 0;
        s.communicate(day, w.founders(), true, false);
    }
    assert!(s.minds[0].edge(2).unwrap().friendship >= 30);
    s.loss(70, 2);
    assert!(s.minds[0].emotions.grief > 0);
    assert_eq!(s.minds[3].emotions.grief, 0);
}
