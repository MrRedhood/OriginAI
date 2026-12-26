use originai::{
    Action::*, Directive, Error, Event, Scenario::*, World, ASCENSION_DAY, MAX_DIRECTIVES,
};

fn json(w: &World) -> serde_json::Value {
    serde_json::from_slice(&w.to_json().unwrap()).unwrap()
}
#[test]
fn arrival_is_canonical() {
    let w = World::new(42, FiveFounders);
    let actual: Vec<_> = w
        .founders()
        .iter()
        .map(|f| (f.id, f.name.as_str(), f.age, f.traits.as_str()))
        .collect();
    assert_eq!(
        actual,
        [
            (1, "Om", 18, "Curious, inventive, adventurous"),
            (2, "Mira", 28, "Disciplined, caring, medical professional"),
            (
                3,
                "Ananya",
                23,
                "Cheerful, resourceful, botanical knowledge"
            ),
            (
                4,
                "Kavya",
                25,
                "Analytical, independent, engineering knowledge"
            ),
            (
                5,
                "Ishita",
                30,
                "Diplomatic, perceptive, educational knowledge"
            ),
        ]
    );
    assert_eq!((w.day(), w.living()), (0, 5));
    for f in w.founders() {
        assert!(f.alive && !f.guardian);
    }
    for k in ["food", "water"] {
        assert_eq!(json(&w)["state"][k]["stock"], 0);
    }
}
#[test]
fn directives_are_ordered_and_not_overrides() {
    let mut a = World::new(9, FiveFounders);
    let mut b = a.clone();
    let rest = Directive {
        day: 1,
        founder: 1,
        action: Rest,
    };
    let gather = Directive {
        day: 1,
        founder: 2,
        action: Gather,
    };
    a.schedule(rest).unwrap();
    a.schedule(gather).unwrap();
    b.schedule(gather).unwrap();
    b.schedule(rest).unwrap();
    let hash = a.hash().unwrap();
    for d in [
        rest,
        Directive { day: 0, ..rest },
        Directive { founder: 6, ..rest },
        Directive {
            day: ASCENSION_DAY,
            ..rest
        },
    ] {
        assert_eq!(a.schedule(d), Err(Error::Invalid));
    }
    assert_eq!(a.hash().unwrap(), hash);
    let events = a.step().unwrap();
    assert_eq!(events, b.step().unwrap());
    assert!(events.contains(&Event::Refused(1)) && events.contains(&Event::Accepted(2)));
    assert_eq!(a.schedule(rest), Err(Error::Invalid));
    assert_eq!(a.hash().unwrap(), b.hash().unwrap());
}
#[test]
fn full_command_log_round_trips() {
    let mut w = World::new(u64::MAX, FiveFounders);
    for day in 1..=MAX_DIRECTIVES as u32 {
        w.schedule(Directive {
            day,
            founder: 5,
            action: Gather,
        })
        .unwrap();
    }
    assert_eq!(
        w.schedule(Directive {
            day: 1,
            founder: 2,
            action: Rest
        }),
        Err(Error::Invalid)
    );
    let data = w.to_json().unwrap();
    assert_eq!(World::from_json(&data).unwrap().to_json().unwrap(), data);
}
#[test]
fn save_resume_and_replay_match_continuous_execution() {
    for seed in [0, 1, 12345, u64::MAX] {
        let mut w = World::new(seed, FiveFounders);
        w.schedule(Directive {
            day: 200,
            founder: 3,
            action: Rest,
        })
        .unwrap();
        w.advance(100).unwrap();
        let bytes = w.to_json().unwrap();
        let mut loaded = World::from_json(&bytes).unwrap();
        assert_eq!(loaded.to_json().unwrap(), bytes);
        assert_eq!(World::replay(&bytes).unwrap().to_json().unwrap(), bytes);
        loaded.advance(265).unwrap();
        w.advance(265).unwrap();
        assert_eq!(w.to_json().unwrap(), loaded.to_json().unwrap());
        assert_eq!(w.counts().accepted + w.counts().refused, 1);
    }
}
#[test]
fn known_vector_and_distinct_trajectories() {
    let mut a = World::new(12345, FiveFounders);
    let mut b = World::new(12346, FiveFounders);
    a.advance(365).unwrap();
    b.advance(365).unwrap();
    assert_eq!(
        a.hash_hex().unwrap(),
        "11096ee2957d05f7434e73ce435a28c0f2d9d1dfba023a434b83ca735b83cb11"
    );
    assert_ne!(json(&a)["state"]["food"], json(&b)["state"]["food"]);
}
#[test]
fn bad_snapshots_are_rejected() {
    let mut w = World::new(1, FiveFounders);
    w.advance(10).unwrap();
    let valid = json(&w);
    for key in [
        "/state/food/stock",
        "/state/day",
        "/state/seed",
        "/state/founders/0/id",
        "/version",
        "/living_humans",
    ] {
        let mut bad = valid.clone();
        *bad.pointer_mut(key).unwrap() = 999999.into();
        assert!(World::from_json(&serde_json::to_vec(&bad).unwrap()).is_err());
    }
    assert!(World::from_json(b"{").is_err());
    assert!(World::from_json(&vec![b' '; 131073]).is_err());
}
#[test]
fn drought_extinction_halts_clock() {
    let mut w = World::new(6, Drought);
    w.advance(2).unwrap();
    assert!(w.founders().iter().all(|f| f.thirst_days == 2 && f.alive));
    w.advance(100).unwrap();
    assert_eq!((w.day(), w.living(), w.counts().deaths), (3, 0, 5));
    assert_eq!(w.step(), Err(Error::Invalid));
    assert!(World::from_json(&w.to_json().unwrap()).unwrap().extinct());
}
#[test]
fn ascension_is_atomic_and_guardians_are_not_biological() {
    let mut w = World::new(12345, FiveFounders);
    w.advance(ASCENSION_DAY - 1).unwrap();
    assert_eq!(w.living(), 5);
    assert_eq!(w.counts().renewals, 0);
    let events = w.step().unwrap();
    assert_eq!((w.day(), w.living()), (ASCENSION_DAY, 0));
    for (f, age) in w.founders().iter().zip([50, 60, 55, 57, 62]) {
        assert!(f.guardian && !f.alive);
        assert_eq!(f.age, age);
        assert!(events.contains(&Event::Ascended(f.id)));
    }
    assert_eq!(
        (
            w.counts().deaths,
            w.counts().renewals,
            w.counts().extinctions
        ),
        (5, 1, 1)
    );
    let save = json(&w);
    for key in ["water", "food"] {
        let r = &save["state"][key];
        assert_eq!(r["capacity"], 2 * r["original"].as_u64().unwrap());
        assert_eq!(r["regenerated"], 1);
    }
}
