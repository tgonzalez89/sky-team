use crate::tracks::Difficulty;
use crate::tracks::{ApproachTrack, ApproachTrackSpace};

pub(crate) fn create_yul_routine_landing() -> ApproachTrack {
    ApproachTrack {
        abbreviation: "YUL".to_string(),
        name: "Montreal-Trudeau".to_string(),
        difficulty: Difficulty::RoutineLanding,
        spaces: vec![
            ApproachTrackSpace {
                traffic: 0,
                traffic_dice: 0,
                allowed_axis_disk_positions: vec![-2, -1, 0, 1, 2],
            },
            ApproachTrackSpace {
                traffic: 0,
                traffic_dice: 0,
                allowed_axis_disk_positions: vec![-2, -1, 0, 1, 2],
            },
            ApproachTrackSpace {
                traffic: 1,
                traffic_dice: 0,
                allowed_axis_disk_positions: vec![-2, -1, 0, 1, 2],
            },
            ApproachTrackSpace {
                traffic: 2,
                traffic_dice: 0,
                allowed_axis_disk_positions: vec![-2, -1, 0, 1, 2],
            },
            ApproachTrackSpace {
                traffic: 1,
                traffic_dice: 0,
                allowed_axis_disk_positions: vec![-2, -1, 0, 1, 2],
            },
            ApproachTrackSpace {
                traffic: 3,
                traffic_dice: 0,
                allowed_axis_disk_positions: vec![-2, -1, 0, 1, 2],
            },
            ApproachTrackSpace {
                traffic: 2,
                traffic_dice: 0,
                allowed_axis_disk_positions: vec![-2, -1, 0, 1, 2],
            },
        ],
        current_position: 0,
    }
}

pub(crate) fn create_lhr_routine_landing() -> ApproachTrack {
    ApproachTrack {
        abbreviation: "LHR".to_string(),
        name: "Heathrow".to_string(),
        difficulty: Difficulty::RoutineLanding,
        spaces: vec![
            ApproachTrackSpace {
                traffic: 0,
                traffic_dice: 1,
                allowed_axis_disk_positions: vec![-2, -1, 0, 1, 2],
            },
            ApproachTrackSpace {
                traffic: 1,
                traffic_dice: 0,
                allowed_axis_disk_positions: vec![-2, -1, 0, 1, 2],
            },
            ApproachTrackSpace {
                traffic: 1,
                traffic_dice: 1,
                allowed_axis_disk_positions: vec![-2, -1, 0, 1, 2],
            },
            ApproachTrackSpace {
                traffic: 2,
                traffic_dice: 0,
                allowed_axis_disk_positions: vec![-2, -1, 0, 1, 2],
            },
            ApproachTrackSpace {
                traffic: 2,
                traffic_dice: 1,
                allowed_axis_disk_positions: vec![-2, -1, 0, 1, 2],
            },
            ApproachTrackSpace {
                traffic: 2,
                traffic_dice: 0,
                allowed_axis_disk_positions: vec![-2, -1, 0, 1, 2],
            },
        ],
        current_position: 0,
    }
}

pub(crate) fn create_hnd_routine_landing() -> ApproachTrack {
    ApproachTrack {
        abbreviation: "HND".to_string(),
        name: "Haneda".to_string(),
        difficulty: Difficulty::RoutineLanding,
        spaces: vec![
            ApproachTrackSpace {
                traffic: 0,
                traffic_dice: 2,
                allowed_axis_disk_positions: vec![-2, -1, 0, 1, 2],
            },
            ApproachTrackSpace {
                traffic: 1,
                traffic_dice: 0,
                allowed_axis_disk_positions: vec![-2, -1, 0, 1, 2],
            },
            ApproachTrackSpace {
                traffic: 1,
                traffic_dice: 0,
                allowed_axis_disk_positions: vec![-1, 0],
            },
            ApproachTrackSpace {
                traffic: 2,
                traffic_dice: 0,
                allowed_axis_disk_positions: vec![-2, -1, 0, 1, 2],
            },
            ApproachTrackSpace {
                traffic: 1,
                traffic_dice: 0,
                allowed_axis_disk_positions: vec![-2, -1],
            },
            ApproachTrackSpace {
                traffic: 0,
                traffic_dice: 0,
                allowed_axis_disk_positions: vec![-2, -1, 0],
            },
            ApproachTrackSpace {
                traffic: 2,
                traffic_dice: 0,
                allowed_axis_disk_positions: vec![-2, -1, 0, 1, 2],
            },
            ApproachTrackSpace {
                traffic: 1,
                traffic_dice: 0,
                allowed_axis_disk_positions: vec![-2, -1, 0, 1, 2],
            },
        ],
        current_position: 0,
    }
}
