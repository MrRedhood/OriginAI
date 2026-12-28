//! Opt-in v4 spatial cognition. Old v3 worlds keep their exact behavior.
//! Rust validates C++ scores and owns all actual effects; each update is bounded.
use super::*;
const MAX_LINKS: usize = 8;
const PURPOSE_DAYS: u32 = 30;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpatialGoal {
    Food,
    Water,
    Recover,
    Shelter,
    Explore,
    Supplies,
    Study,
    Social,
    Help,
    Contribute,
    Travel,
    Rest,
}
const GOALS: [SpatialGoal; 12] = [
    SpatialGoal::Food,
    SpatialGoal::Water,
    SpatialGoal::Recover,
    SpatialGoal::Shelter,
    SpatialGoal::Explore,
    SpatialGoal::Supplies,
    SpatialGoal::Study,
    SpatialGoal::Social,
    SpatialGoal::Help,
    SpatialGoal::Contribute,
    SpatialGoal::Travel,
    SpatialGoal::Rest,
];
use SpatialGoal::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlanStatus {
    Active,
    Completed,
    Postponed,
    Abandoned,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DecisionCause {
    FoodScarcity,
    WaterScarcity,
    MedicalNeed,
    Weather,
    Fatigue,
    ExistingJourney,
    LocalOpportunity,
    Purpose,
    Preference,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialPlan {
    pub goal: SpatialGoal,
    pub alternative: SpatialGoal,
    pub cause: DecisionCause,
    pub score: i32,
    pub margin: i32,
    pub start_day: u32,
    pub evaluated_day: u32,
    pub target: Option<Position>,
    pub partner: Option<u64>,
    pub progress: u16,
    pub required: u16,
    pub attempts: u8,
    pub status: PlanStatus,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LongPurpose {
    pub goal: SpatialGoal,
    pub start_day: u32,
    pub review_day: u32,
    pub progress: u16,
    pub required: u16,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SocialEdge {
    pub peer: u64,
    pub familiarity: u8,
    pub trust: u8,
    pub friendship: u8,
    pub respect: u8,
    pub cooperation: u16,
    pub conflicts: u16,
    pub rivalry: u8,
    pub last_contact: u32,
    pub death_known: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SocialOutcome {
    Observed,
    Lesson,
    Aid,
    Refusal,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SocialEvent {
    pub day: u32,
    pub peer: u64,
    pub outcome: SocialOutcome,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CognitionV4 {
    pub plan: Option<SpatialPlan>,
    pub last_completed: Option<SpatialPlan>,
    pub last_interrupted: Option<SpatialPlan>,
    pub purpose: Option<LongPurpose>,
    /// Opt-in progress watermark at the last long-purpose review.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purpose_checkpoint: Option<u16>,
    pub relationships: Vec<SocialEdge>,
    pub recent_social: Option<SocialEvent>,
    pub last_adaptation: u32,
    pub last_death: Option<u64>,
    pub plan_switches: u32,
    pub failed_goal: Option<SpatialGoal>,
    pub retry_after: u32,
    pub migration: Option<MigrationV4>,
    pub migration_offer: Option<MigrationOffer>,
    pub known_settlements: Vec<u64>,
    pub tier: SimulationTier,
    pub tier_transitions: u32,
}
fn plus(x: &mut u8, n: u8) {
    *x = x.saturating_add(n).min(100);
}
impl CognitionV4 {
    fn bounds(&self, owner: u64, latest: u32, w: &WorldV3) -> bool {
        let peer_ok = |id: u64| id != owner && w.entities.contains_key(&id);
        let plan_valid = |p: SpatialPlan| {
            p.start_day <= p.evaluated_day
                && p.evaluated_day <= latest
                && p.goal != p.alternative
                && (-500..=1200).contains(&p.score)
                && (0..=2000).contains(&p.margin)
                && p.required == plan_work(p.goal)
                && p.progress <= p.required
                && p.attempts <= 3
                && (p.status == PlanStatus::Completed) == (p.progress == p.required)
                && p.target.is_none_or(Position::valid)
                && p.partner.is_none_or(peer_ok)
        };
        self.last_adaptation <= latest
            && self.retry_after <= latest.saturating_add(7)
            && self
                .last_death
                .is_none_or(|id| peer_ok(id) && w.entities[&id].life != Life::Alive)
            && self.relationships.len() <= MAX_LINKS
            && self.relationships.iter().enumerate().all(|(i, e)| {
                peer_ok(e.peer)
                    && (!e.death_known || w.entities[&e.peer].life != Life::Alive)
                    && e.last_contact <= latest
                    && [e.familiarity, e.trust, e.friendship, e.respect, e.rivalry]
                        .into_iter()
                        .all(|v| v <= 100)
                    && !self.relationships[..i].iter().any(|p| p.peer == e.peer)
            })
            && self
                .recent_social
                .is_none_or(|e| e.day <= latest && peer_ok(e.peer))
            && self.purpose_checkpoint.is_none_or(|n| {
                w.spatial_version() == 20 && n <= self.purpose.map_or(0, |p| p.progress)
            })
            && self.purpose.is_none_or(|p| {
                matches!(p.goal, Supplies | Study | Social | Explore | Contribute)
                    && p.start_day <= latest
                    && (p.review_day == p.start_day.saturating_add(PURPOSE_DAYS)
                        || (self.purpose_checkpoint.is_some()
                            && p.review_day > p.start_day.saturating_add(PURPOSE_DAYS)
                            && p.review_day <= latest.saturating_add(PURPOSE_DAYS)
                            && p.review_day <= p.start_day.saturating_add(365)))
                    && p.required == purpose_work(p.goal)
                    && p.progress <= p.required
            })
            && self.plan.is_none_or(plan_valid)
            && self
                .last_completed
                .is_none_or(|p| plan_valid(p) && p.status == PlanStatus::Completed)
            && self.last_interrupted.is_none_or(|p| {
                plan_valid(p) && matches!(p.status, PlanStatus::Postponed | PlanStatus::Abandoned)
            })
    }
    fn edge(&self, peer: u64) -> Option<&SocialEdge> {
        self.relationships.iter().find(|x| x.peer == peer)
    }
    fn event(&mut self, peer: u64, day: u32, kind: SocialOutcome, initial: u8) {
        let idx = if let Some(i) = self.relationships.iter().position(|x| x.peer == peer) {
            i
        } else {
            if self.relationships.len() == MAX_LINKS {
                let (i, weak) = self
                    .relationships
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, e)| {
                        (
                            u16::from(e.friendship) + u16::from(e.familiarity) + u16::from(e.trust),
                            e.last_contact,
                            e.peer,
                        )
                    })
                    .expect("bounded");
                // Protect established important relationships from routine encounters.
                if weak.friendship >= 70 && weak.familiarity >= 70 {
                    return;
                }
                self.relationships.remove(i);
            }
            self.relationships.push(SocialEdge {
                peer,
                familiarity: 0,
                trust: initial,
                friendship: 0,
                respect: 0,
                cooperation: 0,
                conflicts: 0,
                rivalry: 0,
                last_contact: day,
                death_known: false,
            });
            self.relationships.len() - 1
        };
        let e = &mut self.relationships[idx];
        if e.last_contact != day || e.familiarity == 0 {
            plus(&mut e.familiarity, 1);
        }
        e.last_contact = day;
        match kind {
            SocialOutcome::Observed => (),
            SocialOutcome::Lesson => {
                plus(&mut e.trust, 2);
                plus(&mut e.respect, 2);
                e.cooperation = e.cooperation.saturating_add(1);
                if e.cooperation.is_multiple_of(3) {
                    plus(&mut e.friendship, 1);
                }
            }
            SocialOutcome::Aid => {
                plus(&mut e.trust, 3);
                plus(&mut e.friendship, 2);
                plus(&mut e.respect, 1);
                e.cooperation = e.cooperation.saturating_add(1);
            }
            SocialOutcome::Refusal => {
                e.trust = e.trust.saturating_sub(1);
                e.conflicts = e.conflicts.saturating_add(1);
                plus(&mut e.rivalry, 1);
            }
        }
        if kind != SocialOutcome::Observed
            || self
                .recent_social
                .is_none_or(|e| e.day != day || e.outcome == SocialOutcome::Observed)
        {
            self.recent_social = Some(SocialEvent {
                day,
                peer,
                outcome: kind,
            });
        }
    }
}
fn plan_work(g: SpatialGoal) -> u16 {
    match g {
        Food | Water => 4,
        Shelter | Explore | Travel => 3,
        _ => 1,
    }
}
fn purpose_work(g: SpatialGoal) -> u16 {
    match g {
        Supplies => 6,
        Study => 10,
        Social => 8,
        Explore => 12,
        Contribute => 12,
        _ => 1,
    }
}
#[repr(C)]
struct Context {
    traits: [u8; 12],
    mood: [u8; 10],
    food: u8,
    water: u8,
    health: u8,
    fatigue: u8,
    injury: u8,
    illness: u8,
    danger: u8,
    skill: u8,
    shelter: u8,
    home: u8,
    partner: u8,
    generosity: u8,
    trust: u8,
    project: u8,
    route: u8,
    previous: u8,
    tenure: u8,
    purpose: u8,
    noise: u8,
    camp_reserve_pressure: u8,
    eligible: [u8; 12],
}
#[repr(C)]
struct Choice {
    goal: i32,
    runner_up: i32,
    score: i32,
    margin: i32,
}
unsafe extern "C" {
    fn originai_spatial_utility_v4(x: Context) -> Choice;
}
fn choose(x: Context) -> Option<(SpatialGoal, SpatialGoal, i32, i32)> {
    let eligible = x.eligible;
    // SAFETY: fixed 54 copied bytes, four i32 results; native function noexcept.
    let r = unsafe { originai_spatial_utility_v4(x) };
    let goal = *GOALS.get(usize::try_from(r.goal).ok()?)?;
    let alt = *GOALS.get(usize::try_from(r.runner_up).ok()?)?;
    if goal == alt
        || eligible[goal as usize] != 1
        || eligible[alt as usize] != 1
        || !(-500..=1200).contains(&r.score)
        || !(0..=2000).contains(&r.margin)
    {
        return None;
    }
    Some((goal, alt, r.score, r.margin))
}
pub(super) fn is_false(v: &bool) -> bool {
    !*v
}

impl Entity {
    pub fn cognition_v4(&self) -> Option<&CognitionV4> {
        self.cognition_v4.as_ref()
    }
}
impl WorldV3 {
    /// Let an adult keep unfinished work through reviews while making progress.
    /// Survival decisions, voluntary labor and travel retain their normal priority.
    pub fn set_purpose_continuity(&mut self, actor: u64, enabled: bool) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.pending_days != 0 {
            return Err(V3Error::Busy);
        }
        if self.spatial_version() != 20 {
            return Err(V3Error::Invalid);
        }
        let e = self.entities.get_mut(&actor).ok_or(V3Error::Invalid)?;
        if e.life != Life::Alive || e.age_years < 18 || e.species != SpeciesId::Human {
            return Err(V3Error::Invalid);
        }
        let c = e.cognition_v4.as_mut().ok_or(V3Error::Invalid)?;
        if enabled {
            c.purpose_checkpoint.get_or_insert(0);
        } else if c.purpose_checkpoint.take().is_some() {
            if let Some(p) = &mut c.purpose {
                p.review_day = p.start_day + PURPOSE_DAYS;
            }
        }
        Ok(())
    }

    pub fn spatial_version(&self) -> u32 {
        if self.soil_v20.is_some() {
            20
        } else if self.proficiency_v19.is_some() {
            19
        } else if self.demand_cargo_v18.is_some() {
            18
        } else if self.diffusion_v17.is_some() {
            17
        } else if self.shelter_v16.is_some() {
            16
        } else if self.rations_v15.is_some() {
            15
        } else if self.auto_barter_v14.is_some() {
            14
        } else if self.medical_aid_v13.is_some() {
            13
        } else if self.inundation_v12.is_some() {
            12
        } else if self.settlement_autonomy_v11.is_some() {
            11
        } else if self.cargo_v10.is_some() {
            10
        } else if self.resilience_v9.is_some() {
            9
        } else if self.science_v8.is_some() {
            8
        } else if self.governance_v7.is_some() {
            7
        } else if self.economy_v6.is_some() {
            6
        } else if self.humans_v5.is_some() {
            5
        } else if self.cognition_v4 {
            4
        } else {
            3
        }
    }
    /// Explicit boundary upgrade. No prior positions, resources, memories or pending days are changed.
    pub fn enable_v4(&mut self) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.cognition_v4 {
            return Ok(());
        }
        let tasks = self.init_tasks_v4()?;
        for e in self.entities.values_mut() {
            e.cognition_v4 = Some(CognitionV4::default());
        }
        self.tasks_v4 = Some(tasks);
        self.aggregation_v4 = Some(AggregationV4::default());
        self.cognition_v4 = true;
        Ok(())
    }
    pub fn canonical_v4(seed: u64) -> Self {
        let mut w = Self::canonical(seed);
        w.enable_v4().expect("arrival");
        w
    }
    pub fn synthetic_region_v4(seed: u64, count: usize) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region(seed, count)?;
        w.enable_v4()?;
        Ok(w)
    }
    pub(super) fn validate_v4(&self, latest: u32) -> bool {
        self.entities.values().all(|e| match &e.cognition_v4 {
            Some(c) => {
                self.cognition_v4
                    && c.bounds(e.id, latest, self)
                    && self.validate_migration_v4(e.id, latest)
            }
            None => !self.cognition_v4,
        })
    }
    pub(super) fn social_event_v4(&mut self, actor: u64, peer: u64, day: u32, kind: SocialOutcome) {
        if !self.cognition_v4 {
            return;
        }
        let e = self.entities.get_mut(&actor).expect("valid actor");
        let initial = e.mind.personality().trust_disposition;
        e.cognition_v4
            .as_mut()
            .expect("v4 initialized")
            .event(peer, day, kind, initial);
        // Genuine interaction can influence directed social memory and personality.
        // Stable normal mood remains in SpatialMind; no invented romance or violence.
        e.mind.record_social_v4(actor, peer, day, kind);
        let c = e.cognition_v4.as_mut().expect("v4 initialized");
        if day >= c.last_adaptation.saturating_add(90) {
            if let Some(edge) = c.edge(peer) {
                if edge.cooperation >= 5 || edge.conflicts >= 5 {
                    let delta = if edge.cooperation > edge.conflicts {
                        1
                    } else {
                        -1
                    };
                    e.mind.adapt_cooperation_v4(delta);
                    c.last_adaptation = day;
                }
            }
        }
        self.record_culture_v7(actor, peer, day, kind);
    }
    pub(super) fn cognitive_v4(
        &mut self,
        actor: u64,
        day: u32,
        missing: Option<Resource>,
        peer: Option<u64>,
    ) {
        if self.expedition_active_v8(actor) || self.cargo_active_v10(actor) {
            return;
        }
        let before = &self.entities[&actor];
        let pos = before.position;
        let weather = weather_for(self.seed, pos.chunk(), day);
        let home = self
            .memberships
            .get(&actor)
            .and_then(|id| self.settlements.get(id));
        let shelter = home.is_some_and(|s| self.shelter_destination_v16(s.id(), day));
        let home_pos = home
            .filter(|s| self.shelter_destination_v16(s.id(), day))
            .map(Settlement::position);
        let project = home.is_some_and(|s| s.position() == pos && s.project().is_some())
            || self.has_processing_v6(actor)
            || self.has_research_v8(actor)
            || self.has_science_agenda_v8(actor)
            || self.has_cleanup_v9(actor);
        let danger = (u16::from(weather.exposure_damage(false)) * 14
            + if weather.storm { 28 } else { 0 })
        .min(100) as u8;
        let p = before.mind.personality();
        let c = before.cognition_v4.as_ref().expect("v4 initialized");
        let generosity = peer.is_some_and(|id| {
            let other = &self.entities[&id];
            (before.inventory(Resource::Food) > 2 && other.inventory(Resource::Food) == 0)
                || (before.inventory(Resource::Water) > 2 && other.inventory(Resource::Water) == 0)
        });
        let mut purpose = c
            .purpose
            .filter(|x| day < x.review_day && x.progress < x.required);
        let mut watermark = c.purpose_checkpoint;
        if let (Some(n), Some(mut previous)) = (watermark, c.purpose) {
            if day >= previous.review_day
                && previous.progress > n
                && previous.progress < previous.required
                && day.saturating_sub(previous.start_day) <= 365 - PURPOSE_DAYS
            {
                previous.review_day = day + PURPOSE_DAYS;
                watermark = Some(previous.progress);
                purpose = Some(previous);
            }
        }
        if purpose.is_none() {
            if watermark.is_some() {
                watermark = Some(0);
            }
            let choices = [
                (Supplies, p.patience as u16 + p.adaptability as u16),
                (Study, p.curiosity as u16 + p.ambition as u16),
                (Social, p.sociability as u16 + p.empathy as u16),
                (Explore, p.courage as u16 + p.risk_tolerance as u16),
                (Contribute, p.cooperation as u16 + p.ambition as u16),
            ];
            let goal = choices
                .into_iter()
                .filter(|(g, _)| *g != Contribute || home.is_some())
                .filter(|(g, _)| {
                    watermark.is_none()
                        || match g {
                            Study => {
                                before.mind.skill() < 100 && !before.mind.knowledge().is_empty()
                            }
                            Social => peer.is_some(),
                            Contribute => project,
                            Explore => danger < 45,
                            _ => true,
                        }
                })
                .max_by_key(|(g, v)| {
                    let mut value = *v;
                    if watermark.is_some() {
                        if c.purpose.is_some_and(|old| old.goal == *g) {
                            value = value.saturating_sub(100);
                        }
                        let variation = mix(self.seed
                            ^ actor.rotate_left(23)
                            ^ u64::from(day)
                            ^ (*g as u64).rotate_left(37))
                            % 25;
                        value += variation as u16;
                    }
                    (value, std::cmp::Reverse(*g as u8))
                })
                .expect("nonempty")
                .0;
            purpose = Some(LongPurpose {
                goal,
                start_day: day,
                review_day: day + PURPOSE_DAYS,
                progress: 0,
                required: purpose_work(goal),
            });
        }
        let old = c.plan.filter(|p| p.status == PlanStatus::Active);
        let mut eligible = [1u8; 12];
        for (g, allowed) in [
            (Food, before.inventory(Resource::Food) == 0),
            (Water, before.inventory(Resource::Water) == 0),
            (
                Shelter,
                home_pos.is_some_and(|h| {
                    h != pos || danger >= 45 || before.health < 60 || before.fatigue >= 82
                }),
            ),
            (Social, peer.is_some()),
            (Help, generosity),
            (Contribute, project),
            (Travel, before.destination.is_some()),
            (Study, before.mind.skill() < 100),
        ] {
            eligible[g as usize] = u8::from(allowed);
        }
        if c.retry_after > day {
            if let Some(g) = c.failed_goal {
                if !matches!(g, Food | Water | Recover | Rest) {
                    eligible[g as usize] = 0;
                }
            }
        }
        // On focused days, defer competing leisure plans. The native scorer
        // can still choose meals, safety, rest, aid and existing journeys.
        if let (Some(_), Some(intent)) = (watermark, purpose) {
            let attention = mix(self.seed ^ actor.rotate_left(11) ^ u64::from(day)) % 100;
            if eligible[intent.goal as usize] != 0
                && attention < 40 + u64::from(p.patience) / 2
                && before.destination.is_none()
                && danger < 45
                && before.health >= 60
                && before.fatigue < 70
            {
                for candidate in [Study, Social, Explore, Contribute, Supplies] {
                    if candidate != intent.goal {
                        eligible[candidate as usize] = 0;
                    }
                }
            }
        }
        let x = Context {
            traits: before.mind.personality().inputs(),
            mood: before.mind.emotions().inputs(),
            food: before.inventory(Resource::Food).min(100) as u8,
            water: before.inventory(Resource::Water).min(100) as u8,
            health: before.health,
            fatigue: before.fatigue,
            injury: before.medical.injury(),
            illness: before.medical.illness(),
            danger,
            skill: before.mind.skill(),
            shelter: u8::from(shelter),
            home: u8::from(home_pos.is_some()),
            partner: u8::from(peer.is_some()),
            generosity: u8::from(generosity),
            trust: peer.and_then(|id| c.edge(id)).map_or(0, |e| e.trust),
            project: u8::from(project),
            route: u8::from(before.destination.is_some()),
            previous: old.map_or(12, |p| p.goal as u8),
            tenure: old.map_or(0, |p| day.saturating_sub(p.start_day).min(30) as u8),
            purpose: purpose.map_or(12, |p| p.goal as u8),
            noise: (mix(self.seed ^ actor.rotate_left(9) ^ u64::from(day)) % 12) as u8,
            camp_reserve_pressure: self.camp_reserve_pressure(actor, day),
            eligible,
        };
        // Invalid native results are not authoritative; safe Rust recovery fallback.
        let (goal, alternative, score, margin) = choose(x).unwrap_or((Rest, Recover, 0, 0));
        let cause = match goal {
            Food => DecisionCause::FoodScarcity,
            Water => DecisionCause::WaterScarcity,
            Recover => DecisionCause::MedicalNeed,
            Shelter => DecisionCause::Weather,
            Rest => DecisionCause::Fatigue,
            Travel => DecisionCause::ExistingJourney,
            Social | Help | Contribute => DecisionCause::LocalOpportunity,
            _ if purpose.is_some_and(|p| p.goal == goal) => DecisionCause::Purpose,
            _ => DecisionCause::Preference,
        };
        let mut plan = old.filter(|p| p.goal == goal).unwrap_or(SpatialPlan {
            goal,
            alternative,
            cause,
            score,
            margin,
            start_day: day,
            evaluated_day: day,
            target: None,
            partner: None,
            progress: 0,
            required: plan_work(goal),
            attempts: 0,
            status: PlanStatus::Active,
        });
        plan.evaluated_day = day;
        plan.alternative = alternative;
        plan.cause = cause;
        plan.score = score;
        plan.margin = margin;
        let success;
        let mut failure = false;
        let mut complete = false;
        match goal {
            Food | Water => {
                let r = if goal == Food {
                    Resource::Food
                } else {
                    Resource::Water
                };
                // The daily loop records only the first missing resource (food first).
                // Water can also be empty when the planner chooses it over food.
                let depleted = self.camp_reserves()
                    && (missing == Some(r)
                        || (missing == Some(Resource::Food) && r == Resource::Water))
                    && self
                        .chunks
                        .get(&pos.chunk().key())
                        .is_some_and(|c| c.available[r.index()] == 0);
                let target = old
                    .filter(|p| p.goal == goal && p.target == before.destination)
                    .and_then(|p| p.target)
                    .filter(|t| !depleted || t.chunk() != pos.chunk())
                    .or_else(|| self.resource_destination_v4(actor, pos, r, depleted));
                plan.target = target;
                success = target.is_some_and(|t| self.install_v4_route(actor, t));
                failure = !success;
            }
            Recover | Rest => {
                let e = self.entities.get_mut(&actor).expect("live");
                e.route.clear();
                e.destination = None;
                success = true;
                complete = true;
            }
            Shelter => {
                plan.target = home_pos;
                success = home_pos.is_some_and(|h| self.install_v4_route(actor, h));
                failure = !success;
                complete = home_pos == Some(pos);
            }
            Explore => {
                // Stable bounded neighboring route, with risk preference and genuinely unobserved terrain cells.
                let destination = before
                    .destination
                    .or_else(|| self.explore_target_v4(actor, day));
                plan.target = destination;
                success = destination.is_some_and(|t| self.install_v4_route(actor, t));
                failure = !success;
            }
            Supplies => {
                let e = &self.entities[&actor];
                let r = if e.inventory(Resource::Water) < e.inventory(Resource::Food) {
                    Resource::Water
                } else {
                    Resource::Food
                };
                // If a local supply task exists, consent/lease and acquire/deliver stages own this action.
                if self.has_supply_v4(actor) {
                    success = true;
                } else {
                    let units = self.supplies_batch(actor, r, day);
                    success = match self.gather_at_day(actor, r, units, day) {
                        Ok(()) => true,
                        Err(V3Error::Insufficient) if units > 1 => {
                            self.gather_at_day(actor, r, 1, day).is_ok()
                        }
                        Err(_) => false,
                    };
                    complete = success;
                    failure = !success;
                }
            }
            Study => {
                let e = self.entities.get_mut(&actor).expect("live");
                // Actual repeated practice using learned environmental facts, never invented technology.
                success = !e.mind.knowledge().is_empty();
                if success {
                    e.mind.practice_v4();
                }
                complete = success;
                failure = !success;
            }
            Social => {
                plan.partner = peer;
                success = peer.is_some();
                if let Some(peer) = peer {
                    self.social_event_v4(actor, peer, day, SocialOutcome::Observed);
                }
                complete = success;
                failure = !success;
            }
            Help => {
                plan.partner = peer;
                if let Some(peer) = peer {
                    let r = if self.entities[&peer].inventory(Resource::Food) == 0
                        && self.entities[&actor].inventory(Resource::Food) > 2
                    {
                        Resource::Food
                    } else {
                        Resource::Water
                    };
                    // A voluntary one-unit aid event; local, owned and capacity checked.
                    success = self.aid_v4(actor, peer, r, day);
                } else {
                    success = false;
                }
                complete = success;
                failure = !success;
            }
            Contribute => {
                // Construction labor at end of actor step is still independently consented.
                // Do not award progress here until actual work succeeds.
                success = project;
                failure = !success;
            }
            Travel => {
                plan.target = before.destination;
                success = plan.target.is_some();
                failure = !success;
            }
        }
        if !success && missing == Some(Resource::Medicine) && goal == Recover {
            complete = false;
        }
        let interrupted = old.filter(|p| p.goal != goal).map(|mut p| {
            p.status = PlanStatus::Postponed;
            p.evaluated_day = day;
            p
        });
        if matches!(goal, Food | Water | Shelter | Explore | Travel) && success {
            if old.is_some_and(|p| p.goal == goal && p.target != plan.target) {
                plan.progress = 0;
                plan.attempts = 0;
            }
            plan.progress = plan.progress.max(1);
        }
        if complete {
            plan.progress = plan.required;
            plan.status = PlanStatus::Completed;
        } else if failure {
            plan.attempts = plan.attempts.saturating_add(1).min(3);
            if plan.attempts >= 3 {
                plan.status = PlanStatus::Abandoned;
            } else {
                plan.status = PlanStatus::Active;
            }
        }
        let e = self.entities.get_mut(&actor).expect("live");
        if matches!(plan.status, PlanStatus::Completed | PlanStatus::Abandoned) {
            e.mind.react_goal_v4(plan.status == PlanStatus::Completed);
        }
        let c = e.cognition_v4.as_mut().expect("v4");
        if let Some(old) = interrupted {
            c.last_interrupted = Some(old);
            c.plan_switches = c.plan_switches.saturating_add(1);
        }
        if plan.status == PlanStatus::Completed {
            c.last_completed = Some(plan);
        }
        if plan.status == PlanStatus::Abandoned {
            c.last_interrupted = Some(plan);
            c.failed_goal = Some(goal);
            c.retry_after = day + 7;
        }
        if complete && purpose.is_some_and(|p| p.goal == goal) {
            let p = purpose.as_mut().unwrap();
            p.progress = (p.progress + 1).min(p.required);
        }
        c.purpose_checkpoint = watermark;
        c.purpose = purpose;
        c.plan = Some(plan);
    }
    pub(super) fn complete_supply_plan_v4(&mut self, actor: u64, day: u32) {
        let e = self.entities.get_mut(&actor).expect("worker");
        let c = e.cognition_v4.as_mut().expect("v4");
        if let Some(p) = &mut c.plan {
            if p.status == PlanStatus::Active && matches!(p.goal, Supplies | Contribute) {
                p.progress = p.required;
                p.status = PlanStatus::Completed;
                p.evaluated_day = day;
                c.last_completed = Some(*p);
                if let Some(purpose) = &mut c.purpose {
                    if purpose.goal == p.goal {
                        purpose.progress = (purpose.progress + 1).min(purpose.required);
                    }
                }
                e.mind.react_goal_v4(true);
            }
        }
    }
    fn resource_destination_v4(
        &self,
        actor: u64,
        pos: Position,
        r: Resource,
        depleted: bool,
    ) -> Option<Position> {
        let e = &self.entities[&actor];
        e.mind
            .knowledge()
            .iter()
            .filter(|f| {
                f.kind == FactKind::Resource(r)
                    && f.position != pos
                    && (!depleted || f.position.chunk() != pos.chunk())
                    && pos.distance(f.position) <= ROUTE_LIMIT as u32
            })
            .min_by_key(|f| (pos.distance(f.position), u8::MAX - f.confidence, f.position))
            .map(|f| f.position)
            .or_else(|| {
                if depleted {
                    self.search_beyond_chunk(actor, pos)
                } else {
                    self.explore_target_v4(actor, e.last_update + 1)
                }
            })
    }

    // Probe only the four cardinal exits. Rank by distance, breaking ties
    // per actor to avoid directing an entire group to the same border.
    // No stock or other actors' knowledge is consulted beyond the boundary.
    fn search_beyond_chunk(&self, actor: u64, pos: Position) -> Option<Position> {
        let x = pos.x.div_euclid(CHUNK_SIDE) * CHUNK_SIDE;
        let y = pos.y.div_euclid(CHUNK_SIDE) * CHUNK_SIDE;
        let exits = [
            Position { x: x - 1, ..pos },
            Position {
                x: x + CHUNK_SIDE,
                ..pos
            },
            Position { y: y - 1, ..pos },
            Position {
                y: y + CHUNK_SIDE,
                ..pos
            },
        ];
        let start = (mix(self.seed ^ actor ^ pos.chunk().key()) % 4) as usize;
        (0..4)
            .map(|i| exits[(start + i) % 4])
            .filter(|t| t.valid() && terrain_for(self.seed, t.chunk()).travel_cost().is_some())
            .min_by_key(|t| pos.distance(*t))
    }
    fn explore_target_v4(&self, actor: u64, day: u32) -> Option<Position> {
        let e = &self.entities[&actor];
        let p = e.mind.personality();
        let start = (mix(self.seed ^ actor ^ u64::from(day)) % 4) as usize;
        let step = 1 + i32::from(
            (u16::from(p.curiosity) + u16::from(p.risk_tolerance) + u16::from(p.courage)) / 100,
        );
        let choices = e.position.neighbors();
        (0..4)
            .map(|i| choices[(start + i) % 4])
            .map(|n| Position {
                x: e.position.x + (n.x - e.position.x) * step,
                y: e.position.y + (n.y - e.position.y) * step,
            })
            .filter(|t| t.valid() && terrain_for(self.seed, t.chunk()).travel_cost().is_some())
            .find(|t| !weather_for(self.seed, t.chunk(), day).storm || p.risk_tolerance >= 70)
    }
    fn install_v4_route(&mut self, actor: u64, target: Position) -> bool {
        let e = &self.entities[&actor];
        if e.destination == Some(target) || e.position == target {
            return true;
        }
        let Ok(route) = self.route(e.position, target) else {
            return false;
        };
        let e = self.entities.get_mut(&actor).expect("live");
        e.destination = route.back().copied();
        e.route = route;
        true
    }
    fn aid_v4(&mut self, a: u64, b: u64, r: Resource, day: u32) -> bool {
        let x = &self.entities[&a];
        let y = &self.entities[&b];
        if x.position != y.position
            || x.life != Life::Alive
            || y.life != Life::Alive
            || x.inventory(r) <= 2
            || y.inventory(r) > 0
            || self.inventory_space_v6(b) == 0
        {
            return false;
        }
        let p = x.mind.personality();
        let roll = mix(self.seed ^ a.rotate_left(9) ^ b ^ u64::from(day)) % 100;
        if roll
            >= u64::from(
                (u16::from(p.cooperation) + u16::from(p.empathy)) / 2
                    + self.culture_bonus_v7(a, PracticeV7::ReciprocalAid),
            )
            .min(100)
        {
            self.social_event_v4(b, a, day, SocialOutcome::Refusal);
            return false;
        }
        self.entities.get_mut(&a).unwrap().inventory[r.index()] -= 1;
        self.entities.get_mut(&b).unwrap().inventory[r.index()] += 1;
        self.social_event_v4(a, b, day, SocialOutcome::Aid);
        self.social_event_v4(b, a, day, SocialOutcome::Aid);
        true
    }
    /// Actual available owned food/water after survival gathering and before
    /// consumption can finish a previously reached resource-seeking objective.
    pub(super) fn v4_resource_recovered(&mut self, actor: u64, day: u32) {
        if !self.cognition_v4 {
            return;
        }
        let e = self.entities.get_mut(&actor).expect("live");
        let c = e.cognition_v4.as_mut().expect("v4");
        if let Some(p) = &mut c.plan {
            let r = match p.goal {
                Food => Resource::Food,
                Water => Resource::Water,
                _ => return,
            };
            if p.status == PlanStatus::Active
                && p.progress == 3
                && p.target == Some(e.position)
                && e.inventory[r.index()] > 0
            {
                p.progress = p.required;
                p.status = PlanStatus::Completed;
                p.evaluated_day = day;
                c.last_completed = Some(*p);
                if let Some(purpose) = &mut c.purpose {
                    if purpose.goal == p.goal {
                        purpose.progress = (purpose.progress + 1).min(purpose.required);
                    }
                }
                e.mind.react_goal_v4(true);
            }
        }
    }
    pub(super) fn v4_post_step(&mut self, actor: u64, day: u32, old: Position, worked: bool) {
        if !self.cognition_v4 {
            return;
        }
        let e = self.entities.get_mut(&actor).expect("actor");
        let c = e.cognition_v4.as_mut().expect("v4");
        if day.is_multiple_of(30) {
            for edge in &mut c.relationships {
                if day.saturating_sub(edge.last_contact) >= 30 {
                    edge.familiarity = edge.familiarity.saturating_sub(1);
                    if edge.friendship < 60 {
                        edge.trust = edge.trust.saturating_sub(1);
                    }
                }
            }
        }
        if let Some(plan) = &mut c.plan {
            if plan.status == PlanStatus::Active {
                let moved = old != e.position;
                let arrived = plan.target == Some(e.position) && moved;
                if matches!(plan.goal, Food | Water | Shelter | Explore | Travel) && moved {
                    plan.progress = plan.progress.max(2).min(plan.required - 1);
                }
                if matches!(plan.goal, Food | Water) && arrived {
                    plan.progress = 3;
                }
                let completed = match plan.goal {
                    Shelter | Explore | Travel => arrived,
                    Contribute => worked,
                    _ => false,
                };
                if completed {
                    plan.progress = plan.required;
                    plan.status = PlanStatus::Completed;
                    plan.evaluated_day = day;
                    c.last_completed = Some(*plan);
                    e.mind.react_goal_v4(true);
                    if let Some(p) = &mut c.purpose {
                        if p.goal == plan.goal {
                            p.progress = (p.progress + 1).min(p.required);
                        }
                    }
                }
            }
        }
        let peers: Vec<u64> = c
            .relationships
            .iter()
            .filter(|p| (p.friendship >= 20 || p.familiarity >= 30) && !p.death_known)
            .map(|p| p.peer)
            .collect();
        let death = peers.into_iter().find(|id| {
            self.entities.get(id).is_some_and(|p| {
                matches!(p.life, Life::Dead | Life::Guardian)
                    && p.position.distance(self.entities[&actor].position) <= 1
            })
        });
        if let Some(dead) = death {
            let e = self.entities.get_mut(&actor).unwrap();
            e.mind.record_loss_v4(actor, dead, day);
            let c = e.cognition_v4.as_mut().unwrap();
            c.last_death = Some(dead);
            if let Some(link) = c.relationships.iter_mut().find(|p| p.peer == dead) {
                link.death_known = true;
            }
        }
    }
}
// Append to src/world_v3/cognition_v4.rs.
#[cfg(test)]
mod tests {
    use super::*;
    // Run with cargo test --release --lib camp_search_year -- --ignored --nocapture
    // Compare matched seeds across commits. Births count toward the living population.
    #[test]
    #[ignore = "paired annual survival and checkpoint study"]
    fn camp_search_year() {
        for size in [100, 1000] {
            for seed in [12345, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11] {
                let mut world = WorldV3::synthetic_region_v20(seed, size).unwrap();
                world.set_settlement_autonomy_v11(true).unwrap();
                world.set_camp_reserves(true).unwrap();
                let mut split = world.clone();
                world.advance(365, u32::MAX).unwrap();
                assert_eq!(world.completed_day(), 365);
                split.advance(365, 1234).unwrap();
                let bytes = split.to_compact_v20().unwrap();
                let mut replay = WorldV3::from_compact_v20(&bytes).unwrap();
                while replay.pending_days() > 0 {
                    replay.advance(0, 4096).unwrap();
                }
                assert_eq!(world.hash().unwrap(), replay.hash().unwrap());
                let alive = world.get_living_humans();
                let sites = world.settlements().count();
                println!("camp-search {size} {seed} {alive} {sites}");
            }
        }
    }

    #[test]
    fn productive_purpose_survives_review_and_urgent_thirst_then_stalls() {
        let mut w = WorldV3::canonical_v20(42);
        w.set_purpose_continuity(1, true).unwrap();
        let e = w.entities.get_mut(&1).unwrap();
        e.cognition_v4.as_mut().unwrap().purpose = Some(LongPurpose {
            goal: Study,
            start_day: 1,
            review_day: 31,
            progress: 2,
            required: purpose_work(Study),
        });
        w.cognitive_v4(1, 31, Some(Resource::Water), None);
        let c = w.entity(1).unwrap().cognition_v4().unwrap();
        assert!(matches!(c.plan.unwrap().goal, Water | Food));
        let purpose = c.purpose.unwrap();
        assert_eq!(
            (purpose.start_day, purpose.review_day, purpose.progress),
            (1, 61, 2)
        );
        w.cognitive_v4(1, 61, Some(Resource::Water), None);
        let c = w.entity(1).unwrap().cognition_v4().unwrap();
        assert_eq!(c.purpose.unwrap().start_day, 61);
        assert_ne!(c.purpose.unwrap().goal, Study);
    }

    #[test]
    fn purpose_continuity_replays_midday_without_touching_legacy_worlds() {
        let mut w = WorldV3::canonical_v20(13);
        let h = w.hash().unwrap();
        w.set_purpose_continuity(1, true).unwrap();
        w.set_purpose_continuity(1, false).unwrap();
        assert_eq!(w.hash().unwrap(), h);
        w.set_purpose_continuity(1, true).unwrap();
        w.advance(90, 2).unwrap();
        assert_eq!(w.set_purpose_continuity(1, false), Err(V3Error::Busy));
        let mut b = WorldV3::from_compact_v20(&w.to_compact_v20().unwrap()).unwrap();
        w.advance(0, u32::MAX).unwrap();
        while b.pending_days() > 0 {
            b.advance(0, 17).unwrap();
        }
        assert_eq!(w.hash().unwrap(), b.hash().unwrap());
    }

    #[test]
    fn shortage_search_plans_a_boundary_crossing_without_free_resources() {
        let mut w = WorldV3::canonical_v20(1);
        w.set_settlement_autonomy_v11(true).unwrap();
        w.set_camp_reserves(true).unwrap();
        let pos = Position::ORIGIN;
        let r = Resource::Water;
        let target = w.resource_destination_v4(1, pos, r, true).unwrap();
        assert_ne!(target.chunk(), pos.chunk());
        assert_eq!(target, w.search_beyond_chunk(1, pos).unwrap());
        assert!(w.install_v4_route(1, target));
        assert_eq!(w.entity(1).unwrap().position(), pos);
        assert_eq!(w.entity(1).unwrap().inventory(r), 0);
        assert_eq!(w.modified_chunks(), 0);
        assert_eq!(w.entity(1).unwrap().destination(), Some(target));
    }

    #[test]
    fn depleted_chunk_skips_local_memories_without_erasing_them() {
        let mut w = WorldV3::canonical_v20(1);
        let pos = Position { x: -2, y: 0 };
        let near = Position { x: -1, y: 0 };
        let far = Position { x: 0, y: 0 };
        let r = Resource::Water;
        let mind = &mut w.entities.get_mut(&1).unwrap().mind;
        mind.observe_harvest(1, near, r, 1);
        mind.observe_harvest(1, far, r, 2);
        assert_eq!(w.resource_destination_v4(1, pos, r, true), Some(far));
        assert_eq!(w.resource_destination_v4(1, pos, r, false), Some(near));
    }

    #[test]
    fn old_snapshot_stays_exact_and_explicit_upgrade_preserves_state() {
        let mut old = WorldV3::canonical(7);
        old.advance(8, u32::MAX).unwrap();
        let raw = old.to_json().unwrap();
        let h = old.hash().unwrap();
        let mut v4 = WorldV3::from_json(&raw).unwrap();
        assert_eq!(v4.spatial_version(), 3);
        assert_eq!(v4.to_json().unwrap(), raw);
        assert_eq!(v4.hash().unwrap(), h);
        let ids = v4.entities.keys().copied().collect::<Vec<_>>();
        let resources = v4.gathered;
        let consumed = v4.consumed;
        let old_positions: Vec<_> = v4.entities.values().map(|e| e.position).collect();
        v4.enable_v4().unwrap();
        assert_eq!(v4.spatial_version(), 4);
        assert_eq!(v4.entities.keys().copied().collect::<Vec<_>>(), ids);
        assert_eq!(v4.gathered, resources);
        assert_eq!(v4.consumed, consumed);
        assert_eq!(
            v4.entities.values().map(|e| e.position).collect::<Vec<_>>(),
            old_positions
        );
        assert_eq!(v4.completed_day(), 8);
        let v4raw = v4.to_json().unwrap();
        assert_eq!(
            WorldV3::from_json(&v4raw).unwrap().to_json().unwrap(),
            v4raw
        );
        let mut damaged: serde_json::Value = serde_json::from_slice(&v4raw).unwrap();
        damaged["version"] = serde_json::json!(3);
        assert!(WorldV3::from_json(&serde_json::to_vec(&damaged).unwrap()).is_err());
        old.advance(2, 1).unwrap();
        assert_eq!(old.enable_v4(), Err(V3Error::Busy));
    }
    #[test]
    fn spatial_cognition_replay_budget_and_bound_social() {
        let mut one = WorldV3::synthetic_region_v4(29, 100).unwrap();
        let mut parts = one.clone();
        one.advance(30, u32::MAX).unwrap();
        let mut result = parts.advance(30, 17).unwrap();
        while result.pending_days != 0 {
            let raw = parts.to_json().unwrap();
            parts = WorldV3::from_json(&raw).unwrap();
            result = parts.advance(0, 137).unwrap();
        }
        assert_eq!(parts.hash().unwrap(), one.hash().unwrap());
        assert!(one.valid());
        assert!(one
            .entities
            .values()
            .any(|e| e.cognition_v4().unwrap().purpose.is_some()));
        assert!(one
            .entities
            .values()
            .any(|e| !e.cognition_v4().unwrap().relationships.is_empty()));
        for e in one.entities.values() {
            let c = e.cognition_v4().unwrap();
            assert!(c.relationships.len() <= MAX_LINKS);
            assert!(c.relationships.iter().all(|p| p.peer != e.id));
        }
    }
    #[test]
    fn actual_encounters_directed_social_and_resource_aid() {
        let mut w = WorldV3::canonical_v4(7);
        w.gather(1, Resource::Food, 10).unwrap();
        let before = w.gathered;
        let mut succeeded = false;
        for day in 0..20 {
            if w.aid_v4(1, 2, Resource::Food, day) {
                succeeded = true;
                break;
            }
        }
        assert!(succeeded);
        assert_eq!(w.gathered, before);
        assert_eq!(w.entities[&1].inventory(Resource::Food), 9);
        assert_eq!(w.entities[&2].inventory(Resource::Food), 1);
        let a = w.entities[&1].cognition_v4().unwrap().edge(2).unwrap();
        let b = w.entities[&2].cognition_v4().unwrap().edge(1).unwrap();
        assert_eq!(a.cooperation, 1);
        assert_eq!(b.cooperation, 1);
        assert!(w.entities[&3].cognition_v4().unwrap().edge(1).is_none());
        assert!(w.entities[&1].cognition_v4().unwrap().edge(3).is_none());
    }
    #[test]
    fn native_utility_survival_and_personality_are_not_labels() {
        fn base() -> Context {
            Context {
                traits: [50; 12],
                mood: [30; 10],
                food: 5,
                water: 5,
                health: 100,
                fatigue: 0,
                injury: 0,
                illness: 0,
                danger: 0,
                skill: 0,
                shelter: 0,
                home: 0,
                partner: 0,
                generosity: 0,
                trust: 0,
                project: 0,
                route: 0,
                previous: 12,
                tenure: 0,
                purpose: 12,
                noise: 11,
                camp_reserve_pressure: 0,
                eligible: [1; 12],
            }
        }
        let mut urgent = base();
        urgent.water = 0;
        assert_eq!(choose(urgent).unwrap().0, Water);
        let mut exploring = base();
        exploring.eligible = [0; 12];
        exploring.eligible[Explore as usize] = 1;
        exploring.eligible[Study as usize] = 1;
        exploring.traits = [0; 12];
        exploring.traits[0] = 100;
        exploring.traits[1] = 100;
        exploring.traits[5] = 100;
        exploring.traits[9] = 100;
        let first = choose(exploring).unwrap().0;
        let mut cautious = base();
        cautious.eligible = [0; 12];
        cautious.eligible[Explore as usize] = 1;
        cautious.eligible[Study as usize] = 1;
        cautious.traits = [0; 12];
        cautious.traits[0] = 100;
        cautious.traits[6] = 100;
        cautious.traits[7] = 100;
        cautious.danger = 90;
        let second = choose(cautious).unwrap().0;
        assert_eq!((first, second), (Explore, Study));
    }
}
#[cfg(test)]
mod plan_tests {
    use super::*;
    #[test]
    fn real_journey_advances_plan_stages_and_receipt_survives_save() {
        let mut w = WorldV3::canonical_v4(7);
        w.request_destination(1, Position { x: 25, y: 0 }).unwrap();
        w.advance(1, u32::MAX).unwrap();
        let first = w.entity(1).unwrap().cognition_v4().unwrap().plan.unwrap();
        assert_eq!(first.goal, Travel);
        assert_eq!(first.required, 3);
        assert_eq!(first.progress, 2);
        assert_eq!(first.status, PlanStatus::Active);
        for _ in 0..30 {
            w.advance(1, u32::MAX).unwrap();
            if w.entity(1)
                .unwrap()
                .cognition_v4()
                .unwrap()
                .last_completed
                .is_some_and(|p| p.goal == Travel)
            {
                break;
            }
        }
        let e = w.entity(1).unwrap();
        assert_eq!(e.position(), Position { x: 25, y: 0 });
        let receipt = e.cognition_v4().unwrap().last_completed.unwrap();
        assert_eq!(
            (
                receipt.goal,
                receipt.progress,
                receipt.required,
                receipt.status
            ),
            (Travel, 3, 3, PlanStatus::Completed)
        );
        let copy = WorldV3::from_json(&w.to_json().unwrap()).unwrap();
        assert_eq!(
            copy.entity(1)
                .unwrap()
                .cognition_v4()
                .unwrap()
                .last_completed,
            Some(receipt)
        );
    }
    #[test]
    fn food_arrival_requires_actual_stock_then_completion() {
        let mut w = WorldV3::canonical_v4(7);
        let target = Position::ORIGIN;
        // Unit isolate the arrived stage with no food; actual gather still goes through Rust ledger.
        let plan = SpatialPlan {
            goal: Food,
            alternative: Water,
            cause: DecisionCause::FoodScarcity,
            score: 950,
            margin: 20,
            start_day: 0,
            evaluated_day: 0,
            target: Some(target),
            partner: None,
            progress: 3,
            required: 4,
            attempts: 0,
            status: PlanStatus::Active,
        };
        w.entities
            .get_mut(&1)
            .unwrap()
            .cognition_v4
            .as_mut()
            .unwrap()
            .plan = Some(plan);
        w.v4_resource_recovered(1, 0);
        assert!(w
            .entity(1)
            .unwrap()
            .cognition_v4()
            .unwrap()
            .last_completed
            .is_none());
        w.gather(1, Resource::Food, 1).unwrap();
        w.v4_resource_recovered(1, 0);
        let c = w.entity(1).unwrap().cognition_v4().unwrap();
        assert_eq!(c.last_completed.unwrap().progress, 4);
        assert_eq!(c.last_completed.unwrap().status, PlanStatus::Completed);
        assert!(w.valid());
        let mut forged = w.clone();
        forged
            .entities
            .get_mut(&1)
            .unwrap()
            .cognition_v4
            .as_mut()
            .unwrap()
            .last_completed
            .as_mut()
            .unwrap()
            .required = 1;
        assert!(WorldV3::from_json(&forged.to_json().unwrap()).is_err());
    }
    #[test]
    fn meaningful_affect_and_societal_events_remain_bounded() {
        let mut w = WorldV3::canonical_v4(7);
        let e = w.entities.get_mut(&1).unwrap();
        let prior = e.mind.emotions().clone();
        e.mind.react_vitals_v4(
            1,
            0,
            HealthEffects {
                hunger_damage: 2,
                new_injury: 1,
                ..HealthEffects::default()
            },
            false,
        );
        assert!(e.mind.emotions().stress > prior.stress && e.mind.emotions().fear > prior.fear);
        for _ in 0..1000 {
            e.mind.react_goal_v4(true);
        }
        assert_eq!(e.mind.emotions().happiness, 100);
        assert_eq!(e.mind.emotions().confidence, 100);
        assert!(w.valid());
    }
}

#[cfg(test)]
mod integrity_tests {
    use super::*;
    #[test]
    fn remote_death_not_omniscient_local_observation_grieves_once() {
        let mut w = WorldV3::synthetic_region_v4(7, 2).unwrap();
        for _ in 0..10 {
            w.social_event_v4(1, 2, 0, SocialOutcome::Aid);
        }
        let remote = Position { x: 20, y: 0 };
        let before = w.entities[&2].position;
        w.entities.get_mut(&2).unwrap().position = remote;
        w.spatial_index.relocate(2, before, remote);
        w.entities.get_mut(&2).unwrap().health = 0;
        w.finish_life(2, Life::Dead).unwrap();
        let grief = w.entities[&1].mind.emotions().grief;
        let old = w.entities[&1].position;
        w.v4_post_step(1, 0, old, false);
        assert_eq!(w.entities[&1].mind.emotions().grief, grief);
        assert!(!w.entities[&1].cognition_v4().unwrap().relationships[0].death_known);
        // Place the observing fixture by the actual corpse; lifecycle and
        // relationship receipt are real, this isolates local knowledge logic.
        w.entities.get_mut(&1).unwrap().position = remote;
        w.spatial_index.relocate(1, old, remote);
        w.v4_post_step(1, 0, old, false);
        let felt = w.entities[&1].mind.emotions().grief;
        assert!(felt > grief);
        assert!(w.entities[&1].cognition_v4().unwrap().relationships[0].death_known);
        assert_eq!(
            w.entities[&1].cognition_v4().unwrap().relationships[0].friendship,
            20
        );
        w.v4_post_step(1, 0, remote, false);
        assert_eq!(w.entities[&1].mind.emotions().grief, felt);
    }
}
