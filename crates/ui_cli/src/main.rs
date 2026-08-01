use game::die::DieType;
use game::die_space::SpaceId;
use game::game::{Game, PlayerAction, State};
use game::tracks_registry::{TracksKey, TracksRegistry};
use game::Difficulty;

use rand::Rng;
use std::process;

fn main() {
    println!("\n==============================");
    println!("🛬  Sky Team Game Simulator");
    println!("==============================\n");

    // Initialize the tracks registry
    let registry = TracksRegistry::new();

    // Get tracks for YUL routine landing
    let tracks_key = TracksKey {
        airport_code: "YUL".to_string(),
        difficulty: Difficulty::RoutineLanding,
    };

    let track_pair = match registry.get(tracks_key) {
        Some(pair) => pair,
        None => {
            println!("❌  Failed to load YUL routine landing tracks");
            return;
        }
    };

    println!("📍  Airport: {}", track_pair.approach_track.name);
    println!("📊  Difficulty: {:?}", track_pair.approach_track.difficulty);
    println!(
        "☁️  Starting altitude: {} ft\n",
        track_pair.altitude_track.spaces[0].altitude
    );

    loop {
        // Create a new game
        let mut game = Game::new(track_pair.approach_track.clone(), track_pair.altitude_track.clone());

        println!("🎮  Game started!\n");

        let mut round_count = 0;

        // Simulate a game
        while game.status != State::Won && !matches!(game.status, State::Lost(_)) {
            round_count += 1;
            println!("==============================");
            println!("▶️  Round {}", round_count);
            println!("==============================\n");
            println!(
                "☁️  Current altitude: {} ft",
                game.altitude_track.spaces[game.altitude_track.current_position].altitude
            );
            println!(
                "📍  Approach position: {}/{}",
                game.approach_track.current_position + 1,
                game.approach_track.spaces.len()
            );

            // Roll dice
            for die_id in game.get_available_dice(DieType::Pilot) {
                game.roll_die(die_id);
            }
            for die_id in game.get_available_dice(DieType::Copilot) {
                game.roll_die(die_id);
            }
            println!("🎲  Dice were rolled for both players.\n");

            let mut current_player = game.altitude_track.spaces[game.altitude_track.current_position].first_player;
            let mut consecutive_failures = 0;

            // Round loop: keep trying until all dice are placed or we fail too many times
            const MAX_CONSECUTIVE_FAILURES: i32 = 100;
            while consecutive_failures < MAX_CONSECUTIVE_FAILURES {
                println!(
                    "  {}'s turn:",
                    if current_player == DieType::Pilot {
                        "👨‍✈️  Pilot"
                    } else {
                        "👨‍💼  Copilot"
                    }
                );

                // Choose a die to place
                let available_dice = game.get_available_dice(current_player);
                let die_id = available_dice[0];

                // Select a reasonable space based on die value and player
                let space_id = select_random_space(current_player);

                // Do action
                let action = PlayerAction::PlaceDie {
                    die_id,
                    space_id,
                    die_roll_modifier: 0,
                };
                match game.apply_player_action(action) {
                    Ok(_) => {
                        println!(
                            "  ✅  Placed die {:?} with value {} in space {:?}",
                            die_id,
                            game.dice[&die_id].value(),
                            space_id
                        );
                        consecutive_failures = 0;
                        println!("  📊  Status: {:?}\n", game.status);
                    }
                    Err(e) => match e {
                        game::error::GameError::InvalidGameState(_)
                        | game::error::GameError::DieNotFound(_)
                        | game::error::GameError::DieSpaceNotFound(_)
                        | game::error::GameError::DieAlreadyPlaced(_) => {
                            println!(
                                "  ❌  Error while placing die {:?} with value {} in space {:?}: {}",
                                die_id,
                                game.dice[&die_id].value(),
                                space_id,
                                e
                            );
                            process::exit(1);
                        }
                        _ => {
                            println!(
                                "  ⚠️  Could not place die {:?} with value {} in space {:?}: {}",
                                die_id,
                                game.dice[&die_id].value(),
                                space_id,
                                e
                            );
                            consecutive_failures += 1;
                            println!("  📊  Status: {:?}\n", game.status);
                            continue;
                        }
                    },
                }

                // Check if doing the action ended the round or ended the game
                if game.status == State::RoundEnded
                    || game.status == State::Won
                    || matches!(game.status, State::Lost(_))
                {
                    break;
                }

                // Alternate players
                current_player = if current_player == DieType::Pilot {
                    DieType::Copilot
                } else {
                    DieType::Pilot
                };
            }

            if consecutive_failures >= MAX_CONSECUTIVE_FAILURES {
                println!("⚠️  Too many placement failures, game stuck. Ending simulation.");
                break;
            }

            // Check game status after round
            match game.status {
                State::Won => {
                    println!("==============================");
                    println!("🎉  GAME WON!");
                    println!("==============================\n");
                }
                State::Lost(reason) => {
                    println!("==============================");
                    println!("💥  GAME LOST! ({reason:?})");
                    println!("==============================\n");
                }
                State::RoundEnded => {
                    println!("✅  Round {} completed\n", round_count);
                }
                _ => {
                    println!("  ❌  Unexpected status {:?}", game.status);
                    process::exit(1);
                }
            }
        }

        println!("📊  Game Statistics:");
        println!("#️⃣  Total rounds: {}", round_count);
        println!(
            "☁️  Final altitude: {} ft",
            game.altitude_track.spaces[game.altitude_track.current_position].altitude
        );
        println!(
            "📍  Final approach position: {}/{}",
            game.approach_track.current_position + 1,
            game.approach_track.spaces.len()
        );
        println!("\n✨  Game simulation complete!\n");

        if game.status == State::Won {
            break;
        }
    }
}

fn select_random_space(player: DieType) -> SpaceId {
    match player {
        DieType::Pilot => match rand::rng().random_range(1..=5) {
            1 => SpaceId::Axis(DieType::Pilot),
            2 => SpaceId::Engine(DieType::Pilot),
            3 => SpaceId::Radio(DieType::Pilot, 1),
            4 => SpaceId::LandingGear(rand::rng().random_range(1..=3)),
            _ => SpaceId::Brakes(rand::rng().random_range(1..=3)),
            // _ => SpaceId::Concentration(rand::rng().random_range(1..=3)),
        },
        DieType::Copilot => match rand::rng().random_range(1..=4) {
            1 => SpaceId::Axis(DieType::Copilot),
            2 => SpaceId::Engine(DieType::Copilot),
            3 => SpaceId::Radio(DieType::Copilot, rand::rng().random_range(1..=2)),
            _ => SpaceId::Flaps(rand::rng().random_range(1..=4)),
            // _ => SpaceId::Concentration(rand::rng().random_range(1..=3)),
        },
    }
}
