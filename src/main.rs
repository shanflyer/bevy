use bevy::prelude::*;
mod player;
mod messages;

use player::PlayerPlugin;
use messages::DashMessage;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_message::<DashMessage>()
        .add_systems(Startup, setup_camera)
        .add_plugins(PlayerPlugin)
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d); // 0.18 推荐写法
}

