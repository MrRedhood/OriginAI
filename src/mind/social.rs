use super::{
    experience::{shift, Kind},
    Goal, Mind, Society,
};
use crate::Founder;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Relationship {
    pub other: u32,
    pub familiarity: u8,
    pub trust: u8,
    pub respect: u8,
    pub friendship: u8,
    pub rivalry: u8,
    pub cooperations: u32,
    pub conflicts: u32,
    pub affinity: u8,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Signal {
    Location(u8),
    Request,
    Offer,
    Warning,
    Lesson,
    Agree,
    Decline,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Message {
    pub day: u32,
    pub from: u32,
    pub to: u32,
    pub signal: Signal,
}

impl Mind {
    pub(super) fn edge(&self, id: u32) -> Option<&Relationship> {
        self.links.iter().find(|e| e.other == id)
    }
    fn interact(&mut self, day: u32, other: u32, kind: Kind, site: u8) {
        self.record(day, kind, Some(other), site);
        let p = &self.personality;
        let index = self
            .links
            .binary_search_by_key(&other, |e| e.other)
            .unwrap_or_else(|i| {
                self.links.insert(
                    i,
                    Relationship {
                        other,
                        familiarity: 0,
                        trust: p.trust_disposition / 2,
                        respect: 20,
                        friendship: 0,
                        rivalry: 0,
                        cooperations: 0,
                        conflicts: 0,
                        affinity: p.sociability / 3,
                    },
                );
                i
            });
        let e = &mut self.links[index];
        shift(&mut e.familiarity, 2);
        match kind {
            Kind::Aid => {
                e.cooperations += 1;
                shift(&mut e.trust, 2 + i16::from(p.trust_disposition / 40));
                shift(&mut e.respect, 3);
                shift(&mut e.rivalry, -1);
                if e.familiarity >= 8 {
                    shift(&mut e.friendship, 1 + i16::from(p.sociability / 50));
                }
            }
            Kind::Rejected => {
                e.conflicts += 1;
                shift(&mut e.trust, -3);
                shift(&mut e.rivalry, 1);
                shift(&mut e.friendship, -1);
            }
            _ => {
                shift(&mut e.respect, 2);
                shift(&mut e.trust, 1);
            }
        }
        e.affinity = ((u16::from(e.friendship) + u16::from(e.respect) + u16::from(e.trust)) / 3)
            .saturating_sub(u16::from(e.rivalry) / 2) as u8;
    }
    fn willing(&self, from: u32) -> bool {
        let standing = self
            .edge(from)
            .map_or(self.personality.trust_disposition, |e| e.trust);
        self.fatigue < 75
            && u16::from(self.personality.cooperation)
                + u16::from(self.personality.empathy)
                + u16::from(standing)
                > u16::from(self.personality.independence) + u16::from(self.emotions.stress) + 65
    }
}
impl Society {
    pub(super) fn neighbor(&self, i: usize, people: &[Founder; 5], day: u32) -> Option<usize> {
        (0..4)
            .map(|k| (i + 1 + (day as usize + k) % 4) % 5)
            .find(|&j| people[j].alive && self.minds[i].place == self.minds[j].place)
    }
    fn deliver(&mut self, day: u32, from: usize, to: usize, signal: Signal) {
        let source = self.minds[from].id;
        let target = self.minds[to].id;
        self.messages.push(Message {
            day,
            from: source,
            to: target,
            signal,
        });
        self.message_count += 1;
        let skill = self.minds[from].skill;
        let receiver = &mut self.minds[to];
        let site = receiver.place;
        receiver.last_contact = day;
        match signal {
            Signal::Location(p) => receiver.interact(day, source, Kind::Tip, p),
            Signal::Warning => receiver.interact(day, source, Kind::Warning, site),
            Signal::Lesson => {
                if receiver.skill < skill {
                    shift(&mut receiver.skill, 1);
                }
                receiver.interact(day, source, Kind::Lesson, site);
            }
            Signal::Request | Signal::Offer => {
                let accepts = receiver.willing(source);
                self.deliver(
                    day,
                    to,
                    from,
                    if accepts {
                        Signal::Agree
                    } else {
                        Signal::Decline
                    },
                );
            }
            Signal::Agree => {
                // Successful collaboration shares work. No inventory changes hands here.
                receiver.interact(day, source, Kind::Aid, site);
                self.minds[from].interact(day, target, Kind::Aid, site);
                let (helper, beneficiary) =
                    if self.messages[self.messages.len() - 2].signal == Signal::Offer {
                        (to, from)
                    } else {
                        (from, to)
                    };
                shift(&mut self.minds[beneficiary].fatigue, -10);
                shift(&mut self.minds[helper].fatigue, 4);
                self.minds[beneficiary].assisted = true;
            }
            Signal::Decline => receiver.interact(day, source, Kind::Rejected, site),
        }
    }
    pub(super) fn communicate(
        &mut self,
        day: u32,
        people: &[Founder; 5],
        scarce: bool,
        hazard: bool,
    ) {
        self.messages.clear();
        for m in &mut self.minds {
            m.assisted = false;
        }
        // At most one initial message and one immediate response per sender.
        for i in 0..5 {
            if !people[i].alive {
                continue;
            }
            let Some(j) = self.neighbor(i, people, day) else {
                continue;
            };
            let m = &self.minds[i];
            let disc = m
                .history
                .entries
                .iter()
                .rev()
                .find(|e| e.kind == Kind::Discovery && e.last + 1 == day);
            let signal = if hazard && i == day as usize % 5 {
                Signal::Warning
            } else if let Some(d) = disc {
                Signal::Location(d.place)
            } else if scarce || m.fatigue >= 68 {
                Signal::Request
            } else if m
                .decision
                .is_some_and(|d| matches!(d.goal, Goal::Cooperate | Goal::BuildBond))
                || self.minds[j].fatigue > 60
            {
                Signal::Offer
            } else if m.skill > self.minds[j].skill {
                Signal::Lesson
            } else if (day + m.id).is_multiple_of(5) {
                // Alternate known sites so a first discovery cannot permanently
                // crowd out a second one when the current contact is busy.
                let preferred = 1 + ((day / 5) % 2) as u8;
                let Some(e) = m
                    .history
                    .entries
                    .iter()
                    .filter(|e| e.kind == Kind::Discovery)
                    .min_by_key(|e| e.place != preferred)
                else {
                    continue;
                };
                Signal::Location(e.place)
            } else {
                continue;
            };
            self.minds[i].last_contact = day;
            self.deliver(day, i, j, signal);
        }
    }
}
