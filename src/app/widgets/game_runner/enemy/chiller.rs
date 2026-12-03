use crate::data_store::{
    DataStore,
    SpriteAnimation,
};

use super::{
    Player,
    EnemyInfo,
    EnemyAnimLoop,
    GameAssets,
};
use super::super::{
    GameRunnerState,
    GameRunnerAction,
};

pub enum State {
    Walk,
    Look,
    Blink,
}

impl State {
    pub fn get_anim_loop(&self) -> EnemyAnimLoop {
        match self {
            State::Walk => { EnemyAnimLoop::Run }
            State::Look => { EnemyAnimLoop::Look }
            State::Blink => { EnemyAnimLoop::Blink }
        }
    }
}

pub struct Chiller {
    state: State,
    wait: i16,
}

impl Chiller {
    pub fn new(enemy: &mut EnemyInfo, _game_assets: &GameAssets, _anim: &SpriteAnimation, _store: &DataStore) -> Self {
        let state = State::Look;
        enemy.anim_loop = state.get_anim_loop();
        Chiller {
            state,
            wait: 0,
        }
    }

    fn go_state(&mut self, state: State, enemy: &mut EnemyInfo, wait: i16) {
        self.state = state;
        self.wait = wait;
        enemy.anim.frame = 0;
    }

    pub fn update(
        &mut self,
        enemy: &mut EnemyInfo,
        player: &Player,
        store: &DataStore,
        game_state: &mut GameRunnerState,
        _game_assets: &GameAssets,
        anim: &SpriteAnimation,
    ) {
        match self.state {
            State::Look => {
                if enemy.is_at_animation_end(anim) {
                    self.go_state(State::Walk, enemy, 2000);
                }
            }
            State::Walk => {
                self.wait -= 1;
                if self.wait <= 0 || enemy.walk_but_turn_on_bump_or_edge(enemy.direction.dx(), 0, game_state, anim) {
                    self.go_state(State::Blink, enemy, 0);
                }
            }
            State::Blink => {
                if enemy.is_at_animation_end(anim) {
                    self.go_state(State::Look, enemy, 0);
                }
            }
        }

        enemy.anim_loop = self.state.get_anim_loop();

        if player.damage_frames_left == 0 && enemy.check_player_collision(player, store) {
            game_state.actions.push(GameRunnerAction::DamagePlayer { damage: enemy.damage });
        }
    }
}
