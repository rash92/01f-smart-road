use crate::constants::*;
use crate::vehicle::{Direction, Route, Vehicle};
use rand::Rng;
use std::time::{Duration, Instant};

impl Vehicle {
    /// Check if a vehicle can spawn in a given lane
    pub fn can_spawn(
        vehicles: &[Vehicle],
        direction: Direction,
        route: Route,
        current_instant: Instant,
        last_spawn: Option<Instant>,
        spawn_cooldown: Duration,
    ) -> bool {
        const MIN_SPAWN_INTERVAL: Duration = Duration::from_millis(240);

        // Time check
        if let Some(last) = last_spawn {
            if current_instant.duration_since(last) < MIN_SPAWN_INTERVAL {
                return false;
            }
        }

        // Lane-aware distance check
        for v in vehicles
            .iter()
            .filter(|v| v.direction == direction && v.route == route)
        {
            let distance = match direction {
                Direction::North => SCREEN_BOTTOM_Y - v.y,
                Direction::South => v.y + (VEHICLE_MAX as i32),
                Direction::East => v.x + (VEHICLE_MAX as i32),
                Direction::West => SCREEN_RIGHT_X - v.x,
            };

            if distance < SAFE_DISTANCE + VEHICLE_MAX as i32 {
                return false;
            }
        }
        true
    }

    /// Generate a random route
    pub fn gen_random_route(rng: &mut impl Rng) -> Route {
        match rng.random_range(0..=2) {
            0 => Route::Left,
            1 => Route::Straight,
            2 => Route::Right,
            _ => unreachable!(),
        }
    }

    /// Generate a random direction
    pub fn gen_random_direction(rng: &mut impl Rng) -> Direction {
        let random_dir = match rng.random_range(0..=3) {
            0 => Direction::North,
            1 => Direction::South,
            2 => Direction::East,
            3 => Direction::West,
            _ => unreachable!(),
        };
        random_dir
    }

    /// Generate a random velocity tier
    #[allow(dead_code)]
    pub fn gen_random_velocity(rng: &mut impl Rng) -> crate::vehicle_backup::VelocityTier {
        match rng.random_range(0..3) {
            0 => crate::vehicle_backup::VelocityTier::Slow,
            1 => crate::vehicle_backup::VelocityTier::Medium,
            2 => crate::vehicle_backup::VelocityTier::Fast,
            _ => unreachable!(),
        }
    }
}
