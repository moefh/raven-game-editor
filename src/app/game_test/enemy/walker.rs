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
    GameAction,
};

pub struct Walker {}

impl Walker {
    pub fn new(enemy: &mut EnemyInfo, _game_assets: &GameAssets, _anim: &SpriteAnimation) -> Self {
        enemy.anim_loop = EnemyAnimLoop::Run;
        Walker {}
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
        enemy.walk_but_turn_on_bump_or_edge(enemy.direction.dx(), 0, game_state, anim);

        if player.damage_frames_left == 0 && enemy.check_player_collision(player, game_assets.store) {
            game_state.actions.push(GameAction::DamagePlayer { damage: enemy.damage });
        }
    }
}
