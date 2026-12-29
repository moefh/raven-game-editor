use crate::data_store::{
    SpriteAnimation,
    RoomEntityDirection,
};

use super::{
    Player,
    EnemyInfo,
    EnemyAnimLoop,
    GameAssets,
};
use super::super::{
    GameRunState,
};

pub struct Generic {}

impl Generic {
    pub fn new(enemy: &mut EnemyInfo, _game_assets: &GameAssets, _anim: &SpriteAnimation) -> Self {
        enemy.anim_loop = EnemyAnimLoop::from_index(0);
        Generic {}
    }

    pub fn set_effect_state(
        &mut self,
        enemy: &mut EnemyInfo,
        _dir: RoomEntityDirection,
        state: u8,
        _game_state: &mut GameRunState,
        _game_assets: &GameAssets,
    ) {
        // just set the animation loop to the current state;
        // it's meant to be controlled by room triggers
        enemy.anim_loop = EnemyAnimLoop::from_index(state as usize);
    }

    pub fn update(
        &mut self,
        _enemy: &mut EnemyInfo,
        _player: &Player,
        _game_state: &GameRunState,
        _game_assets: &GameAssets,
        _anim: &SpriteAnimation,
    ) {
    }
}
