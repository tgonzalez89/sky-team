use crate::die::DieType;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Difficulty {
    RoutineLanding,
    ExceptionalConditions,
    ElitePilotsOnly,
    HeroicLanding,
}

#[derive(Clone, Debug)]
pub struct ApproachTrackSpace {
    pub traffic: u8,
    pub traffic_dice: u8,
    pub allowed_axis_disk_positions: Vec<i8>,
}

#[derive(Clone, Debug)]
pub struct ApproachTrack {
    pub abbreviation: String,
    pub name: String,
    pub difficulty: Difficulty,
    pub spaces: Vec<ApproachTrackSpace>,
    pub current_position: usize,
}

#[derive(Clone, Debug)]
pub struct AltitudeTrackSpace {
    pub altitude: u16,
    pub first_player: DieType,
    pub reroll_token: bool,
}

#[derive(Clone, Debug)]
pub struct AltitudeTrack {
    pub difficulty: Difficulty,
    pub spaces: Vec<AltitudeTrackSpace>,
    pub current_position: usize,
}
