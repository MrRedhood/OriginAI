//! Minimal strategic travel offers and safe-location reconsideration.
//! The lower-level request_destination remains an already accepted routing
//! primitive for tests/integration; use offer_destination for player requests.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TravelReply {
    Accepted,
    RefusedHealth,
    RefusedScarcity,
    RefusedWeather,
    RefusedPreference,
    RefusedNoRoute,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TravelDecision {
    pub day: u32,
    pub target: Position,
    pub reply: TravelReply,
}

impl Entity {
    pub fn last_travel_decision(&self) -> Option<TravelDecision> {
        self.last_travel_offer
    }
}

impl WorldV3 {
    /// Player proposes a strategic destination; the actor decides independently.
    /// Only acceptance installs a route. Repeated identical same-day proposals
    /// cannot reroll preference, and refusal never overwrites an existing route.
    pub fn offer_destination(
        &mut self,
        actor: u64,
        target: Position,
    ) -> Result<TravelReply, V3Error> {
        self.ensure_boundary()?;
        self.offer_destination_at_v8(actor, target, self.day)
    }
    pub(in crate::world_v3) fn offer_destination_at_v8(
        &mut self,
        actor: u64,
        target: Position,
        day: u32,
    ) -> Result<TravelReply, V3Error> {
        if self.minor_v5(actor) {
            return Err(V3Error::Invalid);
        }
        if self.migrating_v4(actor)
            || self.expedition_active_v8(actor)
            || self.cargo_active_v10(actor)
        {
            return Err(V3Error::Busy);
        }
        if !target.valid() {
            return Err(V3Error::Invalid);
        }
        if self.terrain_at(target.chunk()) == Terrain::Unmapped {
            return Err(V3Error::NoRoute);
        }
        let e = self.entities.get(&actor).ok_or(V3Error::Invalid)?;
        if e.life != Life::Alive {
            return Err(V3Error::Invalid);
        }
        // A co-located available settlement with built shelter can be a valid
        // destination despite adverse weather; geographic safety isn't invented.
        let home = self
            .memberships
            .get(&actor)
            .and_then(|id| self.settlements.get(id))
            .filter(|s| self.shelter_destination_v16(s.id(), day))
            .map(Settlement::position);
        let urgent_shelter = home == Some(target) && e.position != target;
        let weather = self.weather_chunk(target.chunk(), day);
        let current = e.position;
        let mut route = None;
        let reply = if e.health < 35 || e.medical.injury() >= 70 || e.medical.illness() >= 70 {
            TravelReply::RefusedHealth
        } else if !urgent_shelter && (e.hunger > 0 || e.thirst > 0 || e.fatigue >= 80) {
            TravelReply::RefusedScarcity
        } else if !urgent_shelter && (weather.storm || weather.exposure_damage(false) >= 4) {
            TravelReply::RefusedWeather
        } else {
            let personality = e.mind.personality();
            let dist = current.distance(target);
            let pressure = i16::from(personality.independence) - i16::from(personality.cooperation);
            let reject = (pressure + 30).clamp(0, 70) as u64;
            let roll = mix(self.seed
                ^ actor.rotate_left(13)
                ^ u64::from(day)
                ^ u64::from(target.x as u32) << 32
                ^ u64::from(target.y as u32))
                % 100;
            if !urgent_shelter && dist > 8 && roll < reject {
                TravelReply::RefusedPreference
            } else {
                match self.route(current, target) {
                    Ok(p) => {
                        route = Some(p);
                        TravelReply::Accepted
                    }
                    Err(V3Error::NoRoute) => TravelReply::RefusedNoRoute,
                    Err(err) => return Err(err),
                }
            }
        };
        let e = self.entities.get_mut(&actor).expect("checked actor");
        if let Some(path) = route {
            e.destination = path.back().copied();
            e.route = path;
        }
        e.last_travel_offer = Some(TravelDecision { day, target, reply });
        Ok(reply)
    }

    /// At a due cognitive update, an unwell or environmentally exposed member
    /// can reconsider a trip and route back to its actual completed shelter.
    /// It performs at most one bounded route search; no teleports or global scan.
    pub(super) fn return_to_safety(&mut self, actor: u64, day: u32) -> bool {
        let e = &self.entities[&actor];
        let Some(home) = self
            .memberships
            .get(&actor)
            .and_then(|id| self.settlements.get(id))
            .filter(|s| self.shelter_destination_v16(s.id(), day))
            .map(Settlement::position)
        else {
            return false;
        };
        let weather = self.weather_chunk(e.position.chunk(), day);
        let unsafe_now = e.health < 60
            || e.medical.injury() >= 45
            || e.medical.illness() >= 45
            || e.fatigue >= 82
            || weather.exposure_damage(false) >= 4;
        if !unsafe_now {
            return false;
        }
        if e.position == home {
            // Remain sheltered when this is the safe choice; no forced building
            // occupancy state is invented. Existing external route is canceled.
            let e = self.entities.get_mut(&actor).expect("live actor");
            e.destination = None;
            e.route.clear();
            return true;
        }
        if e.destination == Some(home) {
            return true;
        }
        let Ok(route) = self.route(e.position, home) else {
            return false;
        };
        let e = self.entities.get_mut(&actor).expect("live actor");
        e.destination = route.back().copied();
        e.route = route;
        true
    }

    pub(super) fn valid_travel_offers(&self, latest: u32) -> bool {
        self.entities.values().all(|e| {
            e.last_travel_offer.is_none_or(|d| {
                d.day <= latest
                    && d.target.valid()
                    && self.terrain_at(d.target.chunk()) != Terrain::Unmapped
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn travel_offer_can_accept_and_refuse_without_overwriting_route() {
        let mut w = WorldV3::canonical(7);
        let accepted = w.offer_destination(1, Position { x: 1, y: 0 }).unwrap();
        assert_eq!(accepted, TravelReply::Accepted);
        assert_eq!(
            w.entity(1).unwrap().destination(),
            Some(Position { x: 1, y: 0 })
        );
        w.entities.get_mut(&1).unwrap().health = 20;
        let before = w.entity(1).unwrap().destination();
        let reply = w.offer_destination(1, Position { x: 4, y: 0 }).unwrap();
        assert_eq!(reply, TravelReply::RefusedHealth);
        assert_eq!(w.entity(1).unwrap().destination(), before);
        let copy = WorldV3::from_json(&w.to_json().unwrap()).unwrap();
        assert_eq!(
            copy.entity(1)
                .unwrap()
                .last_travel_decision()
                .unwrap()
                .reply,
            reply
        );
    }
    #[test]
    fn injured_member_reconsiders_route_for_real_shelter() {
        let mut w = WorldV3::canonical(8);
        let id = w.establish_settlement(1, "Camp").unwrap();
        for (r, n) in [
            (Resource::Wood, 10),
            (Resource::Stone, 4),
            (Resource::Fiber, 2),
        ] {
            w.gather(1, r, n).unwrap();
            w.deposit(1, id, r, n).unwrap();
        }
        w.propose_structure(1, id, StructureKind::BasicShelter)
            .unwrap();
        w.advance(80, u32::MAX).unwrap();
        assert!(w.settlement(id).unwrap().has_shelter());
        w.request_destination(1, Position { x: 18, y: 0 }).unwrap();
        w.advance(2, u32::MAX).unwrap();
        let before = w.entity(1).unwrap().position();
        assert!(before.distance(Position::ORIGIN) > 0);
        w.entities.get_mut(&1).unwrap().health = 50;
        let current = w.completed_day();
        w.advance(1, u32::MAX).unwrap();
        let after = w.entity(1).unwrap().position();
        assert!(after.distance(Position::ORIGIN) < before.distance(Position::ORIGIN));
        assert!(
            w.entity(1).unwrap().destination() == Some(Position::ORIGIN)
                || after == Position::ORIGIN
        );
        assert_eq!(w.completed_day(), current + 1);
    }
}
