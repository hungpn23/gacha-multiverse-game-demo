mod coins;
mod generation;
mod river;
mod terrain;
mod traffic;
mod visuals;

use std::collections::HashSet;

use bevy::prelude::*;

use crate::{game::GameState, player::Player};

use self::{
    coins::{
        CoinCount, collect_coins, hide_coin_hud, reset_coin_count, show_coin_count, show_coin_hud,
    },
    generation::{WorldGenerator, reset_world, update_world},
    river::{move_logs, ride_logs},
    traffic::{check_vehicle_collision, move_trains, move_vehicles},
    visuals::setup_scene,
};

pub use self::visuals::apply_matte_material;

pub struct ScenePlugin;

#[derive(Default, Resource)]
pub struct BlockedCells(pub HashSet<IVec3>);

#[derive(Component)]
struct Lane {
    row_index: i32,
}

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BlockedCells>();
        app.init_resource::<WorldGenerator>();
        app.init_resource::<CoinCount>();
        app.insert_resource(ClearColor(Color::srgb(0.75, 0.86, 0.91)));
        app.insert_resource(GlobalAmbientLight {
            brightness: 250.0,
            ..default()
        });
        app.add_systems(Startup, setup_scene);
        app.add_systems(Startup, show_coin_count);
        app.add_systems(OnEnter(GameState::Playing), show_coin_hud);
        app.add_systems(OnExit(GameState::Playing), hide_coin_hud);

        let update_world = update_world.after(crate::camera::adjust_camera);

        app.add_systems(Update, update_world.run_if(in_state(GameState::Playing)));
        app.add_systems(Update, move_vehicles.run_if(in_state(GameState::Playing)));
        app.add_systems(Update, move_trains.run_if(in_state(GameState::Playing)));
        app.add_systems(Update, move_logs.run_if(in_state(GameState::Playing)));

        let ride_logs = ride_logs.after(move_logs);
        let ride_logs = ride_logs.after(Player::handle_movement);

        app.add_systems(Update, ride_logs.run_if(in_state(GameState::Playing)));

        let collision = check_vehicle_collision.after(move_vehicles);
        let collision = collision.after(move_trains);
        let collision = collision.after(Player::handle_movement);

        app.add_systems(Update, collision.run_if(in_state(GameState::Playing)));

        let collect_coins = collect_coins.after(Player::handle_movement);

        app.add_systems(Update, collect_coins.run_if(in_state(GameState::Playing)));
        app.add_systems(OnExit(GameState::GameOver), reset_world);
        app.add_systems(OnExit(GameState::GameOver), reset_coin_count);
    }
}
