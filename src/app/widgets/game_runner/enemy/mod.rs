mod walker;
mod chiller;
mod hopper;
mod floater;
mod wall_climber;

use crate::data_store::{
    self,
    DataStore,
    DataAssetId,
    EnemyType,
    RoomEntityDirection,
    Sprite,
    SpriteAnimation,
    Tileset,
};
use crate::image::{
    ImageCollection,
    TextureSlot,
};

use super::{
    WindowContext,
    Direction,
    Player,
    GameRunnerState,
    GameAssets,
};
use super::collision::{*};

use walker::Walker;
use chiller::Chiller;
use hopper::Hopper;
use floater::Floater;
use wall_climber::WallClimber;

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
    Die,
}

impl EnemyAnimLoop {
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
            EnemyAnimLoop::Die => { 12 }
        }
    }
}

enum EnemyBehavior {
    Walker(Walker),
    Chiller(Chiller),
    Hopper(Hopper),
    Floater(Floater),
    WallClimber(WallClimber),
    Unknown,
}

impl EnemyBehavior {
    pub fn new(enemy_type: EnemyType, enemy: &mut EnemyInfo, game_assets: &GameAssets, store: &DataStore) -> Self {
        if let Some(anim) = store.assets.animations.get(&enemy.anim_id) {
            match enemy_type {
                EnemyType::Walker => { return EnemyBehavior::Walker(Walker::new(enemy, game_assets, anim, store)) }
                EnemyType::Chiller => { return EnemyBehavior::Chiller(Chiller::new(enemy, game_assets, anim, store)) }
                EnemyType::Hopper => { return EnemyBehavior::Hopper(Hopper::new(enemy, game_assets, anim, store)) }
                EnemyType::Floater => { return EnemyBehavior::Floater(Floater::new(enemy, game_assets, anim, store)) }
                EnemyType::WallClimber => { return EnemyBehavior::WallClimber(WallClimber::new(enemy, game_assets, anim, store)) }
                EnemyType::Other(_) => {}
            }
        }
        enemy.anim_loop = EnemyAnimLoop::Stand;
        enemy.anim_frame = 0;
        EnemyBehavior::Unknown
    }

    pub fn tick(
        &mut self,
        enemy: &mut EnemyInfo,
        player: &Player,
        game_state: &GameRunnerState,
        game_assets: &GameAssets,
        anim: &SpriteAnimation,
    ) {
        match self {
            EnemyBehavior::Walker(walker) => { walker.update(enemy, player, game_state, game_assets, anim); }
            EnemyBehavior::Chiller(chiller) => { chiller.update(enemy, player, game_state, game_assets, anim); }
            EnemyBehavior::Hopper(hopper) => { hopper.update(enemy, player, game_state, game_assets, anim); }
            EnemyBehavior::Floater(floater) => { floater.update(enemy, player, game_state, game_assets, anim); }
            EnemyBehavior::WallClimber(wall_climber) => { wall_climber.update(enemy, player, game_state, game_assets, anim); }
            EnemyBehavior::Unknown => {}
        }
    }
}

pub struct EnemyInfo {
    pub x: i32,
    pub y: i32,
    pub direction: Direction,
    pub health: u16,
    pub damage_frames_left: u16,
    pub anim_id: DataAssetId,
    pub anim_loop: EnemyAnimLoop,
    pub anim_frame: u32,  // 24.8 fixpoint
}

impl EnemyInfo {
    pub fn new(x: i32, y: i32, direction: Direction, enemy_data: &data_store::Enemy) -> EnemyInfo {
        EnemyInfo {
            x,
            y,
            direction,
            anim_id: enemy_data.anim_id,
            health: enemy_data.health,
            damage_frames_left: 0,
            anim_loop: EnemyAnimLoop::Stand,
            anim_frame: 0,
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

    fn move_by(&mut self, dx: i32, dy: i32, anim: &SpriteAnimation, game_state: &GameRunnerState) -> u32 {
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
        if let Some(cur_loop) = anim.loops.get(self.anim_loop.index()).or_else(|| anim.loops.first()) {
            let loop_frame = (self.anim_frame + cur_loop.frame_speed as u32) >> 8;
            loop_frame as usize >= cur_loop.frame_indices.len()
        } else {
            true
        }
    }

    fn try_h_walk(
        &mut self,
        dx: i32,
        dy: i32,
        game_state: &GameRunnerState,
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
        game_state: &GameRunnerState,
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
        game_state: &GameRunnerState,
        anim: &SpriteAnimation,
    ) -> bool {
        match self.try_h_walk(dx, dy, game_state, anim) {
            WalkResult::UpRamp | WalkResult::Free => {
                false
            }
            _ => {
                self.direction = self.direction.flip();
                self.anim_frame = 0;
                true
            }
        }
    }

    pub fn draw(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        sprite: &Sprite,
        anim: &SpriteAnimation,
        screen_pos: egui::Pos2,
        zoom: f32,
    ) {
        let sprite_frame = if let Some(cur_loop) = anim.loops.get(self.anim_loop.index()).or_else(|| anim.loops.first()) {
            let loop_frame = self.anim_frame >> 8;
            let loop_frame = if loop_frame as usize >= cur_loop.frame_indices.len() {
                if cur_loop.dont_loop {
                    let loop_frame = (cur_loop.frame_indices.len() as u32).saturating_sub(1);
                    self.anim_frame = loop_frame << 8;
                    loop_frame
                } else {
                    self.anim_frame &= 0xff;
                    0
                }
            } else {
                loop_frame
            };
            cur_loop.frame_indices.get(loop_frame as usize).and_then(|frame| frame.head_index).unwrap_or(0) as u32
        } else {
            0
        };

        let sprite_x = match self.direction {
            Direction::Left  => { self.x - (sprite.width as i32 - (anim.clip_rect.x + anim.clip_rect.w)) }
            Direction::Right => { self.x - anim.clip_rect.x }
        };
        let sprite_y = self.y - anim.clip_rect.y;

        let sprite_size = egui::Vec2::new(sprite.width as f32, sprite.height as f32);
        let sprite_uv = match self.direction {
            Direction::Left => {
                let uv = sprite.get_item_uv(sprite_frame);
                egui::Rect::from_min_max(
                    egui::Pos2::new(uv.max.x, uv.min.y),
                    egui::Pos2::new(uv.min.x, uv.max.y)
                )
            }
            Direction::Right => {
                sprite.get_item_uv(sprite_frame)
            }
        };

        let draw_rect = egui::Rect::from_min_size(
            screen_pos + zoom * egui::Vec2::new(sprite_x as f32, sprite_y as f32),
            zoom * sprite_size
        );
        let texture = sprite.texture(wc.tex_man, wc.egui.ctx, TextureSlot::Transparent);
        let image = egui::Image::from_texture((texture.id(), sprite_size)).uv(sprite_uv);
        if self.damage_frames_left != 0 && self.health != 0 {
            image.tint(egui::Color32::RED).paint_at(ui, draw_rect);
        } else {
            image.paint_at(ui, draw_rect);
        }
    }
}

pub struct Enemy {
    pub id: u16,
    pub info: EnemyInfo,
    behavior: EnemyBehavior,
}

impl Enemy {
    pub fn new(
        id: u16,
        pos: (i16, i16),
        enemy_id: DataAssetId,
        direction: RoomEntityDirection,
        game_assets: &GameAssets,
        store: &DataStore
    ) -> Option<Self> {
        let enemy_data = store.assets.enemies.get(&enemy_id)?;
        let mut info = EnemyInfo::new(pos.0 as i32, pos.1 as i32, direction.into(), enemy_data);
        let behavior = EnemyBehavior::new(enemy_data.enemy_type, &mut info, game_assets, store);

        Some(Enemy {
            id,
            info,
            behavior,
        })
    }

    pub fn damage(&mut self, damage: u16) {
        if self.info.health != 0 {
            self.info.health = self.info.health.saturating_sub(damage);
            if self.info.health == 0 {
                self.info.damage_frames_left = 120;
            } else {
                self.info.damage_frames_left = 12;
            }
        }
    }

    pub fn tick_engine(
        &mut self,
        player: &Player,
        store: &DataStore,
        game_state: &mut GameRunnerState,
        game_assets: &GameAssets,
    ) {
        if self.info.damage_frames_left != 0 {
            self.info.damage_frames_left -= 1;
        }
        if let Some(anim) = store.assets.animations.get(&self.info.anim_id) {
            if self.info.health == 0 {
                self.info.anim_loop = EnemyAnimLoop::Die;
            } else {
                self.behavior.tick(&mut self.info, player, game_state, game_assets, anim);
            }
            if let Some(cur_loop) = anim.loops.get(self.info.anim_loop.index()) {
                self.info.anim_frame += cur_loop.frame_speed as u32;
            }
        }
    }

    pub fn draw(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        store: &DataStore,
        screen_pos: egui::Pos2,
        zoom: f32,
    ) {
        if let Some(anim) = store.assets.animations.get(&self.info.anim_id) &&
            let Some(sprite) = store.assets.sprites.get(&anim.sprite_id) {
                self.info.draw(ui, wc, sprite, anim, screen_pos, zoom);
            }
    }
}
