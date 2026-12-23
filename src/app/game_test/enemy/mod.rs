mod walker;
mod chiller;
mod hopper;
mod floater;
mod fallen;
mod wall_climber;
mod generic;
pub mod consts;

use crate::data_store::{
    self,
    DataStore,
    DataAssetId,
    EnemyType,
    RoomEntityDirection,
    SpriteAnimation,
    Tileset,
};

use super::{
    WindowContext,
    Direction,
    Player,
    GameState,
    GameAction,
    GameAssets,
    Animation,
    AnimationDrawInfo,
    DrawInfo,
};
use super::collision::{*};

use walker::Walker;
use chiller::Chiller;
use hopper::Hopper;
use floater::Floater;
use fallen::Fallen;
use wall_climber::WallClimber;
use generic::Generic;

enum WalkResult {
    Free,
    Fall,
    UpRamp,
    Bump,
}

enum VertWalkResult {
    Free,
    Fall,
    Bump,
}

#[allow(unused)]
#[derive(Clone, Copy)]
pub enum EnemyAnimLoop {
    Stand,
    Run,
    ClimbUp,
    ClimbDown,
    Jump,
    Fall,
    Look,
    Blink,
    Splat,
    PrepJump,
    Explode,
    Float,
    Fallen,
    Die,
}

impl EnemyAnimLoop {
    pub fn from_index(index: usize) -> Self {
        match index {
            0 => { EnemyAnimLoop::Stand }
            1 => { EnemyAnimLoop::Run }
            2 => { EnemyAnimLoop::ClimbUp }
            3 => { EnemyAnimLoop::ClimbDown }
            4 => { EnemyAnimLoop::Jump }
            5 => { EnemyAnimLoop::Fall }
            6 => { EnemyAnimLoop::Look }
            7 => { EnemyAnimLoop::Blink }
            8 => { EnemyAnimLoop::Splat }
            9 => { EnemyAnimLoop::PrepJump }
            10 => { EnemyAnimLoop::Explode }
            11 => { EnemyAnimLoop::Float }
            12 => { EnemyAnimLoop::Fallen }
            13 => { EnemyAnimLoop::Die }
            _ => { EnemyAnimLoop::Stand }
        }
    }

    pub fn index(self) -> usize {
        match self {
            EnemyAnimLoop::Stand => { 0 }
            EnemyAnimLoop::Run => { 1 }
            EnemyAnimLoop::ClimbUp => { 2 }
            EnemyAnimLoop::ClimbDown => { 3 }
            EnemyAnimLoop::Jump => { 4 }
            EnemyAnimLoop::Fall => { 5 }
            EnemyAnimLoop::Look => { 6 }
            EnemyAnimLoop::Blink => { 7 }
            EnemyAnimLoop::Splat => { 8 }
            EnemyAnimLoop::PrepJump => { 9 }
            EnemyAnimLoop::Explode => { 10 }
            EnemyAnimLoop::Float => { 11 }
            EnemyAnimLoop::Fallen => { 12 }
            EnemyAnimLoop::Die => { 13 }
        }
    }
}

enum EnemyBehavior {
    Walker(Walker),
    Chiller(Chiller),
    Hopper(Hopper),
    Floater(Floater),
    Fallen(Fallen),
    WallClimber(WallClimber),
    Generic(Generic),
    Unknown,
}

impl EnemyBehavior {
    pub fn new(enemy_type: EnemyType, enemy: &mut EnemyInfo, game_assets: &GameAssets) -> Self {
        if let Some(anim) = enemy.anim.get_anim(game_assets.store) {
            match enemy_type {
                EnemyType::Walker => {
                    return EnemyBehavior::Walker(Walker::new(enemy, game_assets, anim))
                }
                EnemyType::Chiller => {
                    return EnemyBehavior::Chiller(Chiller::new(enemy, game_assets, anim))
                }
                EnemyType::Hopper => {
                    return EnemyBehavior::Hopper(Hopper::new(enemy, game_assets, anim))
                }
                EnemyType::Floater => {
                    return EnemyBehavior::Floater(Floater::new(enemy, game_assets, anim))
                }
                EnemyType::Fallen => {
                    return EnemyBehavior::Fallen(Fallen::new(enemy, game_assets, anim))
                }
                EnemyType::WallClimber => {
                    return EnemyBehavior::WallClimber(WallClimber::new(enemy, game_assets, anim))
                }
                EnemyType::Generic => {
                    return EnemyBehavior::Generic(Generic::new(enemy, game_assets, anim))
                }
                EnemyType::Other(_) => {}
            }
        }
        enemy.anim_loop = EnemyAnimLoop::Stand;
        enemy.anim.reset();
        EnemyBehavior::Unknown
    }

    pub fn set_effect_state(
        &mut self,
        enemy: &mut EnemyInfo,
        dir: RoomEntityDirection,
        state: u8,
        game_state: &mut GameState,
        game_assets: &GameAssets,
    ) {
        match self {
            EnemyBehavior::Walker(e)      => { e.set_effect_state(enemy, dir, state, game_state, game_assets); }
            EnemyBehavior::Chiller(e)     => { e.set_effect_state(enemy, dir, state, game_state, game_assets); }
            EnemyBehavior::Hopper(e)      => { e.set_effect_state(enemy, dir, state, game_state, game_assets); }
            EnemyBehavior::Floater(e)     => { e.set_effect_state(enemy, dir, state, game_state, game_assets); }
            EnemyBehavior::Fallen(e)      => { e.set_effect_state(enemy, dir, state, game_state, game_assets); }
            EnemyBehavior::WallClimber(e) => { e.set_effect_state(enemy, dir, state, game_state, game_assets); }
            EnemyBehavior::Generic(e)     => { e.set_effect_state(enemy, dir, state, game_state, game_assets); }
            EnemyBehavior::Unknown => {}
        }
    }

    pub fn tick(
        &mut self,
        enemy: &mut EnemyInfo,
        player: &Player,
        game_state: &mut GameState,
        game_assets: &GameAssets,
        anim: &SpriteAnimation,
    ) {
        match self {
            EnemyBehavior::Walker(e)      => { e.update(enemy, player, game_state, game_assets, anim); }
            EnemyBehavior::Chiller(e)     => { e.update(enemy, player, game_state, game_assets, anim); }
            EnemyBehavior::Hopper(e)      => { e.update(enemy, player, game_state, game_assets, anim); }
            EnemyBehavior::Floater(e)     => { e.update(enemy, player, game_state, game_assets, anim); }
            EnemyBehavior::Fallen(e)      => { e.update(enemy, player, game_state, game_assets, anim); }
            EnemyBehavior::WallClimber(e) => { e.update(enemy, player, game_state, game_assets, anim); }
            EnemyBehavior::Generic(e)     => { e.update(enemy, player, game_state, game_assets, anim); }
            EnemyBehavior::Unknown => {}
        }
    }
}

pub struct EnemyInfo {
    pub x: i32,
    pub y: i32,
    pub draw_off_x: i32,
    pub draw_off_y: i32,
    pub direction: Direction,
    pub health: u16,
    pub damage: u16,
    pub damage_frames_left: u16,
    pub anim: Animation,
    pub anim_loop: EnemyAnimLoop,
}

impl EnemyInfo {
    pub fn new(x: i32, y: i32, direction: Direction, enemy_data: &data_store::Enemy) -> EnemyInfo {
        EnemyInfo {
            x,
            y,
            direction,
            draw_off_x: 0,
            draw_off_y: 0,
            health: enemy_data.health,
            damage: enemy_data.damage1,
            damage_frames_left: 0,
            anim: Animation::with_anim_id(enemy_data.anim_id),
            anim_loop: EnemyAnimLoop::Stand,
        }
    }

    fn check_player_collision(&self, player: &Player, store: &DataStore) -> bool {
        if let Some(e_anim) = self.anim.get_anim(store) && let Some(p_anim) = player.char_anim.get_anim(store) {
            let p_rect = CollisionRect::new(player.x, player.y, p_anim.clip_rect.w, p_anim.clip_rect.h);
            let e_rect = CollisionRect::new(self.x, self.y, e_anim.clip_rect.w, e_anim.clip_rect.h);
            p_rect.intersects_rect(&e_rect)
        } else {
            false
        }
    }

    fn check_player_seen(&self, player: &Player, enemy_anim: &SpriteAnimation, player_anim: &SpriteAnimation) -> Option<Direction> {
        const TILE_SIZE: i32 = Tileset::TILE_SIZE as i32;

        let watched_area = CollisionRect {
            x: self.x - 5*TILE_SIZE,
            y: self.y - 2*TILE_SIZE,
            w: enemy_anim.clip_rect.w + 10*TILE_SIZE,
            h: enemy_anim.clip_rect.h + 10*TILE_SIZE,
        };
        let px = player.x + player_anim.clip_rect.w / 2;
        let py = player.y + player_anim.clip_rect.h / 2;
        if watched_area.contains_point(px, py) {
            Some(Direction::from_dx(px - (self.x + enemy_anim.clip_rect.w/2)))
        } else {
            None
        }
    }

    fn move_by(&mut self, dx: i32, dy: i32, anim: &SpriteAnimation, game_state: &GameState) -> u32 {
        let mut rect = CollisionRect {
            x: self.x,
            y: self.y,
            w: anim.clip_rect.w,
            h: anim.clip_rect.h,
        };
        let flags = collision_move(&mut rect, &game_state.room, dx, dy);
        self.x = rect.x;
        self.y = rect.y;
        flags
    }

    fn is_at_animation_end(&self, anim: &SpriteAnimation) -> bool {
        self.anim.is_at_end(anim)
    }

    fn try_h_walk(
        &mut self,
        dx: i32,
        dy: i32,
        game_state: &GameState,
        anim: &SpriteAnimation,
    ) -> WalkResult {
        let mut fall_rect = CollisionRect {
            x: self.x + self.direction.dx() * anim.clip_rect.w,
            y: self.y,
            w: anim.clip_rect.w,
            h: anim.clip_rect.h,
        };
        if collision_move(&mut fall_rect, &game_state.room, 0, 1) == 0 {
            return WalkResult::Fall;
        }

        let mut move_rect = CollisionRect {
            x: self.x,
            y: self.y,
            w: anim.clip_rect.w,
            h: anim.clip_rect.h,
        };
        let col_flags = collision_move(&mut move_rect, &game_state.room, dx, dy);
        self.x = move_rect.x;
        self.y = move_rect.y;
        if (col_flags & COLLISION_FLAGS_RAMP) != 0 {
            WalkResult::UpRamp
        } else if col_flags != 0 {
            WalkResult::Bump
        } else {
            WalkResult::Free
        }
    }

    fn try_v_walk(
        &mut self,
        dx: i32,
        dy: i32,
        game_state: &GameState,
        anim: &SpriteAnimation,
    ) -> VertWalkResult {
        let mut check_wall_rect = CollisionRect {
            x: self.x - self.direction.dx(),
            y: self.y,
            w: anim.clip_rect.w,
            h: anim.clip_rect.h,
        };
        if collision_move(&mut check_wall_rect, &game_state.room, 0, 1) == 0 {
            return VertWalkResult::Fall;
        }

        let mut move_rect = CollisionRect {
            x: self.x,
            y: self.y,
            w: anim.clip_rect.w,
            h: anim.clip_rect.h,
        };
        let col_flags = collision_move(&mut move_rect, &game_state.room, dx, dy);
        self.x = move_rect.x;
        self.y = move_rect.y;
        if col_flags != 0 {
            VertWalkResult::Bump
        } else {
            VertWalkResult::Free
        }
    }

    fn walk_but_turn_on_bump_or_edge(
        &mut self,
        dx: i32,
        dy: i32,
        game_state: &GameState,
        anim: &SpriteAnimation,
    ) -> bool {
        match self.try_h_walk(dx, dy, game_state, anim) {
            WalkResult::UpRamp | WalkResult::Free => {
                false
            }
            _ => {
                self.direction = self.direction.flip();
                self.anim.frame = 0;
                true
            }
        }
    }
}

pub struct Enemy {
    pub enemy_num: u16,
    pub enemy_id: DataAssetId,
    pub info: EnemyInfo,
    effect_id_on_death: u16,
    died: bool,
    behavior: EnemyBehavior,
}

impl Enemy {
    pub fn new(
        enemy_num: u16,
        pos: (i16, i16),
        enemy_id: DataAssetId,
        direction: RoomEntityDirection,
        effect_id_on_death: u16,
        game_assets: &GameAssets,
    ) -> Option<Self> {
        let enemy_data = game_assets.store.assets.enemies.get(&enemy_id)?;
        let mut info = EnemyInfo::new(pos.0 as i32, pos.1 as i32, direction.into(), enemy_data);
        let behavior = EnemyBehavior::new(enemy_data.enemy_type, &mut info, game_assets);

        Some(Enemy {
            enemy_num,
            enemy_id,
            info,
            effect_id_on_death,
            died: false,
            behavior,
        })
    }

    pub fn damage(&mut self, damage: u16) {
        if self.info.health != 0 {
            self.info.health = self.info.health.saturating_sub(damage);
            if self.info.health == 0 {
                self.died = true;
                self.info.damage_frames_left = 120;
            } else {
                self.info.damage_frames_left = 12;
            }
        }
    }

    pub fn set_effect_state(
        &mut self,
        direction: RoomEntityDirection,
        state: u8,
        game_state: &mut GameState,
        game_assets: &GameAssets,
    ) {
        self.behavior.set_effect_state(&mut self.info, direction, state, game_state, game_assets);
    }

    pub fn tick_engine(
        &mut self,
        player: &Player,
        game_state: &mut GameState,
        game_assets: &GameAssets,
    ) {
        if self.died {
            self.died = false;
            if self.effect_id_on_death != u16::MAX {
                game_state.actions.push(GameAction::ActivateEffect {
                    effect_id: self.effect_id_on_death,
                });
            }
        }
        if self.info.damage_frames_left != 0 {
            self.info.damage_frames_left -= 1;
        }
        if let Some(anim) = self.info.anim.get_anim(game_assets.store) {
            if self.info.health == 0 {
                self.info.anim_loop = EnemyAnimLoop::Die;
            } else {
                self.behavior.tick(&mut self.info, player, game_state, game_assets, anim);
            }
            self.info.anim.aloop = self.info.anim_loop.index();
            self.info.anim.advance(anim);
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
            x: self.info.x + self.info.draw_off_x,
            y: self.info.y + self.info.draw_off_y,
            direction: self.info.direction,
        };
        let tint = if self.info.health != 0 && self.info.damage_frames_left != 0 {
            Some(egui::Color32::RED)
        } else {
            None
        };
        self.info.anim.draw_tinted(ui, wc, &draw_anim_info, store, draw_info, tint);
    }
}
