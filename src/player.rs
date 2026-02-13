use bevy::prelude::*;

pub mod components;
mod dash;
pub mod systems;

#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
enum PlayerSet {
    Input,
    Move,
}

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            Update,
            (

                PlayerSet::Input,
                PlayerSet::Move,

                dash::PlayerInputSet,
                dash::PlayerLogicSet,
            )
                .chain(),
        )
        .add_systems(Update, dash::send_dash.in_set(dash::PlayerInputSet))
        .add_systems(Update, dash::recv_dash.in_set(dash::PlayerLogicSet))
        .add_systems(Startup, systems::spawn_player)
        .add_systems(Update, systems::player_input.in_set(PlayerSet::Input))
        .add_systems(
            Update,
            (systems::apply_velocity, systems::clamp_to_bounds).in_set(PlayerSet::Move),
        );
    }
}
