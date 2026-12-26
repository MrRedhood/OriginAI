//! Persistent minds. Each micro-region in this slice contains five founders.
mod experience;
mod planning;
mod social;
use crate::{Action, Directive, Error, Event, Scenario, State};
use experience::shift;
pub use experience::{Emotions, History, Kind, Memory, Personality, MEMORY_LIMIT};
use planning::Situation;
pub use planning::{Decision, Goal, Reason, Reply};
use serde::{Deserialize, Serialize};
pub use social::{Message, Relationship, Signal};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mind {
    pub id: u32,
    pub personality: Personality,
    pub emotions: Emotions,
    pub history: History,
    pub links: Vec<Relationship>,
    pub decision: Option<Decision>,
    pub last_contact: u32,
    pub fatigue: u8,
    pub skill: u8,
    pub projects: u32,
    pub place: u8,
    pub assisted: bool,
    pub deferred: Option<Action>,
    pub last_adaptation: u32,
}
impl Mind {
    fn new(seed: u64, id: u32) -> Self {
        let personality = Personality::seeded(seed, id);
        Self {
            id,
            emotions: Emotions::initial(&personality),
            personality,
            history: History::default(),
            links: Vec::new(),
            decision: None,
            last_contact: 0,
            fatigue: 0,
            skill: 0,
            projects: 0,
            place: 0,
            assisted: false,
            deferred: None,
            last_adaptation: 0,
        }
    }
    fn record(&mut self, day: u32, kind: Kind, other: Option<u32>, site: u8) {
        self.history.remember(self.id, day, kind, other, site);
        self.emotions.react(kind, &self.personality);
        if day >= self.last_adaptation + 90
            && matches!(kind, Kind::Aid | Kind::Rejected)
            && self
                .history
                .entries
                .iter()
                .any(|e| e.kind == kind && e.other == other && e.occurrences >= 5)
        {
            let delta = if kind == Kind::Aid { 1 } else { -1 };
            shift(&mut self.personality.cooperation, delta);
            self.last_adaptation = day;
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Society {
    pub minds: [Mind; 5],
    pub messages: Vec<Message>,
    pub message_count: u32,
    pub shelter: u8,
    pub negotiated: u32,
    pub postponed: u32,
    pub pending: u32,
}
impl Society {
    pub(super) fn new(seed: u64) -> Self {
        Self {
            minds: std::array::from_fn(|i| Mind::new(seed, i as u32 + 1)),
            messages: Vec::new(),
            message_count: 0,
            shelter: 0,
            negotiated: 0,
            postponed: 0,
            pending: 0,
        }
    }
    pub(super) fn loss(&mut self, day: u32, dead: u32) {
        for m in &mut self.minds {
            if m.id != dead && m.edge(dead).is_some_and(|e| e.friendship >= 30) {
                m.record(day, Kind::Loss, Some(dead), m.place);
            }
        }
    }
    pub(super) fn act(
        &mut self,
        state: &mut State,
        orders: &[Directive],
        events: &mut Vec<Event>,
    ) -> Result<(), Error> {
        let day = state.day;
        let hazard = state.draw().is_multiple_of(7);
        let scarce = state.food.stock.min(state.water.stock) < 5;
        for (m, f) in self.minds.iter_mut().zip(&state.founders) {
            if !f.alive {
                continue;
            }
            m.history.decay();
            m.emotions
                .morning(&m.personality, scarce, day - m.last_contact > 2);
        }
        self.communicate(day, &state.founders, scarce, hazard);
        for i in 0..5 {
            let f = &state.founders[i];
            if !f.alive {
                continue;
            }
            let id = f.id;
            let partner = self
                .neighbor(i, &state.founders, day)
                .map(|j| self.minds[j].id);
            let m = &mut self.minds[i];
            let explicit = orders.iter().find(|d| d.founder == id).map(|d| d.action);
            let order = explicit.or(m.deferred.take());
            let danger = if hazard && (m.place != 0 || i == day as usize % 5) {
                90
            } else {
                0
            };
            let food = if f.hunger_days > 0 {
                0
            } else {
                state.food.stock.min(30) as u8
            };
            let water = if f.thirst_days > 0 {
                0
            } else {
                state.water.stock.min(30) as u8
            };
            let d = m.plan(Situation {
                day,
                food,
                water,
                danger,
                shelter: self.shelter,
                partner,
                order,
                noise: (state.draw() % 15) as u8,
            })?;
            if explicit.is_some() {
                match d.reply.ok_or(Error::Module)? {
                    Reply::Accepted => state.emit(events, Event::Accepted(id)),
                    Reply::Refused => state.emit(events, Event::Refused(id)),
                    Reply::Negotiated => self.negotiated += 1,
                    Reply::Postponed => {
                        self.postponed += 1;
                        m.deferred = order;
                    }
                }
            }
            m.decision = Some(d);
            m.place = d.destination;
            use Goal::*;
            match d.goal {
                Rest | Recover | AvoidDanger => {
                    shift(&mut m.fatigue, -(32 + i16::from(self.shelter / 5)));
                    shift(&mut m.emotions.stress, -4);
                    state.emit(events, Event::Rested(id));
                }
                FindFood | FindWater | GatherSupplies | Prepare | Cooperate => {
                    let site = if d.goal == FindWater || (d.goal != FindFood && water < food) {
                        2
                    } else {
                        1
                    };
                    let bonus = u32::from(m.assisted)
                        + u32::from(m.place == site)
                        + u32::from(m.skill >= 50);
                    let base = if hazard && m.place != 0 { 1 } else { 2 };
                    let food = state
                        .food
                        .transfer(base + u32::from(site == 1) * (1 + bonus));
                    let water = if state.scenario == Scenario::Drought {
                        0
                    } else {
                        state
                            .water
                            .transfer(base + u32::from(site == 2) * (1 + bonus))
                    };
                    let success = if site == 1 { food > 0 } else { water > 0 };
                    m.record(
                        day,
                        if success { Kind::Harvest } else { Kind::Empty },
                        None,
                        site,
                    );
                    shift(&mut m.fatigue, 12);
                    state.emit(
                        events,
                        Event::Gathered {
                            founder: id,
                            food,
                            water,
                        },
                    );
                }
                Explore => {
                    let found = m.place == 1 || state.scenario != Scenario::Drought;
                    m.record(
                        day,
                        if found { Kind::Discovery } else { Kind::Empty },
                        None,
                        m.place,
                    );
                    shift(&mut m.fatigue, if hazard { 25 } else { 14 });
                }
                ImproveShelter | Contribute => {
                    shift(&mut self.shelter, if d.goal == Contribute { 2 } else { 5 });
                    shift(&mut m.fatigue, 9);
                }
                Train | Learn => {
                    shift(&mut m.skill, if d.goal == Train { 4 } else { 2 });
                    shift(&mut m.fatigue, 5);
                }
                PersonalProject => {
                    m.projects += 1;
                    shift(&mut m.skill, 1);
                    shift(&mut m.emotions.happiness, 2);
                    shift(&mut m.fatigue, 7);
                }
                BuildBond => {
                    shift(&mut m.fatigue, -4);
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
