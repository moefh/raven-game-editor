use crate::data_store::{
    DataStore,
    Room,
    RoomTrigger,
    RoomTriggerType,
    RoomEntityDirection,
    Tileset,
};

use super::super::editors::{
    RoomSize,
};

pub struct RoomPosition {
    pub x: i32,
    pub y: i32,
}

impl RoomPosition {
    pub fn new(x: i32, y: i32) -> Self {
        RoomPosition { x, y }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Direction {
    Right,
    Left,
}

impl Direction {
    pub fn from_room_entity(dir: RoomEntityDirection) -> Self {
        match dir {
            RoomEntityDirection::Right => { Direction::Right }
            RoomEntityDirection::Left => { Direction::Left }
        }
    }

    pub fn from_dx(dx: i32) -> Self {
        if dx < 0 {
            Direction::Left
        } else {
            Direction::Right
        }
    }

    pub fn dx(self) -> i32 {
        match self {
            Direction::Right => { 1 }
            Direction::Left => { -1 }
        }
    }

    pub fn flip(self) -> Self {
        match self {
            Direction::Right => { Direction::Left }
            Direction::Left => { Direction::Right }
        }
    }
}

impl From<u8> for Direction {
    fn from(val: u8) -> Self {
        if val != 0 {
            Direction::Left
        } else {
            Direction::Right
        }
    }
}

impl From<RoomEntityDirection> for Direction {
    fn from(val: RoomEntityDirection) -> Self {
        match val {
            RoomEntityDirection::Left => { Direction::Left }
            RoomEntityDirection::Right => { Direction::Right }
        }
    }
}

pub fn get_room_player_spawn(room: &Room) -> Option<&RoomTrigger> {
    room.triggers.iter().find(|tr| matches!(tr.trigger_type, RoomTriggerType::PlayerSpawn {..}))
}

pub fn get_room_size(room: &Room, store: &DataStore) -> RoomSize {
    let room_size_in_tiles = RoomSize::from_room(room, &store.assets.maps);
    RoomSize::new(room_size_in_tiles.width * Tileset::TILE_SIZE, room_size_in_tiles.height * Tileset::TILE_SIZE)
}

pub fn get_trigger_prompt_button(prompt: &str) -> (Option<u32>, &str) {
    let mut bytes = prompt.bytes();
    if let Some(prefix) = bytes.next() && prefix == b'!' && let Some(button) = bytes.next() && button < 128 {
        let btn = match button {
            b'B' | b'b' => { 0 }
            b'A' | b'a' => { 1 }
            b'Y' | b'y' => { 2 }
            b'X' | b'x' => { 3 }
            _ => { 0 }
        };
        if let Some(space) = bytes.next() && space == b' ' {
            (Some(btn), &prompt[3..])
        } else {
            (Some(btn), &prompt[2..])
        }
    } else {
        (None, prompt)
    }
}
