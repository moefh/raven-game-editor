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
use super::super::GameRunnerState;

pub struct Fallen {}

impl Fallen {
    pub fn new(enemy: &mut EnemyInfo, _game_assets: &GameAssets, _anim: &SpriteAnimation, _store: &DataStore) -> Self {
        enemy.anim_loop = EnemyAnimLoop::Fallen;
        Fallen {}
    }

    pub fn update(
        &mut self,
        _enemy: &mut EnemyInfo,
        _player: &Player,
        _store: &DataStore,
        _game_state: &GameRunnerState,
        _game_assets: &GameAssets,
        _anim: &SpriteAnimation,
    ) {
    }
}
