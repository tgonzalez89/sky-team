use crate::die::{DieId, DieType};
use crate::error::{GameError, GameResult};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum SpaceId {
    //                     Owner            | Space number
    Axis(DieType),      // Pilot or Copilot | NA (only 1 space)
    Engine(DieType),    // Pilot or Copilot | NA (only 1 space)
    Radio(DieType, u8), // Pilot or Copilot | 1 for pilot, 1-2 for copilot
    LandingGear(u8),    // NA (pilot)       | 1-3
    Flaps(u8),          // NA (copilot)     | 1-4
    Brakes(u8),         // NA (pilot)       | 1-3
    Concentration(u8),  // NA (shared)      | 1-3
}

#[derive(Debug)]
pub struct DieSpace {
    pub(crate) die_id: Option<DieId>,
    valid_die_types: Vec<DieType>,
    valid_values: Vec<u8>,
}

impl DieSpace {
    pub fn new(valid_die_types: Vec<DieType>, valid_values: Vec<u8>) -> Self {
        DieSpace {
            valid_die_types,
            valid_values,
            die_id: None,
        }
    }

    pub fn place_die(&mut self, space_id: SpaceId, die_id: DieId, die_value: u8, die_owner: DieType) -> GameResult<()> {
        self.can_place_die(space_id, die_id, die_value, die_owner)?;
        self.die_id = Some(die_id);
        Ok(())
    }

    fn can_place_die(&self, space_id: SpaceId, die_id: DieId, die_value: u8, die_owner: DieType) -> GameResult<()> {
        if self.die_id.is_some() {
            return Err(GameError::InvalidPlacement {
                die_id: die_id,
                space_id: space_id,
                reason: "already occupied".to_string(),
            });
        }
        if !self.valid_die_types.contains(&die_owner) {
            return Err(GameError::InvalidPlacement {
                die_id: die_id,
                space_id: space_id,
                reason: format!("invalid player {:?}", die_owner),
            });
        }
        if !self.valid_values.contains(&die_value) {
            return Err(GameError::InvalidPlacement {
                die_id: die_id,
                space_id: space_id,
                reason: format!("invalid value {}", die_value),
            });
        }
        Ok(())
    }
}
