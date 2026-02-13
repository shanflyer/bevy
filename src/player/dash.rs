use bevy::prelude::*;
use crate::messages::DashMessage;
#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
pub struct PlayerInputSet;
#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
pub struct PlayerLogicSet;

pub fn send_dash(
    keyboard:Res<ButtonInput<KeyCode>>,
    mut w:MessageWriter<DashMessage>,
){
    if keyboard.just_pressed(KeyCode::Space) {
        w.write(DashMessage);
        println!("SEND");
    }
}

pub fn recv_dash(mut r:MessageReader<DashMessage>){
    for _ in r.read() {
        println!("RECV");
    }
}