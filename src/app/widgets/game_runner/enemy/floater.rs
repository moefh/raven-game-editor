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

pub struct Floater {
    pub initial_y: i32,
    pub float_frame: usize,
}

impl Floater {
    const FLOAT_DY: &[i32] = &[0, -1, -2, -2, -1, 0, 1, 2, 2, 1 ];

    pub fn new(enemy: &mut EnemyInfo, _game_assets: &GameAssets, _anim: &SpriteAnimation, _store: &DataStore) -> Self {
        enemy.anim_loop = EnemyAnimLoop::Float;
        Floater {
            initial_y: enemy.y,
            float_frame: 0,
        }
    }

    pub fn update(
        &mut self,
        enemy: &mut EnemyInfo,
        _player: &Player,
        _store: &DataStore,
        _game_state: &GameRunnerState,
        _game_assets: &GameAssets,
        _anim: &SpriteAnimation,
    ) {
        self.float_frame += 16;
        if (self.float_frame >> 8) >= Self::FLOAT_DY.len() {
            self.float_frame &= 0xff;
        }
        enemy.y = self.initial_y + Self::FLOAT_DY[self.float_frame>>8];
    }
}
