use crate::altitude_track_factory::create_altitude_track;
use crate::approach_track_factory::{
    create_hnd_routine_landing, create_lhr_routine_landing, create_yul_routine_landing,
};
use crate::tracks::{AltitudeTrack, ApproachTrack, Difficulty};

use std::collections::HashMap;

#[derive(Clone)]
pub struct TrackPair {
    pub approach_track: ApproachTrack,
    pub altitude_track: AltitudeTrack,
}

#[derive(PartialEq, Eq, Hash, Clone)]
pub struct TracksKey {
    pub airport_code: String,
    pub difficulty: Difficulty,
}

// Registry for approach tracks
pub struct TracksRegistry {
    tracks: HashMap<TracksKey, TrackPair>,
}

impl TracksRegistry {
    pub fn new() -> Self {
        let mut track_registry = TracksRegistry { tracks: HashMap::new() };
        track_registry.add(create_yul_routine_landing());
        track_registry.add(create_lhr_routine_landing());
        track_registry.add(create_hnd_routine_landing());
        track_registry
    }

    pub fn get(&self, key: TracksKey) -> Option<TrackPair> {
        self.tracks.get(&key).cloned()
    }

    fn add(&mut self, approach_track: ApproachTrack) {
        let altitude_track = create_altitude_track(approach_track.difficulty);
        self.tracks.insert(
            TracksKey {
                airport_code: approach_track.abbreviation.clone(),
                difficulty: approach_track.difficulty.clone(),
            },
            TrackPair {
                approach_track,
                altitude_track,
            },
        );
    }
}
