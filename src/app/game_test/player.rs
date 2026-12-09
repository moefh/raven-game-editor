use crate::data_store::{
    DataStore,
    Tileset,
    SpriteAnimation,
    RoomTriggerType,
};

use super::{
    Direction,
    WindowContext,
    GameAssets,
    GameState,
    Enemy,
    Bullet,
    Animation,
    AnimationDrawInfo,
    DrawInfo,
};
use super::controller::{*};
use super::collision::{*};
use super::util::{*};

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq)]
pub enum PlayerState {
    Stand,
    Walk,
    Jump,
    Fall,
    Fall2,
    Crouch,
    Float,
    Awaken,
    Look,
    Dead,
}

impl PlayerState {
    pub fn from_value(value: u8) -> Self {
        match value {
            0 => { PlayerState::Stand  }
            1 => { PlayerState::Walk   }
            2 => { PlayerState::Jump   }
            3 => { PlayerState::Fall   }
            4 => { PlayerState::Fall2  }
            5 => { PlayerState::Crouch }
            6 => { PlayerState::Float  }
            7 => { PlayerState::Awaken }
            8 => { PlayerState::Look }
            9 => { PlayerState::Dead   }
            _ => { PlayerState::Stand  }
        }
    }

    fn get_anim_loop(self, no_arm: bool) -> usize {
        let loop_index = match self {
            PlayerState::Stand  => { 0 }
            PlayerState::Walk   => { 1 }
            PlayerState::Jump   => { 2 }
            PlayerState::Fall   => { 3 }
            PlayerState::Fall2  => { 4 }
            PlayerState::Crouch => { 5 }
            PlayerState::Float  => { 6 }
            PlayerState::Awaken => { 7 }
            PlayerState::Look   => { 8 }
            PlayerState::Dead   => { 9 }
        };
        loop_index + if no_arm { 10 } else { 0 }
    }
}

pub struct Player {
    pub x: i32,
    pub y: i32,
    pub dx: i32,                    // 24.8 fixpoint
    pub dy: i32,                    // 24.8 fixpoint
    pub suit_index: usize,          // index for player_char.suits[]
    pub suit_weapon_index: usize,   // index for player_char.suits[suit_index].weapons[]
    pub cycle_suit: bool,
    pub health: u16,
    pub max_health: u16,
    pub damage_frames_left: u32,
    pub state: PlayerState,
    pub direction: Direction,
    pub weapon_frames_left: u32,
    pub weapon: Option<usize>,      // currently shooting index for player_char.weapons[]
    pub ammo: Vec<u16>,
    pub shoot_wait: u32,
    pub shoot: bool,
    pub last_shot_frame: u32,
    pub char_anim: Animation,
    pub weapon_anim: Animation,
}

impl Player {
    const NUM_DAMAGE_FRAMES_TOTAL: u32 = 120;
    const NUM_DAMAGE_FRAMES_BLINK: u32 = 114;

    pub fn new() -> Self {
        Player {
            x: 0,
            y: 0,
            dx: 0,
            dy: 0,
            suit_index: 0,
            suit_weapon_index: 0,
            cycle_suit: false,
            health: 0,
            max_health: 0,
            damage_frames_left: 0,
            state: PlayerState::Stand,
            direction: Direction::Right,
            weapon_frames_left: 0,
            weapon: None,
            ammo: vec![0, 8],
            shoot_wait: 0,
            shoot: false,
            last_shot_frame: 0,
            char_anim: Animation::new(),
            weapon_anim: Animation::new(),
        }
    }

    pub fn reset(&mut self) {
        self.x = 0;
        self.y = 0;
        self.direction = Direction::Right;
        self.dx = 0;
        self.dy = 0;
        self.health = 0;
        self.max_health = 0;
        self.suit_index = 0;
        self.suit_weapon_index = 0;
        self.damage_frames_left = 0;
        self.state = PlayerState::Stand;
        self.char_anim.clear();
        self.weapon_anim.clear();
        self.weapon_frames_left = 0;
        self.weapon = None;
        self.ammo.retain_mut(|a| { *a = 0; true });
        self.shoot_wait = 0;
        self.shoot = false;
        self.last_shot_frame = 0;
    }

    pub fn load(&mut self, assets: &GameAssets) {
        if let Some(player_spawn) = get_room_player_spawn(assets.room) {
            self.x = player_spawn.x as i32 + (4 * Tileset::TILE_SIZE as i32 - assets.char_anim.clip_rect.w) / 2;
            self.y = player_spawn.y as i32 + 4 * Tileset::TILE_SIZE as i32 - assets.char_anim.clip_rect.h;
            self.direction = if let RoomTriggerType::PlayerSpawn { direction } = player_spawn.trigger_type {
                direction.value().into()
            } else {
                Direction::Right
            };
        } else {
            self.x = 0;
            self.y = 0;
            self.direction = Direction::Right;
        }

        self.dx = 0;
        self.dy = 0;
        self.health = 640;
        self.max_health = 640;
        self.damage_frames_left = 0;
        self.state = PlayerState::Stand;
        self.char_anim.load_anim_id(assets.char_anim.asset.id);
        self.weapon_anim.clear();
        self.weapon_frames_left = 0;
        self.weapon = None;
        self.ammo.retain_mut(|a| { *a = 0; true });
        self.shoot_wait = 0;
        self.shoot = false;
        self.last_shot_frame = 0;
    }

    pub fn set_state(&mut self, state: PlayerState) {
        self.state = state;
        self.char_anim.frame = 0;
    }

    fn cycle_suit(&mut self, assets: &mut GameAssets, game_state: &GameState) {
        if assets.player_char.suits.is_empty() { return; }
        let orig_suit_index = self.suit_index;
        loop {
            self.suit_index = (self.suit_index + 1) % assets.player_char.suits.len();
            if self.suit_index == orig_suit_index { break; }
            if let Some(suit) = assets.player_char.suits.get(self.suit_index) &&
                (suit.req_upgrade_id == 0xffff || game_state.is_upgrade_set(suit.req_upgrade_id)) &&
                let Some(old_anim) = self.char_anim.get_anim(assets.store) &&
                let Some(new_anim) = assets.store.assets.animations.get(&suit.anim_id) {
                    let new_y = self.y + old_anim.clip_rect.h - new_anim.clip_rect.h;
                    let rect = CollisionRect::new(self.x, new_y, new_anim.clip_rect.w, new_anim.clip_rect.h);
                    if ! room_tiles_block_rect(&game_state.room, &rect) {
                        self.y = new_y;
                        self.weapon = None;
                        self.weapon_frames_left = 0;
                        self.char_anim.load_anim_id(suit.anim_id);
                        if let Some(char_anim) = self.char_anim.get_anim(assets.store) {
                            assets.char_anim = char_anim;
                        }
                        break;
                    }
                }
        }
    }

    fn cycle_weapon(&mut self, assets: &GameAssets, game_state: &GameState) {
        if let Some(suit) = assets.player_char.suits.get(self.suit_index) {
            if suit.weapon_indices.is_empty() { return; }
            let orig_weapon_index = self.suit_weapon_index;
            loop {
                self.suit_weapon_index = (self.suit_weapon_index + 1) % suit.weapon_indices.len();
                if self.suit_weapon_index == orig_weapon_index { break; }
                if let Some(weapon_index) = suit.weapon_indices.get(self.suit_weapon_index) &&
                    let Some(weapon) = assets.player_char.weapons.get(*weapon_index as usize) &&
                    (weapon.req_collectable_id == 0xffff || game_state.is_collectable_set(weapon.req_collectable_id)) {
                        break;
                    }
            }
        }
    }

    fn get_weapon_index(&self, assets: &GameAssets, game_state: &GameState) -> Option<usize> {
        if let Some(suit) = assets.player_char.suits.get(self.suit_index) &&
            let Some(weapon_index) = suit.weapon_indices.get(self.suit_weapon_index) &&
            *weapon_index != 0xff &&
            let Some(weapon) = assets.player_char.weapons.get(*weapon_index as usize) &&
            (weapon.req_collectable_id == 0xffff || game_state.is_collectable_set(weapon.req_collectable_id)) {
                Some(*weapon_index as usize)
            } else {
                None
            }
    }

    pub fn control(&mut self, pad: &Controller, frame_counter: u32, assets: &GameAssets, game_state: &GameState) {
        let moveset = if let Some(suit) = assets.player_char.suits.get(self.suit_index) &&
             let Some(moveset) = assets.player_char.movesets.get(suit.moveset1_index as usize) {
                 moveset
             } else {
                 return;
             };

        let (jump_pressed, shoot_held) = if pad.held(ALT_BUTTON) {
            if pad.pressed(ALT_CYCLE_SUIT_BUTTON) { self.cycle_suit = true; }
            if pad.pressed(ALT_CYCLE_WEAPON_BUTTON) { self.cycle_weapon(assets, game_state); }
            (false, false)
        } else {
            (pad.pressed(JUMP_BUTTON), pad.held(SHOOT_BUTTON))
        };
        let weapon_index = if shoot_held {
            self.get_weapon_index(assets, game_state)
        } else {
            None
        };
        if let Some(weapon_index) = weapon_index && let Some(weapon) = assets.player_char.weapons.get(weapon_index) {
            self.weapon_frames_left = weapon.shoot.anim_len as u32;
            if self.weapon.is_none_or(|w| w != weapon_index) {
                self.weapon = Some(weapon_index);
                self.weapon_anim.load_anim_id(weapon.shoot.anim_id);
            }
            if self.shoot_wait == 0 && frame_counter.saturating_sub(self.last_shot_frame) > weapon.bullet.interval as u32 {
                if weapon.bullet.initial_delay as u32 > 0 {
                    self.shoot_wait = weapon.bullet.initial_delay as u32;
                } else {
                    self.shoot_wait = 1;  // will shoot immediatelly below
                }
            }
        }

        if self.shoot_wait > 0 {
            self.shoot_wait -= 1;
            if self.shoot_wait == 0 {
                self.last_shot_frame = frame_counter;
                self.shoot = true;
            }
        }

        // walk
        if self.state == PlayerState::Stand || self.state == PlayerState::Walk || self.state == PlayerState::Crouch {
            if self.state != PlayerState::Walk && pad.held(GAMEPAD_RIGHT|GAMEPAD_LEFT) {
                self.set_state(PlayerState::Walk);
            } else if self.state == PlayerState::Walk && ! pad.held(GAMEPAD_RIGHT|GAMEPAD_LEFT) {
                self.set_state(PlayerState::Stand);
            }
        }

        // change direction
        if pad.held(GAMEPAD_RIGHT|GAMEPAD_LEFT) {
            self.direction = if pad.held(GAMEPAD_RIGHT) { Direction::Right } else { Direction::Left };
        }

        // crouch
        if self.state == PlayerState::Stand && pad.held(GAMEPAD_DOWN) {
            self.set_state(PlayerState::Crouch);
        }
        if self.state == PlayerState::Crouch && (pad.pressed(GAMEPAD_UP) || jump_pressed) {
            self.set_state(PlayerState::Stand);
        }

        // limit x speed
        if pad.held(GAMEPAD_RIGHT) {
            self.dx += moveset.dx_accel as i32;
            if self.dx > moveset.dx_max as i32 { self.dx = moveset.dx_max as i32; }
        }
        if pad.held(GAMEPAD_LEFT) {
            self.dx -= moveset.dx_accel as i32;
            if self.dx < -moveset.dx_max as i32 { self.dx = -moveset.dx_max as i32; }
        }

        // jump
        if (self.state == PlayerState::Stand || self.state == PlayerState::Walk) && jump_pressed {
            self.dy = moveset.dy_jump_start as i32;
            self.set_state(PlayerState::Jump);
        }

        // hold jump / start fall
        if self.state == PlayerState::Jump {
            if pad.held(JUMP_BUTTON) && self.dy < 0 {
                self.dy += moveset.dy_jump_hold as i32;
            } else {
                self.set_state(PlayerState::Fall);
            }
        }

        // apply gravity
        if self.state != PlayerState::Stand && self.state != PlayerState::Walk && self.state != PlayerState::Crouch {
            self.dy += moveset.dy_gravity as i32;
        }
        if self.dy > moveset.dy_max as i32 {
            self.dy = moveset.dy_max as i32;
        }
    }

    fn collect_items(
        &mut self,
        game_assets: &GameAssets,
        pad: &Controller,
        game_state: &mut GameState,
        enemies: &mut Vec<Enemy>
    ) {
        let player_anim = game_assets.char_anim;
        for trigger in &game_assets.room.triggers {
            match trigger.trigger_type {
                RoomTriggerType::WallButton {
                    width,
                    height,
                    set_effect_id,
                    req_flag_id,
                    deny_flag_id,
                    req_collectable_id,
                    ..
                } => {
                    if ! game_state.is_effect_activated(set_effect_id) {
                        let has_col_requirements = req_collectable_id == u16::MAX ||
                            game_state.is_collectable_set(req_collectable_id);
                        let has_flag_requirements = (req_flag_id == u16::MAX || game_state.is_flag_set(req_flag_id)) &&
                            (deny_flag_id == u16::MAX || ! game_state.is_flag_set(deny_flag_id));
                        if has_col_requirements && has_flag_requirements && pad.pressed(INTERACT_BUTTON) {
                            let player_rect = CollisionRect::new(
                                self.x,
                                self.y,
                                player_anim.clip_rect.w,
                                player_anim.clip_rect.h,
                            );
                            let trigger_rect = CollisionRect::new(
                                trigger.x as i32,
                                trigger.y as i32,
                                width as i32,
                                height as i32,
                            );
                            if player_rect.intersects_rect(&trigger_rect) {
                                game_state.activate_effect(set_effect_id, game_assets, enemies, false);
                            }
                        }
                    }
                }
                RoomTriggerType::DetectorButton {
                    width,
                    height,
                    set_effect_id,
                    req_flag_id,
                    deny_flag_id,
                    req_collectable_id,
                } => {
                    if ! game_state.is_effect_activated(set_effect_id) {
                        let has_col_requirements = req_collectable_id == u16::MAX ||
                            game_state.is_collectable_set(req_collectable_id);
                        let has_flag_requirements = (req_flag_id == u16::MAX || game_state.is_flag_set(req_flag_id)) &&
                            (deny_flag_id == u16::MAX || ! game_state.is_flag_set(deny_flag_id));
                        if has_col_requirements && has_flag_requirements {
                            let player_rect = CollisionRect::new(
                                self.x,
                                self.y,
                                player_anim.clip_rect.w,
                                player_anim.clip_rect.h,
                            );
                            let trigger_rect = CollisionRect::new(
                                trigger.x as i32,
                                trigger.y as i32,
                                width as i32,
                                height as i32,
                            );
                            if player_rect.intersects_rect(&trigger_rect) {
                                game_state.activate_effect(set_effect_id, game_assets, enemies, false);
                            }
                        }
                    }
                }
                RoomTriggerType::GetUpgrade {
                    get_upgrade_id,
                    set_effect_id,
                    req_flag_id,
                    deny_flag_id,
                } => {
                    let has_flag_requirements = (req_flag_id == u16::MAX || game_state.is_flag_set(req_flag_id)) &&
                        (deny_flag_id == u16::MAX || ! game_state.is_flag_set(deny_flag_id));
                    if has_flag_requirements && ! game_state.is_upgrade_set(get_upgrade_id) {
                        let player_rect = CollisionRect::new(
                            self.x,
                            self.y,
                            player_anim.clip_rect.w,
                            player_anim.clip_rect.h,
                        );
                        let trigger_rect = CollisionRect::new(
                            trigger.x as i32,
                            trigger.y as i32,
                            16,
                            16,
                        );
                        if player_rect.intersects_rect(&trigger_rect) {
                            game_state.get_upgrade(get_upgrade_id, game_assets);
                            if set_effect_id != u16::MAX {
                                game_state.activate_effect(set_effect_id, game_assets, enemies, false);
                            }
                        }
                    }
                }
                RoomTriggerType::GetCollectable {
                    get_collectable_id,
                    set_effect_id,
                    req_flag_id,
                    deny_flag_id,
                    ..
                } if pad.pressed(INTERACT_BUTTON) => {
                    let has_flag_requirements = (req_flag_id == u16::MAX || game_state.is_flag_set(req_flag_id)) &&
                        (deny_flag_id == u16::MAX || ! game_state.is_flag_set(deny_flag_id));
                    if has_flag_requirements {
                        let player_rect = CollisionRect::new(
                            self.x,
                            self.y,
                            player_anim.clip_rect.w,
                            player_anim.clip_rect.h,
                        );
                        let trigger_rect = CollisionRect::new(
                            trigger.x as i32,
                            trigger.y as i32,
                            16,
                            16,
                        );
                        if player_rect.intersects_rect(&trigger_rect) {
                            game_state.get_collectable(get_collectable_id, game_assets);
                            if set_effect_id != u16::MAX {
                                game_state.activate_effect(set_effect_id, game_assets, enemies, false);
                            }
                        }
                    }
                }
                RoomTriggerType::GetPickup {
                    respawn_delay,
                    get_pickup_id,
                    value,
                    set_effect_id,
                    req_flag_id,
                    deny_flag_id,
                } => {
                    let has_flag_requirements = (req_flag_id == u16::MAX || game_state.is_flag_set(req_flag_id)) &&
                        (deny_flag_id == u16::MAX || ! game_state.is_flag_set(deny_flag_id));
                    if has_flag_requirements {
                        let player_rect = CollisionRect::new(
                            self.x,
                            self.y,
                            player_anim.clip_rect.w,
                            player_anim.clip_rect.h,
                        );
                        let trigger_rect = CollisionRect::new(
                            trigger.x as i32,
                            trigger.y as i32,
                            16,
                            16,
                        );
                        if game_state.is_pickup_available(trigger.trigger_id) && player_rect.intersects_rect(&trigger_rect) {
                            game_state.get_pickup(trigger.trigger_id, respawn_delay, game_assets);
                            if game_assets.player_char.health_pickup_id == get_pickup_id {
                                self.health = (self.health + value).min(self.max_health);
                            }
                            for (index, weapon) in game_assets.player_char.weapons.iter().enumerate() {
                                if weapon.bullet.ammo_pickup_id == get_pickup_id && let Some(ammo) = self.ammo.get_mut(index) {
                                    *ammo = ammo.saturating_add(value);
                                }
                            }
                            if set_effect_id != u16::MAX {
                                game_state.activate_effect(set_effect_id, game_assets, enemies, false);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    pub fn collides_with_door(&self, anim: &SpriteAnimation, rect: &CollisionRect) -> bool {
        let px = self.x + anim.clip_rect.w/2;
        let py1 = self.y + 8;
        let py2 = self.y + anim.clip_rect.h - 9;
        rect.contains_point(px, py1) || rect.contains_point(px, py2)
    }

    fn create_shot(&mut self, crouch: bool, assets: &GameAssets) -> Option<Bullet> {
        let weapon_index = self.weapon?;
        let weapon = assets.player_char.weapons.get(weapon_index)?;

        if weapon.bullet.ammo_pickup_id != 0xffff {
            let ammo = self.ammo.get_mut(weapon_index)?;
            if *ammo == 0 { return None; }
            *ammo = ammo.saturating_sub(1);
        }

        let sprite_anim_id = weapon.bullet.anim_id;
        let effect_anim_id = weapon.bullet.hit_anim_id;
        let hit_sfx_id = weapon.bullet.hit_sfx_id;
        let x = weapon.bullet.x as i32 + if crouch { weapon.shoot.crouch_x as i32 } else { 0 };
        let y = weapon.bullet.y as i32 + if crouch { weapon.shoot.crouch_y as i32 } else { 0 };
        let dx = weapon.bullet.dx as i32;
        let dy = weapon.bullet.dy as i32;
        let direction_dx = self.direction.dx();
        let damage = weapon.bullet.damage;
        Some(Bullet {
            x: (self.x + direction_dx * x) << 8,
            y: (self.y + y) << 8,
            dx: direction_dx * dx,
            dy,
            damage,
            anim: Animation::with_anim_id(sprite_anim_id),
            effect_anim_id,
            hit_sfx_id,
        })
    }

    pub fn tick_engine(
        &mut self,
        assets: &mut GameAssets,
        pad: &Controller,
        game_state: &mut GameState,
        enemies: &mut Vec<Enemy>,
        bullets: &mut Vec<Bullet>,
    ) {
        if self.cycle_suit {
            self.cycle_suit = false;
            self.cycle_suit(assets, game_state);
        }

        let dx = self.dx >> 8;
        let dy = self.dy >> 8;
        let mut rect = CollisionRect {
            x: self.x,
            y: self.y,
            w: assets.char_anim.clip_rect.w,
            h: assets.char_anim.clip_rect.h,
        };
        let col_flags = collision_move(&mut rect, &game_state.room, dx, dy);
        if (col_flags & COLLISION_FLAGS_DOWN) != 0 {
            self.dy = 0;
            if pad.held(GAMEPAD_RIGHT|GAMEPAD_LEFT) {
                self.set_state(PlayerState::Walk);
            } else if self.state != PlayerState::Crouch {
                self.set_state(PlayerState::Stand);
            }
        } else if (col_flags & COLLISION_FLAGS_UP) != 0 {
            if self.dy < 0 { self.dy = 0; }
            if self.state == PlayerState::Jump {
                self.set_state(PlayerState::Fall);
            }
        } else if self.state == PlayerState::Stand || self.state == PlayerState::Walk || self.state == PlayerState::Crouch {
            let save_y = rect.y;
            if collision_move(&mut rect, &game_state.room, 0, 1) == 0 {
                self.set_state(PlayerState::Fall);
            }
            rect.y = save_y;
        }

        self.x = rect.x;
        self.y = rect.y;
        if self.weapon_frames_left != 0 {
            self.weapon_frames_left -= 1;
            if self.weapon_frames_left == 0 { self.weapon = None; }
        }
        if let Some(weapon_index) = self.weapon &&
            let Some(weapon) = assets.player_char.weapons.get(weapon_index) &&
            let Some(shoot_anim) = assets.store.assets.animations.get(&weapon.shoot.anim_id) {
                self.weapon_anim.aloop = self.state.get_anim_loop(false);
                self.weapon_anim.advance(shoot_anim);
            }
        self.char_anim.aloop = self.state.get_anim_loop(self.weapon.is_some());
        if let Some(cur_loop) = self.char_anim.advance(assets.char_anim) &&
            self.state == PlayerState::Fall &&
            (self.char_anim.frame >> 8) as usize >= cur_loop.frame_indices.len() {
                // reaching end of animation in the "Fall" state moves to the "Fall2" state
                self.set_state(PlayerState::Fall2);
            }
        self.collect_items(assets, pad, game_state, enemies);

        if self.shoot {
            self.shoot = false;
            if let Some(bullet) = self.create_shot(self.state == PlayerState::Crouch, assets) {
                bullets.push(bullet);
            }
        }

        if self.damage_frames_left != 0 {
            self.damage_frames_left -= 1;
        }
        if let Some(suit) = assets.player_char.suits.get(self.suit_index) &&
            let Some(moveset) = assets.player_char.movesets.get(suit.moveset1_index as usize) {
                if self.state == PlayerState::Stand || self.state == PlayerState::Walk || self.state == PlayerState::Crouch {
                    if self.dx != 0 {
                        if self.dx > 0 {
                            self.dx -= moveset.dx_floor_friction as i32;
                            if self.dx < 0 { self.dx = 0; }
                        } else {
                            self.dx += moveset.dx_floor_friction as i32;
                            if self.dx > 0 { self.dx = 0; }
                        }
                    }
                } else if self.dx != 0 {
                    if self.dx > 0 {
                        self.dx -= moveset.dx_air_friction as i32;
                        if self.dx < 0 { self.dx = 0; }
                    } else {
                        self.dx += moveset.dx_air_friction as i32;
                        if self.dx > 0 { self.dx = 0; }
                    }
                }
            }
    }

    pub fn damage(&mut self, damage: u16) {
        if self.damage_frames_left == 0 {
            self.health = self.health.saturating_sub(damage);
            self.damage_frames_left = Self::NUM_DAMAGE_FRAMES_TOTAL;
        }
    }

    pub fn draw(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        store: &DataStore,
        draw_info: &DrawInfo,
    ) {
        let draw_anim_info = AnimationDrawInfo {
            x: self.x,
            y: self.y,
            direction: self.direction,
        };
        if self.damage_frames_left > Self::NUM_DAMAGE_FRAMES_BLINK {
            let tint = if self.damage_frames_left != 0 && ! (self.damage_frames_left/8).is_multiple_of(4) {
                Some(egui::Color32::RED)
            } else {
                None
            };
            self.char_anim.draw_tinted(ui, wc, &draw_anim_info, store, draw_info, tint);
        } else if self.damage_frames_left == 0 || self.damage_frames_left.is_multiple_of(2) {
            self.char_anim.draw(ui, wc, &draw_anim_info, store, draw_info);
        }
    }

    pub fn draw_weapon(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        assets: &GameAssets,
        draw_info: &DrawInfo,
    ) {
        let draw_anim_info = AnimationDrawInfo {
            x: self.x,
            y: self.y,
            direction: self.direction,
        };
        if let Some(weapon) = self.weapon.and_then(|index| assets.player_char.weapons.get(index)) {
            self.weapon_anim.sprite_anim_id = Some(weapon.shoot.anim_id);
            if self.damage_frames_left > Self::NUM_DAMAGE_FRAMES_BLINK {
                let tint = if self.damage_frames_left != 0 && ! (self.damage_frames_left/8).is_multiple_of(4) {
                    Some(egui::Color32::RED)
                } else {
                    None
                };
                self.weapon_anim.draw_tinted(ui, wc, &draw_anim_info, assets.store, draw_info, tint);
            } else if self.damage_frames_left == 0 || self.damage_frames_left.is_multiple_of(2) {
                self.weapon_anim.draw(ui, wc, &draw_anim_info, assets.store, draw_info);
            }
        }
    }
}
