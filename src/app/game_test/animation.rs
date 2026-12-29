use crate::data_store::{
    DataStore,
    DataAssetId,
    Sprite,
    SpriteAnimation,
    SpriteAnimationLoop,
};

use super::{
    Direction,
};

const EMPTY_ANIMATION_LOOP: SpriteAnimationLoop = SpriteAnimationLoop {
    name_id: String::new(),
    frame_indices: Vec::new(),
    dont_loop: false,
    frame_speed: 64,
};

pub struct AnimationDrawInfo<'a> {
    pub sprite: &'a Sprite,
    pub frame: u32,
    pub x: i32,
    pub y: i32,
}

pub struct Animation {
    pub sprite_anim_id: Option<DataAssetId>,
    pub sprite_frame: u32,
    pub aloop: usize,
    pub frame: u32,  // 24.8 fixpoint
}

impl Animation {
    pub fn new() -> Self {
        Animation {
            sprite_anim_id: None,
            sprite_frame: 0,
            frame: 0,
            aloop: 0,
        }
    }

    pub fn with_anim_id(sprite_anim_id: DataAssetId) -> Self {
        Animation {
            sprite_anim_id: Some(sprite_anim_id),
            sprite_frame: 0,
            frame: 0,
            aloop: 0,
        }
    }

    pub fn load_anim_id(&mut self, sprite_anim_id: DataAssetId) {
        self.sprite_anim_id = Some(sprite_anim_id);
        self.reset();
    }

    pub fn clear(&mut self) {
        self.sprite_anim_id = None;
        self.frame = 0;
        self.aloop = 0;
    }

    pub fn reset(&mut self) {
        self.frame = 0;
        self.aloop = 0;
        self.sprite_frame = 0;
    }

    pub fn is_at_end(&self, anim: &SpriteAnimation) -> bool {
        if let Some(cur_loop) = anim.loops.get(self.aloop).or_else(|| anim.loops.first()) {
            let loop_frame = (self.frame + cur_loop.frame_speed as u32) >> 8;
            loop_frame as usize >= cur_loop.frame_indices.len()
        } else {
            true
        }
    }

    pub fn get_anim<'a>(&self, store: &'a DataStore) -> Option<&'a SpriteAnimation> {
        self.sprite_anim_id.and_then(|anim_id| store.assets.animations.get(&anim_id))
    }

    fn get_sprite_frame(&mut self, anim: &SpriteAnimation) -> u32 {
        let empty_loop = EMPTY_ANIMATION_LOOP;
        let cur_loop = anim.loops.get(self.aloop)
            .or_else(|| anim.loops.first())
            .unwrap_or(&empty_loop);
        let loop_frame = self.frame >> 8;
        let loop_frame = if loop_frame as usize >= cur_loop.frame_indices.len() {
            if cur_loop.dont_loop {
                let loop_frame = (cur_loop.frame_indices.len() as u32).saturating_sub(1);
                self.frame = loop_frame << 8;
                loop_frame
            } else {
                self.frame &= 0xff;
                0
            }
        } else {
            loop_frame
        };

        cur_loop.frame_indices.get(loop_frame as usize).and_then(|frame| frame.head_index).unwrap_or(0) as u32
    }

    pub fn advance<'a>(&mut self, anim: &'a SpriteAnimation) -> Option<&'a SpriteAnimationLoop> {
        if let Some(cur_loop) = anim.loops.get(self.aloop) {
            self.frame += cur_loop.frame_speed as u32;
            Some(cur_loop)
        } else {
            None
        }
    }

    pub fn update_draw_info(&mut self, store: &DataStore) {
        if let Some(anim) = self.get_anim(store) {
            self.sprite_frame = self.get_sprite_frame(anim);
        }
    }

    pub fn get_draw_info<'a>(
        &self,
        store: &'a DataStore,
        draw_x: i32,
        draw_y: i32,
        direction: Direction,
    ) -> Option<AnimationDrawInfo<'a>> {
        if let Some(anim_id) = self.sprite_anim_id &&
            let Some(anim) = store.assets.animations.get(&anim_id) &&
            let Some(sprite) = store.assets.sprites.get(&anim.sprite_id) {
                let frame = self.sprite_frame;
                let x = match direction {
                    Direction::Left  => { draw_x - (sprite.width as i32 - (anim.clip_rect.x + anim.clip_rect.w)) }
                    Direction::Right => { draw_x - anim.clip_rect.x }
                };
                let y = draw_y - anim.clip_rect.y;
                Some(AnimationDrawInfo { sprite, frame, x, y })
            } else {
                None
            }
    }
}
