use crate::data_store::{
    Tileset,
};

use super::GameRoomState;

pub const COLLISION_FLAGS_RAMP : u32   =  1<<0;
pub const COLLISION_FLAGS_DOWN : u32   =  1<<1;
pub const COLLISION_FLAGS_UP : u32     =  1<<2;
pub const COLLISION_FLAGS_LEFT : u32   =  1<<3;
pub const COLLISION_FLAGS_RIGHT : u32  =  1<<4;

pub const TILE_BLOCK: u8        =  0;  //  []
pub const TILE_L_RAMP_FULL: u8  =  1;  //  /
pub const TILE_R_RAMP_FULL: u8  =  2;  //  \
pub const TILE_L_RAMP_BOT: u8   =  3;  //  /
pub const TILE_L_RAMP_TOP: u8   =  4;  //  /
pub const TILE_R_RAMP_BOT: u8   =  5;  //  \
pub const TILE_R_RAMP_TOP: u8   =  6;  //  \

const TILE_SIZE: i32 = Tileset::TILE_SIZE as i32;

const VERTICAL_STEP: i32   = 0x100;  // 0x100
const HORIZONTAL_STEP: i32 = 0x100;  // 0x100
const FULL_RAMP_STEP: i32  = 0x16a;  // 0x100 * sqrt(2)
const HALF_RAMP_STEP: i32  = 0x11e;  // 0x100 * sqrt(1.25)

#[derive(Copy, Clone, Debug)]
pub struct CollisionRect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl CollisionRect {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        CollisionRect { x, y, w, h }
    }

    pub fn contains_point(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }

    pub fn intersects_rect(&self, other: &CollisionRect) -> bool {
        let s1_x = self.x;
        let s2_x = self.x + self.w - 1;
        let s1_y = self.y;
        let s2_y = self.y + self.h - 1;
        let o1_x = other.x;
        let o2_x = other.x + other.w - 1;
        let o1_y = other.y;
        let o2_y = other.y + other.h - 1;
        s1_x <= o2_x && o1_x <= s2_x && s1_y <= o2_y && o1_y <= s2_y
    }
}

pub fn get_room_tile_at(room: &GameRoomState, x: i32, y: i32) -> u8 {
    if x >= 0 && y >= 0 && (x as u32) < room.width && (y as u32) < room.height {
        room.fx[(room.width * y as u32 + x as u32) as usize] & 0x0f
    } else {
        TILE_BLOCK
    }
}

pub fn room_tiles_block_point(room: &GameRoomState, x: i32, y: i32) -> bool {
    if x < 0 || y < 0 { return true; }
    let tile = get_room_tile_at(room, x/TILE_SIZE, y/TILE_SIZE);
    tile == TILE_BLOCK
}

pub fn room_tiles_block_rect(room: &GameRoomState, rect: &CollisionRect) -> bool {
    room_tiles_block_point(room, rect.x, rect.y) ||
        room_tiles_block_point(room, rect.x + rect.w - 1, rect.y) ||
        room_tiles_block_point(room, rect.x, rect.y + rect.h - 1) ||
        room_tiles_block_point(room, rect.x + rect.w - 1, rect.y + rect.h - 1)
}

fn h_move(rect: &mut CollisionRect, room: &GameRoomState, sx: i32, steps: &mut i32) -> u32 {
    if rect.x + sx < 0 {
        rect.x = 0;
        *steps -= HORIZONTAL_STEP;
        return COLLISION_FLAGS_LEFT;
    }

    let rx = if sx < 0 { rect.x } else { rect.x + rect.w - 1 };
    let tx = (rx + sx) / TILE_SIZE;

    let ty_top = rect.y / TILE_SIZE;
    let ty_bot = (rect.y + rect.h - 1) / TILE_SIZE;
    for ty in (ty_top..=ty_bot).rev() {
        let tile = get_room_tile_at(room, tx, ty);
        match tile {
            TILE_BLOCK => {
                *steps -= HORIZONTAL_STEP;
                return if sx > 0 { COLLISION_FLAGS_RIGHT } else { COLLISION_FLAGS_LEFT };
            }

            TILE_L_RAMP_FULL => {
                if ty < ty_bot {
                    // ramp above foot level
                    *steps -= HORIZONTAL_STEP;
                    return if sx > 0 { COLLISION_FLAGS_RIGHT } else { COLLISION_FLAGS_LEFT };
                }
                let ix = (rx + sx) % TILE_SIZE;
                let iy = (rect.y + rect.h - 1) % TILE_SIZE;
                if iy >= TILE_SIZE - 1 - ix { // under ramp
                    if sx < 0 {
                        *steps -= HORIZONTAL_STEP;
                        return COLLISION_FLAGS_LEFT;
                    }
                    rect.x += 1;
                    rect.y -= 1;
                    *steps -= FULL_RAMP_STEP;
                    return COLLISION_FLAGS_RAMP;
                }
            }

            TILE_R_RAMP_FULL => {
                if ty < ty_bot {
                    // ramp above foot level
                    *steps -= HORIZONTAL_STEP;
                    return if sx > 0 { COLLISION_FLAGS_RIGHT } else { COLLISION_FLAGS_LEFT };
                }
                let ix = (rx + sx) % TILE_SIZE;
                let iy = (rect.y + rect.h - 1) % TILE_SIZE;
                if iy >= ix { // under ramp
                    if sx > 0 {
                        // ramp from the wrong size
                        *steps -= HORIZONTAL_STEP;
                        return COLLISION_FLAGS_RIGHT;
                    }
                    rect.x -= 1;
                    rect.y -= 1;
                    *steps -= FULL_RAMP_STEP;
                    return COLLISION_FLAGS_RAMP;
                }
            }

            TILE_L_RAMP_TOP => {
                if ty < ty_bot {
                    // ramp above foot level
                    *steps -= HORIZONTAL_STEP;
                    return if sx > 0 { COLLISION_FLAGS_RIGHT } else { COLLISION_FLAGS_LEFT };
                }
                let ix = (rx + sx) % TILE_SIZE;
                let iy = (rect.y + rect.h - 1) % TILE_SIZE;
                if 2*iy >= TILE_SIZE - 1 - ix { // under ramp
                    if sx < 0 {
                        // ramp from the wrong size
                        *steps -= HORIZONTAL_STEP;
                        return COLLISION_FLAGS_LEFT;
                    }
                    rect.x += 1;
                    rect.y -= 1;
                    *steps -= HALF_RAMP_STEP;
                    return COLLISION_FLAGS_RAMP;
                }
            }

            TILE_L_RAMP_BOT => {
                if ty < ty_bot {
                    // ramp above foot level
                    *steps -= HORIZONTAL_STEP;
                    return if sx > 0 { COLLISION_FLAGS_RIGHT } else { COLLISION_FLAGS_LEFT };
                }
                let ix = (rx + sx) % TILE_SIZE;
                let iy = (rect.y + rect.h - 1) % TILE_SIZE;
                if 2*iy - TILE_SIZE >= TILE_SIZE - 1 - ix { // under ramp
                    if sx < 0 {
                        // ramp from the wrong size
                        *steps -= HORIZONTAL_STEP;
                        return COLLISION_FLAGS_LEFT;
                    }
                    rect.x += 1;
                    rect.y -= 1;
                    *steps -= HALF_RAMP_STEP;
                    return COLLISION_FLAGS_RAMP;
                }
            }

            TILE_R_RAMP_TOP => {
                if ty < ty_bot {
                    // ramp above foot level
                    *steps -= HORIZONTAL_STEP;
                    return if sx > 0 { COLLISION_FLAGS_RIGHT } else { COLLISION_FLAGS_LEFT };
                }
                let ix = (rx + sx) % TILE_SIZE;
                let iy = (rect.y + rect.h - 1) % TILE_SIZE;
                if 2*iy >= ix { // under ramp
                    if sx > 0 {
                        // ramp from the wrong size
                        *steps -= HORIZONTAL_STEP;
                        return COLLISION_FLAGS_RIGHT;
                    }
                    rect.x -= 1;
                    rect.y -= 1;
                    *steps -= HALF_RAMP_STEP;
                    return COLLISION_FLAGS_RAMP;
                }
            }

            TILE_R_RAMP_BOT => {
                if ty < ty_bot {
                    // ramp above foot level
                    *steps -= HORIZONTAL_STEP;
                    return if sx > 0 { COLLISION_FLAGS_RIGHT } else { COLLISION_FLAGS_LEFT };
                }
                let ix = (rx + sx) % TILE_SIZE;
                let iy = (rect.y + rect.h - 1) % TILE_SIZE;
                if 2*iy - TILE_SIZE >= ix { // under ramp
                    if sx > 0 {
                        // ramp from the wrong size
                        *steps -= HORIZONTAL_STEP;
                        return COLLISION_FLAGS_RIGHT;
                    }
                    rect.x -= 1;
                    rect.y -= 1;
                    *steps -= HALF_RAMP_STEP;
                    return COLLISION_FLAGS_RAMP;
                }
            }

            _ => {}
        }
    }

    rect.x += sx;
    *steps -= HORIZONTAL_STEP;
    0
}

fn v_move(rect: &mut CollisionRect, room: &GameRoomState, sy: i32, steps: &mut i32) -> u32 {
    *steps -= VERTICAL_STEP;

    if rect.y + sy < 0 {
        rect.y = 0;
        return COLLISION_FLAGS_UP;
    }

    let ry = if sy < 0 { rect.y } else { rect.y + rect.h - 1 };
    let ty = (ry + sy) / TILE_SIZE;

    let tx_left = rect.x / TILE_SIZE;
    let tx_right = (rect.x + rect.w - 1) / TILE_SIZE;
    for tx in tx_left..=tx_right {
        let tile = get_room_tile_at(room, tx, ty);
        match tile {
            TILE_BLOCK => {
                return if sy < 0 { COLLISION_FLAGS_UP } else { COLLISION_FLAGS_DOWN };
            }

            TILE_L_RAMP_FULL => {
                if sy < 0 { return COLLISION_FLAGS_UP; }
                if tx < tx_right {
                    // hanging over ramp
                    return COLLISION_FLAGS_DOWN;
                }

                let ix = (rect.x + rect.w - 1) % TILE_SIZE;
                let iy = (ry + 1) % TILE_SIZE;
                if iy >= TILE_SIZE - 1 - ix {
                    return COLLISION_FLAGS_DOWN;
                }
            }

            TILE_R_RAMP_FULL => {
                if sy < 0 { return COLLISION_FLAGS_UP; }
                if tx > tx_left {
                    // hanging over ramp
                    return COLLISION_FLAGS_DOWN;
                }

                let ix = rect.x % TILE_SIZE;
                let iy = (ry + 1) % TILE_SIZE;
                if iy >= ix {
                    return COLLISION_FLAGS_DOWN;
                }
            }

            TILE_L_RAMP_TOP => {
                if sy < 0 { return COLLISION_FLAGS_UP; }
                if tx < tx_right {
                    // hanging over ramp
                    return COLLISION_FLAGS_DOWN;
                }

                let ix = (rect.x + rect.w - 1) % TILE_SIZE;
                let iy = (ry + 1) % TILE_SIZE;
                if 2*iy >= TILE_SIZE - 1 - ix {
                    return COLLISION_FLAGS_DOWN;
                }
            }

            TILE_L_RAMP_BOT => {
                if sy < 0 { return COLLISION_FLAGS_UP; }
                if tx < tx_right && (ry + 1) % TILE_SIZE >= TILE_SIZE/2 {
                    // hanging over ramp
                    return COLLISION_FLAGS_DOWN;
                }

                let ix = (rect.x + rect.w - 1) % TILE_SIZE;
                let iy = (ry + 1) % TILE_SIZE;
                if 2*iy - TILE_SIZE >= TILE_SIZE - 1 - ix {
                    return COLLISION_FLAGS_DOWN;
                }
            }

            TILE_R_RAMP_TOP => {
                if sy < 0 { return COLLISION_FLAGS_UP; }
                if tx > tx_left {
                    // hanging over ramp
                    return COLLISION_FLAGS_DOWN;
                }

                let ix = rect.x % TILE_SIZE;
                let iy = (ry + 1) % TILE_SIZE;
                if 2*iy >= ix {
                    return COLLISION_FLAGS_DOWN;
                }
            }

            TILE_R_RAMP_BOT => {
                if sy < 0 { return COLLISION_FLAGS_UP; }
                if tx > tx_left && (ry + 1) % TILE_SIZE >= TILE_SIZE/2 {
                    // hanging over ramp
                    return COLLISION_FLAGS_DOWN;
                }

                let ix = rect.x % TILE_SIZE;
                let iy = (ry + 1) % TILE_SIZE;
                if 2*iy - TILE_SIZE >= ix {
                    return COLLISION_FLAGS_DOWN;
                }
            }

            _ => {}
        }
    }

    rect.y += sy;
    0
}

pub fn collision_move(rect: &mut CollisionRect, room: &GameRoomState, dx: i32, dy: i32) -> u32 {
    if dx == 0 && dy == 0 { return 0; }
    let sx = if dx < 0 { -1 } else { 1 };
    let sy = if dy < 0 { -1 } else { 1 };

    if dx == 0 {
        let mut flags = 0;
        let mut steps = dy.abs() << 8;
        while steps > 0 {
            flags |= v_move(rect, room, sy, &mut steps);
        }
        return flags;
    }

    if dy == 0 {
        let mut flags = 0;
        let mut steps = dx.abs() << 8;
        while steps > 0 {
            flags |= h_move(rect, room, sx, &mut steps);
        }
        return flags;
    }

    let dx = if dx < 0 { -dx } else { dx };
    let dy = if dy > 0 { -dy } else { dy };
    let mut error = dx + dy;
    let mut flags = 0;
    let mut steps = (dx - dy) << 8;
    while steps > 0 {
        let e2 = 2 * error;
        if e2 >= dy {
            error += dy;
            flags |= h_move(rect, room, sx, &mut steps);
        }
        if e2 <= dx {
            error += dx;
            flags |= v_move(rect, room, sy, &mut steps);
        }
    }
    flags
}
