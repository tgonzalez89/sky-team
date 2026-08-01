use crate::board::Board;
use crate::die::{Die, DieId, DieType};
use crate::die_space::SpaceId;
use crate::error::{GameError, GameResult};
use crate::tracks::{AltitudeTrack, ApproachTrack};

use std::collections::HashMap;

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub enum LostReason {
    MissingMandatoryActions,
    CrashLanding,
    FastLanding,
    CollisionOnTheAir,
    MissedTurn,
    Overshoot,
    Spin,
    CollisionOnRunway,
    SwitchesNotDeployed,
    AxisNotFlatWhileLanding,
}

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub enum State {
    RoundNotStarted,
    RoundInProgress(DieType),
    RoundEnded,
    Won,
    Lost(LostReason),
}

pub enum PlayerAction {
    PlaceDie {
        die_id: DieId,
        space_id: SpaceId,
        die_roll_modifier: i8,
    },
    RerollDice {
        die_ids: Vec<DieId>,
    },
}

pub struct Game {
    board: Board,
    pub approach_track: ApproachTrack,
    pub altitude_track: AltitudeTrack,
    pub dice: HashMap<DieId, Die>,
    pub status: State,
}

impl Game {
    const AXIS_RANGE: i8 = 3;
    const MAX_COFFEE_TOKENS: u8 = 3;

    pub fn new(approach_track: ApproachTrack, altitude_track: AltitudeTrack) -> Self {
        let mut dice = HashMap::new();
        for i in 1..=4 {
            dice.insert(
                DieId {
                    owner: DieType::Pilot,
                    number: i,
                },
                Die::new(),
            );
            dice.insert(
                DieId {
                    owner: DieType::Copilot,
                    number: i,
                },
                Die::new(),
            );
        }

        Game {
            board: Board::new(),
            approach_track,
            altitude_track,
            dice,
            status: State::RoundNotStarted,
        }
    }

    pub fn apply_player_action(&mut self, action: PlayerAction) -> GameResult<()> {
        match self.status {
            State::RoundEnded => self.status = State::RoundNotStarted,
            State::Won | State::Lost(_) => {
                return Err(GameError::InvalidGameState("Game already finished".to_string()));
            }
            _ => {}
        }

        match action {
            PlayerAction::PlaceDie {
                die_id,
                space_id,
                die_roll_modifier,
            } => self.place_die(die_id, space_id, die_roll_modifier),
            PlayerAction::RerollDice { die_ids } => self.reroll_dice(die_ids),
        }
    }

    fn place_die(&mut self, die_id: DieId, space_id: SpaceId, die_roll_modifier: i8) -> GameResult<()> {
        // Validate die exists, extract current value
        let die_value = self.dice.get(&die_id).ok_or(GameError::DieNotFound(die_id))?.value();

        // Validate space exists
        self.board
            .die_spaces
            .get(&space_id)
            .ok_or(GameError::DieSpaceNotFound(space_id))?;

        // Check die is not already placed
        if self.board.is_die_placed(die_id) {
            return Err(GameError::DieAlreadyPlaced(die_id));
        }

        // Calculate new status to reflect whose player turn it is
        let prev_status = self.status;
        let new_status = match self.status {
            State::RoundNotStarted => {
                State::RoundInProgress(self.altitude_track.spaces[self.altitude_track.current_position].first_player)
            }
            State::RoundInProgress(current_player) => match current_player {
                DieType::Pilot => State::RoundInProgress(DieType::Copilot),
                DieType::Copilot => State::RoundInProgress(DieType::Pilot),
            },
            State::RoundEnded => {
                return Err(GameError::InvalidGameState(
                    "Can't place die if round hasn't started".to_string(),
                ));
            }
            State::Won | State::Lost(_) => {
                return Err(GameError::InvalidGameState("Game already finished".to_string()));
            }
        };
        // Check the die was played by the player who's turn is
        if let State::RoundInProgress(current_player) = new_status {
            if die_id.owner != current_player {
                return Err(GameError::BadOrder(
                    "Die was placed by player whose turn it is not".to_string(),
                ));
            }
        }

        // Apply die roll modifier using coffee tokens
        let modifier_cost = die_roll_modifier.abs() as u8;
        if modifier_cost > self.board.coffee_tokens_available {
            return Err(GameError::NoCoffeeTokensAvailable {
                required: modifier_cost,
                available: self.board.coffee_tokens_available,
            });
        }
        self.board.coffee_tokens_available -= modifier_cost;
        let modified_value = (die_value as i8 + die_roll_modifier).clamp(1, Die::DIE_SIDES as i8) as u8;

        // Place die in space
        if let Some(space) = self.board.die_spaces.get_mut(&space_id) {
            space.place_die(space_id, die_id, modified_value, die_id.owner)?;
        }

        // Trigger effects based on the space and the placed die
        if let Err(error) = self.trigger_effects(space_id, modified_value) {
            // Revert die placement if there was an error
            if let Some(space) = self.board.die_spaces.get_mut(&space_id) {
                space.die_id = None;
            }
            return Err(error);
        }

        // If nothing changed the status (like something causing a game loss)
        // then update the state.
        if self.status == prev_status {
            // Update status
            // Needs to be done after all checks that could trigger an error and could return early,
            // as to not modify the state
            self.status = new_status;

            // Check if round ended: check if all dice are placed
            if self.all_dice_placed() {
                self.end_round();
            }
        }

        Ok(())
    }

    fn reroll_dice(&mut self, die_ids: Vec<DieId>) -> GameResult<()> {
        if self.board.reroll_tokens_available == 0 {
            return Err(GameError::NoRerollTokensAvailable);
        }
        for die_id in die_ids {
            self.dice.get_mut(&die_id).ok_or(GameError::DieNotFound(die_id))?.roll();
        }
        self.board.reroll_tokens_available -= 1;
        Ok(())
    }

    fn trigger_effects(&mut self, space_id: SpaceId, die_value: u8) -> GameResult<()> {
        match space_id {
            SpaceId::Axis(_) => self.move_axis_disk(),
            SpaceId::Engine(_) => self.advance(),
            SpaceId::Radio(_, _) => self.clear_traffic(die_value),
            SpaceId::LandingGear(_) => self.deploy_landing_gear(space_id),
            SpaceId::Flaps(_) => self.deploy_flaps(space_id),
            SpaceId::Brakes(_) => self.apply_brakes(space_id),
            SpaceId::Concentration(_) => self.concentrate(),
        }
    }

    fn end_round(&mut self) {
        // Check loss condition: Missing die in mandatory spaces
        if !self.board.space_has_die(SpaceId::Axis(DieType::Pilot))
            || !self.board.space_has_die(SpaceId::Axis(DieType::Copilot))
            || !self.board.space_has_die(SpaceId::Engine(DieType::Pilot))
            || !self.board.space_has_die(SpaceId::Engine(DieType::Copilot))
        {
            self.status = State::Lost(LostReason::MissingMandatoryActions);
            return;
        }

        // Check for win conditions if this was the last round (altitude is zero)
        if self.altitude_track.current_position >= self.altitude_track.spaces.len() - 1 {
            self.check_for_win_conditions();
            return;
        }

        // Remove dice from spaces
        for space in self.board.die_spaces.values_mut() {
            space.die_id = None;
        }

        // Advance the altitude track
        self.altitude_track.current_position += 1;

        // Replenish reroll tokens
        if self.altitude_track.spaces[self.altitude_track.current_position].reroll_token {
            self.board.reroll_tokens_available += 1;
        }

        // Add airplane tokens (if any)
        for _ in 0..self.approach_track.spaces[self.approach_track.current_position].traffic_dice {
            let mut traffic_die = Die::new();
            traffic_die.roll();
            // If the die value is greater than the number of remaining spaces, put the token on the last space
            let position = (self.approach_track.current_position + traffic_die.value() as usize - 1)
                .min(self.approach_track.spaces.len() - 1);
            self.approach_track.spaces[position].traffic += 1;
        }

        // Check loss condition: Crash landed
        // Altitude reached zero (altitude track in the last position) and
        // airport was not reached in time (approach track not yet in the last position)
        if self.altitude_track.current_position >= self.altitude_track.spaces.len() - 1
            && self.approach_track.current_position < self.approach_track.spaces.len() - 1
        {
            self.status = State::Lost(LostReason::CrashLanding);
            return;
        }

        // Reset status
        if matches!(self.status, State::RoundInProgress(_)) {
            self.status = State::RoundEnded;
        }
    }

    fn check_for_win_conditions(&mut self) {
        if matches!(self.status, State::Lost(_)) {
            return;
        }

        // No traffic at current position
        if self.approach_track.spaces[self.approach_track.current_position].traffic != 0 {
            self.status = State::Lost(LostReason::CollisionOnRunway);
            return;
        }

        // All switches deployed
        if self.board.landing_gear_switches != [true; 3] || self.board.flaps_switches != [true; 4] {
            self.status = State::Lost(LostReason::SwitchesNotDeployed);
            return;
        }

        // Axis is horizontal
        if self.board.axis_disk_position != 0 {
            self.status = State::Lost(LostReason::AxisNotFlatWhileLanding);
            return;
        }

        self.status = State::Won;
    }

    fn move_axis_disk(&mut self) -> GameResult<()> {
        let pilot_die = self.get_die_in_space(SpaceId::Axis(DieType::Pilot));
        let copilot_die = self.get_die_in_space(SpaceId::Axis(DieType::Copilot));

        match (pilot_die, copilot_die) {
            (Some(p), Some(c)) => {
                let tilt = (c.value() as i8) - (p.value() as i8);
                self.board.axis_disk_position += tilt;

                // Check loss condition: Spin
                if self.board.axis_disk_position.abs() >= Self::AXIS_RANGE {
                    self.status = State::Lost(LostReason::Spin);
                }

                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn advance(&mut self) -> GameResult<()> {
        let pilot_die = self.get_die_in_space(SpaceId::Engine(DieType::Pilot));
        let copilot_die = self.get_die_in_space(SpaceId::Engine(DieType::Copilot));

        match (pilot_die, copilot_die) {
            (Some(p), Some(c)) => {
                let speed = p.value() + c.value();

                // Check loss condition: Too much speed at landing
                // In the last round the speed has to be less than the brakes
                if self.altitude_track.current_position >= self.altitude_track.spaces.len() - 1 {
                    if speed > self.board.brakes_marker_position {
                        self.status = State::Lost(LostReason::FastLanding);
                    }
                    return Ok(());
                }

                let distance = if speed <= self.board.landing_gear_marker_position {
                    0
                } else if speed <= self.board.flaps_marker_position {
                    1
                } else {
                    2
                };

                for _ in 0..distance {
                    // Check loss condition: Collision
                    // Would move to the next approach track space and it has traffic
                    if self.approach_track.spaces[self.approach_track.current_position].traffic > 0 {
                        self.status = State::Lost(LostReason::CollisionOnTheAir);
                        return Ok(());
                    }
                    // Check loss condition: Turns
                    // Would move to the next approach track space without fulfilling the requirements on allowed axis
                    // disk positions for the current approach track space
                    if !self.approach_track.spaces[self.approach_track.current_position]
                        .allowed_axis_disk_positions
                        .contains(&self.board.axis_disk_position)
                    {
                        self.status = State::Lost(LostReason::MissedTurn);
                        return Ok(());
                    }
                    // Check loss condition: Overshoot
                    // Would move past the last approach track space (the airport)
                    if self.approach_track.current_position >= self.approach_track.spaces.len() - 1 {
                        self.status = State::Lost(LostReason::Overshoot);
                        return Ok(());
                    }
                    self.approach_track.current_position += 1;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn clear_traffic(&mut self, die_value: u8) -> GameResult<()> {
        let position = self.approach_track.current_position + die_value as usize - 1;
        if position < self.approach_track.spaces.len() && self.approach_track.spaces[position].traffic > 0 {
            self.approach_track.spaces[position].traffic -= 1;
        }
        Ok(())
    }

    fn deploy_landing_gear(&mut self, space_id: SpaceId) -> GameResult<()> {
        if let SpaceId::LandingGear(n) = space_id {
            if n >= 1 && n as usize <= self.board.landing_gear_switches.len() {
                let idx = (n - 1) as usize;
                // If switch already flipped, do nothing
                if self.board.landing_gear_switches[idx] {
                    return Ok(());
                }
                self.board.landing_gear_switches[idx] = true;
                self.board.landing_gear_marker_position += 1;
                return Ok(());
            }
        }
        Err(GameError::InvalidGameState(format!(
            "Invalid landing gear space: {:?}",
            space_id
        )))
    }

    fn deploy_flaps(&mut self, space_id: SpaceId) -> GameResult<()> {
        if let SpaceId::Flaps(n) = space_id {
            if n >= 1 && n as usize <= self.board.flaps_switches.len() {
                let idx = (n - 1) as usize;
                // If switch already flipped, do nothing
                if self.board.flaps_switches[idx] {
                    return Ok(());
                }
                // Check order constraint
                for i in 0..idx {
                    if !self.board.flaps_switches[i] {
                        return Err(GameError::BadOrder("Flaps must be deployed in order".to_string()));
                    }
                }
                // Check no higher switches are deployed
                for i in (idx + 1)..self.board.flaps_switches.len() {
                    if self.board.flaps_switches[i] {
                        return Err(GameError::InvalidGameState(
                            "Found deployed flaps in higher positions".to_string(),
                        ));
                    }
                }
                self.board.flaps_switches[idx] = true;
                self.board.flaps_marker_position += 1;
                return Ok(());
            }
        }
        Err(GameError::InvalidGameState(format!(
            "Invalid flaps space: {:?}",
            space_id
        )))
    }

    fn apply_brakes(&mut self, space_id: SpaceId) -> GameResult<()> {
        if let SpaceId::Brakes(n) = space_id {
            if n >= 1 && n as usize <= self.board.brakes_switches.len() {
                let idx = (n - 1) as usize;
                // If switch already flipped, do nothing
                if self.board.brakes_switches[idx] {
                    return Ok(());
                }
                // Check order constraint
                for i in 0..idx {
                    if !self.board.brakes_switches[i] {
                        return Err(GameError::BadOrder("Brakes must be applied in order".to_string()));
                    }
                }
                // Check no higher switches are applied
                for i in (idx + 1)..self.board.brakes_switches.len() {
                    if self.board.brakes_switches[i] {
                        return Err(GameError::InvalidGameState(
                            "Found applied brakes in higher positions".to_string(),
                        ));
                    }
                }
                self.board.brakes_switches[idx] = true;
                self.board.brakes_marker_position += match n {
                    1 => 1,
                    2 | 4 => 2,
                    _ => 0,
                };
                return Ok(());
            }
        }
        Err(GameError::InvalidGameState(format!(
            "Invalid brakes space: {:?}",
            space_id
        )))
    }

    fn concentrate(&mut self) -> GameResult<()> {
        if self.board.coffee_tokens_available < Self::MAX_COFFEE_TOKENS {
            self.board.coffee_tokens_available += 1;
        }
        Ok(())
    }

    fn get_die_in_space(&self, space_id: SpaceId) -> Option<&Die> {
        self.board
            .get_die_id_in_space(space_id)
            .and_then(|id| self.dice.get(&id))
    }

    pub fn get_available_dice(&mut self, player: DieType) -> Vec<DieId> {
        self.dice
            .keys()
            .filter(|die_id| die_id.owner == player && !self.board.is_die_placed(**die_id))
            .copied()
            .collect()
    }

    pub fn roll_die(&mut self, die_id: DieId) {
        if let Some(die) = self.dice.get_mut(&die_id) {
            die.roll();
        }
    }

    fn all_dice_placed(&self) -> bool {
        self.dice.keys().all(|die_id| self.board.is_die_placed(*die_id))
    }
}
