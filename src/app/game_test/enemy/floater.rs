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

pub struct Floater {
    pub float_frame: usize,
}

impl Floater {
    const FLOAT_DY: &[i32] = &[0, -1, -2, -2, -1, 0, 1, 2, 2, 1 ];

    pub fn new(enemy: &mut EnemyInfo, _game_assets: &GameAssets, _anim: &SpriteAnimation) -> Self {
        enemy.anim_loop = EnemyAnimLoop::Float;
        Floater {
            float_frame: 0,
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

    pub fn update(
        &mut self,
        enemy: &mut EnemyInfo,
        _player: &Player,
        _game_state: &GameRunState,
        _game_assets: &GameAssets,
        _anim: &SpriteAnimation,
    ) {
        self.float_frame += 16;
        if (self.float_frame >> 8) >= Self::FLOAT_DY.len() {
            self.float_frame &= 0xff;
        }
        enemy.draw_off_y = Self::FLOAT_DY[self.float_frame>>8];
    }
}
