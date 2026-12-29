use crate::data_store::{
    SpriteAnimation,
    RoomEntityDirection,
};

use super::{
    Player,
    EnemyInfo,
    EnemyAnimLoop,
    GameAssets,
    WalkResult,
    VertWalkResult,
};
use super::super::{
    GameRunState,
    GameAction,
};
use super::consts::{*};
use super::super::collision::{*};

enum State {
    Walk,
    Look,
    Blink,
    ClimbUp,
    ClimbDown,
    Fall,
}

impl State {
    fn get_anim_loop(&self) -> EnemyAnimLoop {
        match self {
            State::Walk => { EnemyAnimLoop::Run }
            State::Look => { EnemyAnimLoop::Look }
            State::Blink => { EnemyAnimLoop::Blink }
            State::ClimbUp => { EnemyAnimLoop::ClimbUp }
            State::ClimbDown => { EnemyAnimLoop::ClimbDown }
            State::Fall => { EnemyAnimLoop::Fall }
        }
    }
}

pub struct WallClimber {
    state: State,
    wait: i16,
    dy: i32,  // 24.8 fixpoint (for falling)
}

impl WallClimber {
    pub fn new(enemy: &mut EnemyInfo, _game_assets: &GameAssets, _anim: &SpriteAnimation) -> Self {
        let state = State::Look;
        enemy.anim_loop = state.get_anim_loop();
        WallClimber {
            state,
            wait: 0,
            dy: 0,
        }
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

    fn go_state(&mut self, state: State, enemy: &mut EnemyInfo, wait: i16) {
        self.state = state;
        self.wait = wait;
        self.dy = 0;
        enemy.anim.frame = 0;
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
            State::Blink => {
                if enemy.is_at_animation_end(anim) {
                    self.go_state(State::Look, enemy, 0);
                }
            }
            State::Look => {
                if enemy.is_at_animation_end(anim) {
                    self.go_state(State::Walk, enemy, 200);
                }
            }
            State::Walk => {
                self.wait -= 1;
                if self.wait <= 0 {
                    self.go_state(State::Blink, enemy, 0);
                } else {
                    match enemy.try_h_walk(enemy.direction.dx(), 0, game_state, anim) {
                        WalkResult::Free | WalkResult::UpRamp => {}
                        WalkResult::Fall => {
                            enemy.direction = enemy.direction.flip();
                        }
                        WalkResult::Bump => {
                            self.go_state(State::ClimbUp, enemy, 0);
                            enemy.direction = enemy.direction.flip();
                        }
                    }
                }
            }
            State::Fall => {
                self.dy += DY_GRAVITY;
                if self.dy >= DY_MAX { self.dy = DY_MAX; }
                if (enemy.move_by(0, self.dy>>8, anim, game_state) & COLLISION_FLAGS_DOWN) != 0 {
                    self.go_state(State::Blink, enemy, 0);
                    self.dy = 0;
                }
            }
            State::ClimbUp => {
                match enemy.try_v_walk(0, -1, game_state, anim) {
                    VertWalkResult::Free => {}
                    VertWalkResult::Fall => {
                        self.go_state(State::Fall, enemy, 0);
                    }
                    VertWalkResult::Bump => {
                        self.go_state(State::ClimbDown, enemy, 0);
                    }
                }
            }
            State::ClimbDown => {
                match enemy.try_v_walk(0, 1, game_state, anim) {
                    VertWalkResult::Free => {}
                    VertWalkResult::Fall => {
                        self.go_state(State::Fall, enemy, 0);
                    }
                    VertWalkResult::Bump => {
                        self.go_state(State::Walk, enemy, 50);
                    }
                }
            }
        }

        enemy.anim_loop = self.state.get_anim_loop();

        if player.damage_frames_left == 0 && enemy.check_player_collision(player, game_assets.store) {
            game_state.actions.push(GameAction::DamagePlayer { damage: enemy.damage });
        }
    }
}
