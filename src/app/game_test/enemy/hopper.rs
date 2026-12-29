use crate::data_store::{
    SpriteAnimation,
    RoomEntityDirection,
};

use super::{
    Player,
    EnemyInfo,
    EnemyAnimLoop,
    Direction,
};
use super::consts::{*};
use super::super::collision::{*};
use super::super::{
    GameRunState,
    GameAction,
    GameAssets,
};

pub enum State {
    AmbushWait,
    AmbushPlunge,
    Splat,
    PatrolWalk,
    PatrolBlink,
    PatrolLook,
    PouncePrep,
    PounceJump,
}

impl State {
    pub fn get_anim_loop(&self) -> EnemyAnimLoop {
        match self {
            State::AmbushWait => { EnemyAnimLoop::Stand }
            State::AmbushPlunge => { EnemyAnimLoop::Fall }
            State::Splat => { EnemyAnimLoop::Splat }
            State::PatrolWalk => { EnemyAnimLoop::Run }
            State::PatrolBlink => { EnemyAnimLoop::Blink }
            State::PatrolLook => { EnemyAnimLoop::Look }
            State::PouncePrep => { EnemyAnimLoop::PrepJump }
            State::PounceJump => { EnemyAnimLoop::Jump }
        }
    }
}

fn check_player_seen(
    enemy: &EnemyInfo,
    player: &Player,
    enemy_anim: &SpriteAnimation,
    game_assets: &GameAssets,
) -> Option<Direction> {
    enemy.check_player_seen(player, enemy_anim, game_assets.char_anim)
}

pub struct Hopper {
    pub state: State,
    pub dx: i32,          // 24.8 fixpoint
    pub dy: i32,          // 24.8 fixpoint
    pub wait: i16,
}

impl Hopper {
    pub fn new(enemy: &mut EnemyInfo, _game_assets: &GameAssets, _anim: &SpriteAnimation) -> Self {
        let state = State::AmbushWait;
        enemy.anim_loop = state.get_anim_loop();
        Hopper {
            state,
            dx: 0,
            dy: 0,
            wait: 0,
        }
    }

    fn go_state(&mut self, state: State, enemy: &mut EnemyInfo, wait: i16) {
        self.state = state;
        self.wait = wait;
        enemy.anim.frame = 0;
    }

    pub fn set_effect_state(
        &mut self,
        _enemy: &mut EnemyInfo,
        _dir: RoomEntityDirection,
        _state: u8,
        _game_state: &mut GameRunState,
        _game_assets: &GameAssets,
    ) {
    }

    pub fn update(
        &mut self,
        enemy: &mut EnemyInfo,
        player: &Player,
        game_state: &mut GameRunState,
        game_assets: &GameAssets,
        anim: &SpriteAnimation,
    ) {
        match self.state {
            State::AmbushWait => {
                if let Some(dir) = check_player_seen(enemy, player, anim, game_assets) {
                    self.go_state(State::AmbushPlunge, enemy, 0);
                    enemy.direction = dir;
                    self.dx = dir.dx() * 0x80;
                    self.dy = 0;
                }
            }

            State::AmbushPlunge => {
                self.dy += DY_GRAVITY;
                if self.dy >= DY_MAX { self.dy = DY_MAX; }
                if (enemy.move_by(self.dx>>8, self.dy>>8, anim, game_state) & COLLISION_FLAGS_DOWN) != 0 {
                    self.go_state(State::Splat, enemy, 0);
                    self.dy = 0;
                }
            }

            State::Splat => {
                if enemy.is_at_animation_end(anim) {
                    if let Some(dir) = check_player_seen(enemy, player, anim, game_assets) {
                        self.go_state(State::PouncePrep, enemy, 0);
                        enemy.direction = dir;
                    } else {
                        self.go_state(State::PatrolWalk, enemy, 2000);
                        self.dx = enemy.direction.dx() * 0x100;
                        self.dy = 0;
                    }
                }
            }

            State::PatrolWalk => {
                if let Some(dir) = check_player_seen(enemy, player, anim, game_assets) {
                    self.go_state(State::PouncePrep, enemy, 0);
                    enemy.direction = dir;
                } else {
                    self.wait -= 1;
                    if self.wait <= 0 || enemy.walk_but_turn_on_bump_or_edge(self.dx>>8, self.dy>>8, game_state, anim) {
                        self.go_state(State::PatrolBlink, enemy, 0);
                    }
                }
            }

            State::PatrolBlink => {
                if let Some(dir) = check_player_seen(enemy, player, anim, game_assets) {
                    self.go_state(State::PouncePrep, enemy, 0);
                    enemy.direction = dir;
                } else if enemy.is_at_animation_end(anim) {
                    self.go_state(State::PatrolLook, enemy, 0);
                }
            }

            State::PatrolLook => {
                if let Some(dir) = check_player_seen(enemy, player, anim, game_assets) {
                    self.go_state(State::PouncePrep, enemy, 0);
                    enemy.direction = dir;
                } else if enemy.is_at_animation_end(anim) {
                    self.go_state(State::PatrolWalk, enemy, 2000);
                    self.dx = enemy.direction.dx() * 0x100;
                    self.dy = 0;
                }
            }

            State::PouncePrep => {
                if enemy.is_at_animation_end(anim) {
                    self.go_state(State::PounceJump, enemy, 0);
                    if let Some(dir) = check_player_seen(enemy, player, anim, game_assets) {
                        enemy.direction = dir;
                    }
                    self.dx = enemy.direction.dx() * 0x200;
                    self.dy = -0xa00;
                }
            }

            State::PounceJump => {
                self.dy += DY_GRAVITY;
                if self.dy >= DY_MAX { self.dy = DY_MAX; }
                if (enemy.move_by(self.dx>>8, self.dy>>8, anim, game_state) & COLLISION_FLAGS_DOWN) != 0 {
                    self.go_state(State::Splat, enemy, 0);
                    self.dy = 0;
                }
            }
        }

        enemy.anim_loop = self.state.get_anim_loop();

        if player.damage_frames_left == 0 && enemy.check_player_collision(player, game_assets.store) {
            game_state.actions.push(GameAction::DamagePlayer { damage: enemy.damage });
        }
    }
}
