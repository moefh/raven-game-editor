use crate::data_store::{
    DataStore,
    Room,
    RoomTrigger,
    RoomTriggerType,
    RoomEntityDirection,
    Tileset,
    Sprite,
};
use crate::image::{
    ImageCollection,
    TextureSlot,
};

use super::{
    DrawInfo,
};
use super::super::{
    WindowContext,
};
use super::super::editors::{
    RoomSize,
};

pub const TILE_SIZE: f32 = Tileset::TILE_SIZE as f32;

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

pub fn draw_sprite(
    ui: &mut egui::Ui,
    wc: &mut WindowContext,
    sprite: &Sprite,
    frame: u32,
    x: i16,
    y: i16,
    draw_info: &DrawInfo,
) {
    let sprite_pos = egui::Vec2::new(x as f32, y as f32);
    let sprite_size = egui::Vec2::new(sprite.width as f32, sprite.height as f32);
    let sprite_uv = sprite.get_item_uv(frame);

    let draw_rect = egui::Rect::from_min_size(
        draw_info.pos + draw_info.zoom * sprite_pos,
        draw_info.zoom * sprite_size
    );
    let texture = sprite.texture(wc.tex_man, wc.egui.ctx, TextureSlot::Transparent);
    egui::Image::from_texture((texture.id(), sprite_size)).uv(sprite_uv).paint_at(ui, draw_rect);
}
