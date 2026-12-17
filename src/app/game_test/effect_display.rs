use crate::data_store::{
    DataStore,
    DataAssetId,
    RoomTriggerAnimationLayer,
};

use super::{
    WindowContext,
    AnimationDrawInfo,
    Animation,
    Direction,
    DrawInfo,
    GameAssets,
    GameState,
    GameAction,
};

pub struct EffectDisplay {
    pub x: i32,
    pub y: i32,
    pub effect_num: u16,
    pub one_shot: bool,
    pub direction: Direction,
    pub layer: RoomTriggerAnimationLayer,
    pub pause: bool,
    pub hide: bool,
    pub anim: Animation,
    pub set_effect_id: u16,
}

impl EffectDisplay {
    pub fn new(
        x: i32,
        y: i32,
        effect_num: u16,
        direction: Direction,
        layer: RoomTriggerAnimationLayer,
        sprite_anim_id: DataAssetId,
    ) -> Self {
        EffectDisplay {
            x,
            y,
            effect_num,
            one_shot: true,
            direction,
            layer,
            pause: false,
            hide: false,
            anim: Animation::with_anim_id(sprite_anim_id),
            set_effect_id: u16::MAX,
        }
    }

    pub fn at_end(mut self, set_effect_id: u16) -> Self {
        self.set_effect_id = set_effect_id;
        self
    }

    pub fn one_shot(mut self, one_shot: bool) -> Self {
        self.one_shot = one_shot;
        self
    }

    pub fn at_loop_frame(mut self, loop_index: u8, loop_frame: u8) -> Self {
        self.anim.aloop = loop_index as usize;
        self.anim.frame = (loop_frame as u32) << 8;
        self
    }

    pub fn pause(mut self, pause: bool) -> Self {
        self.pause = pause;
        self
    }

    pub fn tick_engine(
        &mut self,
        game_state: &mut GameState,
        game_assets: &GameAssets,
    ) -> bool {
        if self.pause { return false; }

        let ended = if let Some(anim) = self.anim.get_anim(game_assets.store) && let Some(cur_loop) = self.anim.advance(anim) {
            (self.anim.frame >> 8) as usize >= cur_loop.frame_indices.len()
        } else {
            true
        };
        if ended && self.set_effect_id != u16::MAX {
            game_state.actions.push(GameAction::ActivateEffect { effect_id: self.set_effect_id });
        }
        if self.one_shot { ended } else { false }
    }

    pub fn draw(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        store: &DataStore,
        draw_info: &DrawInfo,
    ) {
        if self.hide { return; }

        let draw_anim_info = AnimationDrawInfo {
            x: self.x,
            y: self.y,
            direction: self.direction,
        };
        self.anim.draw(ui, wc, &draw_anim_info, store, draw_info);
    }
}
