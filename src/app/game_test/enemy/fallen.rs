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

pub struct Fallen {}

impl Fallen {
    pub fn new(enemy: &mut EnemyInfo, _game_assets: &GameAssets, _anim: &SpriteAnimation) -> Self {
        enemy.anim_loop = EnemyAnimLoop::Fallen;
        Fallen {}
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
        _enemy: &mut EnemyInfo,
        _player: &Player,
        _game_state: &GameRunState,
        _game_assets: &GameAssets,
        _anim: &SpriteAnimation,
    ) {
    }
}
