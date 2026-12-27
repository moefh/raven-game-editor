use std::result::Result;

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = sound_play)]
    fn sound_play(samples: Vec<i16>, freq: f32, volume: f32);

    #[wasm_bindgen(js_name = sound_add_buffer)]
    fn sound_add_buffer(buffer: Vec<i16>, volume: f32) -> bool;
}

pub struct SoundPlayerImpl {
    pub name: String,
}

impl SoundPlayerImpl {
    pub fn start() -> Result<Self, String> {
        Ok(SoundPlayerImpl {
            name: "browser's Web Audio API".to_owned(),
        })
    }

    pub fn play_s16(&mut self, samples: &[i16], freq: f32, volume: f32) {
        sound_play(samples.to_vec(), freq, volume);
    }

    pub fn play_buffer_s16(&mut self, samples: &[i16], volume: f32) -> bool {
        sound_add_buffer(samples.to_vec(), volume)
    }
}
