use originai::{mind::*, Action, Directive, Scenario::*, World, ASCENSION_DAY, MAX_DIRECTIVES};

#[test]
fn identity_and_personality_are_reproducible() {
    let a = World::autonomous(0, FiveFounders);
    let b = World::autonomous(0, FiveFounders);
    let c = World::autonomous(1, FiveFounders);
    assert_eq!(a.society(), b.society());
    assert_ne!(a.society(), c.society());
    for m in &a.society().unwrap().minds {
        assert!(m.links.is_empty() && m.history.entries.is_empty());
        assert_eq!(
            a.society()
                .unwrap()
                .minds
                .iter()
                .filter(|n| n.personality == m.personality)
                .count(),
            1
        );
    }
}
fn scheduled() -> World {
    let mut w = World::autonomous(12345, FiveFounders);
    for i in 0..MAX_DIRECTIVES as u32 {
        w.schedule(Directive {
            day: 1 + i / 5,
            founder: 1 + i % 5,
            action: if i % 2 == 0 {
                Action::Rest
            } else {
                Action::Gather
            },
        })
        .unwrap();
    }
    w
}
#[test]
fn chunking_pause_reload_and_directives_are_exact() {
    let mut reference = scheduled();
    reference.advance(365).unwrap();
    let c = reference.counts();
    let s = reference.society().unwrap();
    assert!(c.accepted > 0 && c.refused > 0 && s.negotiated > 0 && s.postponed > 0);
    assert_eq!(
        (c.accepted + c.refused + s.negotiated + s.postponed) as usize,
        MAX_DIRECTIVES
    );
    for size in [1, 7, 50, 365] {
        let mut w = scheduled();
        let p = w.advance_budgeted(365, 0).unwrap();
        assert_eq!((p.advanced, p.pending, w.day()), (0, 365, 0));
        let mut progress = w.advance_budgeted(0, 71).unwrap();
        let save = w.to_json().unwrap();
        let restored = World::from_json(&save).unwrap();
        assert_eq!(w.society(), restored.society());
        w = restored;
        while progress.pending > 0 {
            let remaining = progress.pending;
            progress = w.advance_budgeted(0, size).unwrap();
            assert_eq!(progress.advanced, remaining.min(size));
        }
        assert_eq!(w.hash().unwrap(), reference.hash().unwrap());
        assert_eq!(w.to_json().unwrap(), reference.to_json().unwrap());
    }
}
#[test]
fn local_contacts_and_ledgers_stay_bounded() {
    let mut w = World::autonomous(u64::MAX, FiveFounders);
    let mut total = 0;
    for _ in 0..365 {
        w.step().unwrap();
        let s = w.society().unwrap();
        total += s.messages.len() as u32;
        assert_eq!(s.message_count, total);
        assert!(s.messages.len() <= 10);
        for m in &s.minds {
            assert_eq!(m.decision.unwrap().day, w.day());
            assert!(m.history.entries.len() <= MEMORY_LIMIT);
            assert!(m.links.windows(2).all(|p| p[0].other < p[1].other));
            for other in m
                .links
                .iter()
                .map(|e| e.other)
                .chain(m.history.entries.iter().filter_map(|e| e.other))
            {
                assert!((1..=5).contains(&other) && other != m.id);
            }
        }
    }
    let data: serde_json::Value = serde_json::from_slice(&w.to_json().unwrap()).unwrap();
    for key in ["food", "water"] {
        let ledger = &data["state"][key];
        assert_eq!(ledger["consumed"], 1825);
        assert_eq!(
            ledger["wild"].as_u64().unwrap() + ledger["stock"].as_u64().unwrap(),
            100000 - 1825
        );
    }
}
#[test]
fn malformed_or_forged_state_is_rejected() {
    let mut w = scheduled();
    w.advance(90).unwrap();
    let save = w.to_json().unwrap();
    let mut data: serde_json::Value = serde_json::from_slice(&save).unwrap();
    data["state"]["society"]["minds"][0]["links"][0]["other"] = 999.into();
    assert!(World::from_json(&serde_json::to_vec(&data).unwrap()).is_err());
    let before = w.hash().unwrap();
    assert!(w.advance_budgeted(u32::MAX, 2).is_err());
    assert_eq!(w.hash().unwrap(), before);
}
#[test]
fn v2_extinction_and_ascension_halt_pending_work() {
    let mut drought = World::autonomous(1, Drought);
    let p = drought.advance_budgeted(10, 10).unwrap();
    assert_eq!((p.advanced, p.pending, drought.living()), (3, 0, 0));
    let mut w = World::autonomous(12345, FiveFounders);
    w.advance(ASCENSION_DAY - 1).unwrap();
    assert_eq!(w.living(), 5);
    w.step().unwrap();
    assert_eq!(
        (w.living(), w.counts().ascensions, w.counts().renewals),
        (0, 5, 1)
    );
    assert!(w.founders().iter().all(|f| f.guardian));
    assert_eq!(
        w.hash().unwrap(),
        World::replay(&w.to_json().unwrap())
            .unwrap()
            .hash()
            .unwrap()
    );
}

#[test]
fn annual_contact_rounds_share_both_sites_and_include_real_choices() {
    let mut w = World::autonomous(12345, FiveFounders);
    let mut sites = [false; 2];
    let mut agrees = 0;
    let mut declines = 0;
    let mut goals = std::collections::BTreeSet::new();
    for _ in 0..365 {
        w.step().unwrap();
        let society = w.society().unwrap();
        for message in &society.messages {
            match message.signal {
                Signal::Location(place) => sites[(place - 1) as usize] = true,
                Signal::Agree => agrees += 1,
                Signal::Decline => declines += 1,
                _ => {}
            }
        }
        for m in &society.minds {
            goals.insert(m.decision.unwrap().goal as u8);
        }
    }
    assert_eq!(sites, [true, true]);
    assert!(agrees > 0 && declines > 0);
    assert_eq!(goals.len(), 15);
}
