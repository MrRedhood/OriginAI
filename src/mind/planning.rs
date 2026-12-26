use super::{experience::Kind, Mind};
use crate::{Action, Error};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Goal {
    FindFood,
    FindWater,
    Rest,
    AvoidDanger,
    Recover,
    GatherSupplies,
    ImproveShelter,
    Cooperate,
    Explore,
    Learn,
    Prepare,
    Train,
    BuildBond,
    Contribute,
    PersonalProject,
}
use Goal::*;
const GOALS: [Goal; 15] = [
    FindFood,
    FindWater,
    Rest,
    AvoidDanger,
    Recover,
    GatherSupplies,
    ImproveShelter,
    Cooperate,
    Explore,
    Learn,
    Prepare,
    Train,
    BuildBond,
    Contribute,
    PersonalProject,
];
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Reply {
    Accepted,
    Negotiated,
    Postponed,
    Refused,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    Scarcity,
    Exhaustion,
    Threat,
    RememberedSite,
    MaintainingGoal,
    SocialOpportunity,
    Directive,
    Preference,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    pub day: u32,
    pub actor: u32,
    pub goal: Goal,
    pub priority: i32,
    pub purpose: Goal,
    pub review_day: u32,
    pub alternative: Goal,
    pub margin: i32,
    pub tenure: u8,
    pub reason: Reason,
    pub request: Option<Action>,
    pub reply: Option<Reply>,
    pub destination: u8,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Input {
    traits: [u8; 12],
    mood: [u8; 10],
    food: u8,
    water: u8,
    fatigue: u8,
    danger: u8,
    orchard: u8,
    spring: u8,
    failed_food: u8,
    failed_water: u8,
    social: u8,
    rejection: u8,
    shelter: u8,
    skill: u8,
    previous: u8,
    tenure: u8,
    directive: u8,
    partner: u8,
    noise: u8,
    purpose: u8,
}
#[repr(C)]
struct Choice {
    winner: i32,
    score: i32,
    alternative: i32,
    margin: i32,
    purpose: i32,
}
unsafe extern "C" {
    fn originai_plan_v2(input: Input) -> Choice;
}
#[derive(Clone, Copy)]
pub(super) struct Situation {
    pub day: u32,
    pub food: u8,
    pub water: u8,
    pub danger: u8,
    pub shelter: u8,
    pub partner: Option<u32>,
    pub order: Option<Action>,
    pub noise: u8,
}
impl Mind {
    pub(super) fn plan(&self, s: Situation) -> Result<Decision, Error> {
        let known = |place| {
            self.history
                .strength(Kind::Discovery, Some(place))
                .max(self.history.strength(Kind::Tip, Some(place)))
        };
        let prior = self.decision;
        let danger = s.danger.max(self.history.strength(Kind::Warning, None) / 2);
        let input = Input {
            traits: self.personality.inputs(),
            mood: self.emotions.inputs(),
            food: s.food,
            water: s.water,
            fatigue: self.fatigue,
            danger,
            orchard: known(1),
            spring: known(2),
            failed_food: self.history.strength(Kind::Empty, Some(1)),
            failed_water: self.history.strength(Kind::Empty, Some(2)),
            social: s
                .partner
                .and_then(|id| self.edge(id))
                .map_or(0, |e| e.affinity),
            rejection: self.history.strength(Kind::Rejected, None),
            shelter: s.shelter,
            skill: self.skill,
            previous: prior.map_or(15, |d| d.goal as u8),
            tenure: prior.map_or(0, |d| d.tenure),
            directive: match s.order {
                None => 0,
                Some(Action::Gather) => 1,
                Some(Action::Rest) => 2,
            },
            partner: s.partner.is_some().into(),
            noise: s.noise,
            purpose: prior
                .filter(|p| s.day < p.review_day)
                .map_or(15, |p| p.purpose as u8),
        };
        // SAFETY: ContextV2 is 40 copied bytes, ChoiceV2 five i32s. No Rust pointers leave this call.
        let choice = unsafe { originai_plan_v2(input) };
        let decode = |n: i32| GOALS.get(n as usize).copied().ok_or(Error::Module);
        let goal = decode(choice.winner)?;
        let alternative = decode(choice.alternative)?;
        let purpose = decode(choice.purpose)?;
        if !matches!(
            purpose,
            Prepare | Train | BuildBond | Contribute | PersonalProject
        ) {
            return Err(Error::Module);
        }
        let review_day = prior
            .filter(|p| p.purpose == purpose && p.review_day > s.day)
            .map_or(s.day + 30, |p| p.review_day);
        let scarce = s.food.min(s.water) < 5;
        if goal == alternative
            || !(0..=1000).contains(&choice.score)
            || !(0..=2000).contains(&choice.margin)
            || (scarce && !matches!(goal, FindFood | FindWater))
            || (matches!(goal, BuildBond | Cooperate) && s.partner.is_none())
        {
            return Err(Error::Module);
        }
        let tenure = prior
            .filter(|d| d.goal == goal)
            .map_or(1, |d| d.tenure.saturating_add(1).min(30));
        let destination = match goal {
            FindFood if input.orchard > 0 => 1,
            FindWater if input.spring > 0 => 2,
            Explore if input.orchard == 0 => 1,
            Explore => 2,
            _ => 0,
        };
        let reply = s.order.map(|a| match (a, goal) {
            (Action::Gather, FindFood | FindWater | GatherSupplies)
            | (Action::Rest, Rest | Recover) => Reply::Accepted,
            (Action::Rest, FindFood | FindWater) => Reply::Refused,
            (Action::Gather, Prepare | Contribute | Cooperate) => Reply::Negotiated,
            (_, AvoidDanger | Recover | Rest) => Reply::Postponed,
            _ => Reply::Refused,
        });
        let reason = if scarce {
            Reason::Scarcity
        } else if matches!(goal, Recover | Rest) {
            Reason::Exhaustion
        } else if goal == AvoidDanger {
            Reason::Threat
        } else if destination != 0 && goal != Explore {
            Reason::RememberedSite
        } else if reply == Some(Reply::Accepted) {
            Reason::Directive
        } else if matches!(goal, Cooperate | BuildBond) {
            Reason::SocialOpportunity
        } else if tenure > 1 {
            Reason::MaintainingGoal
        } else {
            Reason::Preference
        };
        Ok(Decision {
            day: s.day,
            actor: self.id,
            goal,
            priority: choice.score,
            purpose,
            review_day,
            alternative,
            margin: choice.margin,
            tenure,
            reason,
            request: s.order,
            reply,
            destination,
        })
    }
}
