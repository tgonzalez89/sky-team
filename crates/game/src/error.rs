use crate::die::DieId;
use crate::die_space::SpaceId;

#[derive(Debug)]
pub enum GameError {
    DieNotFound(DieId),
    DieSpaceNotFound(SpaceId),
    DieAlreadyPlaced(DieId),
    InvalidPlacement {
        die_id: DieId,
        space_id: SpaceId,
        reason: String,
    },
    NoCoffeeTokensAvailable {
        required: u8,
        available: u8,
    },
    NoRerollTokensAvailable,
    BadOrder(String),
    InvalidGameState(String),
}

impl std::fmt::Display for GameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GameError::DieNotFound(id) => write!(f, "Die not found: {:?}", id),
            GameError::DieSpaceNotFound(id) => write!(f, "Die space not found: {:?}", id),
            GameError::DieAlreadyPlaced(id) => write!(f, "Die already placed: {:?}", id),
            GameError::InvalidPlacement {
                die_id,
                space_id,
                reason,
            } => {
                write!(f, "Cannot place die {:?} in space {:?}: {}", die_id, space_id, reason)
            }
            GameError::NoCoffeeTokensAvailable { required, available } => {
                write!(f, "No coffee tokens available: need {}, have {}", required, available)
            }
            GameError::NoRerollTokensAvailable => write!(f, "No reroll tokens available"),
            GameError::BadOrder(msg) => write!(f, "Bad order: {}", msg),
            GameError::InvalidGameState(msg) => write!(f, "Invalid game state: {}", msg),
        }
    }
}

impl std::error::Error for GameError {}

pub(crate) type GameResult<T> = Result<T, GameError>;
