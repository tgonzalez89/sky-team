use crate::die::DieType;
use crate::tracks::{AltitudeTrack, AltitudeTrackSpace, Difficulty};

pub(crate) fn create_altitude_track(difficulty: Difficulty) -> AltitudeTrack {
    match difficulty {
        Difficulty::RoutineLanding => create_routine_landing_altitude_track(),
        Difficulty::ExceptionalConditions => create_exceptional_conditions_altitude_track(),
        Difficulty::ElitePilotsOnly => create_elite_pilots_only_altitude_track(),
        Difficulty::HeroicLanding => create_heroic_landing_altitude_track(),
    }
}

fn create_routine_landing_altitude_track() -> AltitudeTrack {
    let mut track = create_generic_landing_altitude_track();
    track.difficulty = Difficulty::RoutineLanding;
    track
}

fn create_exceptional_conditions_altitude_track() -> AltitudeTrack {
    let mut track = create_generic_landing_altitude_track();
    track.difficulty = Difficulty::ExceptionalConditions;
    track
}

fn create_elite_pilots_only_altitude_track() -> AltitudeTrack {
    let mut track = create_generic_landing_altitude_track();
    track.difficulty = Difficulty::ElitePilotsOnly;
    track.spaces[4].reroll_token = false;
    track
}

fn create_heroic_landing_altitude_track() -> AltitudeTrack {
    let mut track = create_generic_landing_altitude_track();
    track.difficulty = Difficulty::HeroicLanding;
    track.spaces[4].reroll_token = false;
    track
}

fn create_generic_landing_altitude_track() -> AltitudeTrack {
    AltitudeTrack {
        difficulty: Difficulty::RoutineLanding,
        current_position: 0,
        spaces: vec![
            AltitudeTrackSpace {
                altitude: 6000,
                first_player: DieType::Pilot,
                reroll_token: true,
            },
            AltitudeTrackSpace {
                altitude: 5000,
                first_player: DieType::Copilot,
                reroll_token: false,
            },
            AltitudeTrackSpace {
                altitude: 4000,
                first_player: DieType::Pilot,
                reroll_token: false,
            },
            AltitudeTrackSpace {
                altitude: 3000,
                first_player: DieType::Copilot,
                reroll_token: false,
            },
            AltitudeTrackSpace {
                altitude: 2000,
                first_player: DieType::Pilot,
                reroll_token: true,
            },
            AltitudeTrackSpace {
                altitude: 1000,
                first_player: DieType::Copilot,
                reroll_token: false,
            },
            AltitudeTrackSpace {
                altitude: 0,
                first_player: DieType::Pilot,
                reroll_token: false,
            },
        ],
    }
}
