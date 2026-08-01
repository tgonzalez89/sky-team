use crate::die::{DieId, DieType};
use crate::die_space::{DieSpace, SpaceId};

use std::collections::HashMap;

pub(crate) struct Board {
    pub die_spaces: HashMap<SpaceId, DieSpace>,

    pub axis_disk_position: i8,
    pub landing_gear_marker_position: u8,
    pub flaps_marker_position: u8,
    pub brakes_marker_position: u8,

    pub landing_gear_switches: [bool; 3],
    pub flaps_switches: [bool; 4],
    pub brakes_switches: [bool; 3],

    pub reroll_tokens_available: u8,
    pub coffee_tokens_available: u8,
}

impl Board {
    pub fn new() -> Self {
        let mut spaces = HashMap::new();

        // Axis spaces
        spaces.insert(
            SpaceId::Axis(DieType::Pilot),
            DieSpace::new(vec![DieType::Pilot], vec![1, 2, 3, 4, 5, 6]),
        );
        spaces.insert(
            SpaceId::Axis(DieType::Copilot),
            DieSpace::new(vec![DieType::Copilot], vec![1, 2, 3, 4, 5, 6]),
        );

        // Engine spaces
        spaces.insert(
            SpaceId::Engine(DieType::Pilot),
            DieSpace::new(vec![DieType::Pilot], vec![1, 2, 3, 4, 5, 6]),
        );
        spaces.insert(
            SpaceId::Engine(DieType::Copilot),
            DieSpace::new(vec![DieType::Copilot], vec![1, 2, 3, 4, 5, 6]),
        );

        // Radio spaces
        spaces.insert(
            SpaceId::Radio(DieType::Pilot, 1),
            DieSpace::new(vec![DieType::Pilot], vec![1, 2, 3, 4, 5, 6]),
        );
        spaces.insert(
            SpaceId::Radio(DieType::Copilot, 1),
            DieSpace::new(vec![DieType::Copilot], vec![1, 2, 3, 4, 5, 6]),
        );
        spaces.insert(
            SpaceId::Radio(DieType::Copilot, 2),
            DieSpace::new(vec![DieType::Copilot], vec![1, 2, 3, 4, 5, 6]),
        );

        // Landing gear spaces
        spaces.insert(SpaceId::LandingGear(1), DieSpace::new(vec![DieType::Pilot], vec![1, 2]));
        spaces.insert(SpaceId::LandingGear(2), DieSpace::new(vec![DieType::Pilot], vec![3, 4]));
        spaces.insert(SpaceId::LandingGear(3), DieSpace::new(vec![DieType::Pilot], vec![5, 6]));

        // Flaps spaces
        spaces.insert(SpaceId::Flaps(1), DieSpace::new(vec![DieType::Copilot], vec![1, 2]));
        spaces.insert(SpaceId::Flaps(2), DieSpace::new(vec![DieType::Copilot], vec![2, 3]));
        spaces.insert(SpaceId::Flaps(3), DieSpace::new(vec![DieType::Copilot], vec![4, 5]));
        spaces.insert(SpaceId::Flaps(4), DieSpace::new(vec![DieType::Copilot], vec![5, 6]));

        // Brakes spaces
        spaces.insert(SpaceId::Brakes(1), DieSpace::new(vec![DieType::Pilot], vec![2]));
        spaces.insert(SpaceId::Brakes(2), DieSpace::new(vec![DieType::Pilot], vec![4]));
        spaces.insert(SpaceId::Brakes(3), DieSpace::new(vec![DieType::Pilot], vec![6]));

        // Concentration spaces
        for i in 1..=3 {
            spaces.insert(
                SpaceId::Concentration(i),
                DieSpace::new(vec![DieType::Pilot, DieType::Copilot], vec![1, 2, 3, 4, 5, 6]),
            );
        }

        Board {
            die_spaces: spaces,
            axis_disk_position: 0,
            landing_gear_marker_position: 4,
            flaps_marker_position: 8,
            brakes_marker_position: 1,
            landing_gear_switches: [false; 3],
            flaps_switches: [false; 4],
            brakes_switches: [false; 3],
            reroll_tokens_available: 0,
            coffee_tokens_available: 0,
        }
    }

    pub fn is_die_placed(&self, die_id: DieId) -> bool {
        self.die_spaces.values().any(|s| s.die_id == Some(die_id))
    }

    pub fn get_die_id_in_space(&self, space_id: SpaceId) -> Option<DieId> {
        self.die_spaces.get(&space_id).and_then(|s| s.die_id)
    }

    pub fn space_has_die(&self, space_id: SpaceId) -> bool {
        self.get_die_id_in_space(space_id) != None
    }
}
