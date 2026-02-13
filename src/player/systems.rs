use bevy::prelude::*;
use super::components::{Player, Velocity};

pub fn spawn_player(mut commands: Commands) {
    commands
        .spawn_empty()
        .insert((
            Player,
            Velocity::default(),
            Sprite {
                color: Color::srgb(0.2, 0.9, 0.4),
                custom_size: Some(Vec2::new(80.0, 80.0)),
                ..default()
            },
            Transform::default(),
        ));
}


pub fn player_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut q: Query<&mut Velocity, With<Player>>,
) {
    let Ok(mut vel) = q.single_mut() else { return; };

    let mut dir = Vec2::ZERO;
    for key in keyboard.get_pressed() {
        match key {
            KeyCode::KeyW | KeyCode::ArrowUp => dir.y += 1.0,
            KeyCode::KeyS | KeyCode::ArrowDown => dir.y -= 1.0,
            KeyCode::KeyA | KeyCode::ArrowLeft => dir.x -= 1.0,
            KeyCode::KeyD | KeyCode::ArrowRight => dir.x += 1.0,
            _ => {}
        }
    }

    // ✅ 你原来这里的逻辑是反的；正确写法就是 dir != 0 才 normalize
    if dir.length_squared() > 0.0 {
        dir = dir.normalize();
    }

    let speed = 300.0;
    vel.0 = dir * speed;
}

pub fn apply_velocity(
    mut q: Query<(&Velocity, &mut Transform), With<Player>>,
    time: Res<Time>,
) {
    let Ok((vel, mut tf)) = q.single_mut() else { return; };
    let delta = vel.0 * time.delta_secs();
    tf.translation.x += delta.x;
    tf.translation.y += delta.y;
}

pub fn clamp_to_bounds(mut q: Query<&mut Transform, With<Player>>) {
    let Ok(mut tf) = q.single_mut() else { return; };

    let min = Vec2::new(-600.0, -320.0);
    let max = Vec2::new(600.0, 320.0);

    tf.translation.x = tf.translation.x.clamp(min.x, max.x);
    tf.translation.y = tf.translation.y.clamp(min.y, max.y);
}
