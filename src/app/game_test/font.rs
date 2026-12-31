use crate::data_store::{
    DataStore,
    FontDataAssetId,
    Font,
    PropFont,
};

use super::{
    WindowContext,
};
use super::super::editors::{
    FontPainter,
};

pub enum GameAssetFont<'a> {
    Fixed(&'a Font),
    Prop(&'a PropFont),
}

impl<'a> GameAssetFont<'a> {
    pub fn from_fixed_font(font: &'a Font) -> Self {
        GameAssetFont::Fixed(font)
    }

    //pub fn from_prop_font(font: &'a PropFont) -> Self {
    //    GameAssetFont::Prop(font)
    //}

    pub fn from_font_asset_id(font_asset_id: &FontDataAssetId, store: &'a DataStore) -> Option<Self> {
        match font_asset_id {
            FontDataAssetId::Fixed(font_id) => { Some(GameAssetFont::Fixed(store.assets.fonts.get(font_id)?)) }
            FontDataAssetId::Prop(font_id) => { Some(GameAssetFont::Prop(store.assets.prop_fonts.get(font_id)?)) }
        }
    }

    pub fn char_index(ch: u8) -> usize {
        ((ch as u32).clamp(Font::FIRST_CHAR, Font::LAST_CHAR) - Font::FIRST_CHAR) as usize
    }

    pub fn height(&self) -> i32 {
        match self {
            GameAssetFont::Fixed(font) => { font.height as i32 }
            GameAssetFont::Prop(font) => { font.height as i32 }
        }
    }

    pub fn char_width(&self, ch: u8) -> i32 {
        match self {
            GameAssetFont::Fixed(font) => {
                font.width as i32
            }
            GameAssetFont::Prop(font) => {
                font.char_widths[Self::char_index(ch)] as i32
            }
        }

    }

    pub fn text_width(&self, text: &str) -> i32 {
        match self {
            GameAssetFont::Fixed(font) => {
                text.len() as i32 * font.width as i32
            }
            GameAssetFont::Prop(font) => {
                let len = text.bytes().fold(0, |w, c| {
                    w + font.char_widths[Self::char_index(c)] as i32 + 1
                });
                if len > 0 { len - 1 } else { len }
            }
        }
    }
}

impl<'a> FontPainter for GameAssetFont<'a> {
    fn font_height(&self) -> f32 {
        match self {
            GameAssetFont::Fixed(font) => { font.font_height() }
            GameAssetFont::Prop(font) => { font.font_height() }
        }
    }
    fn measure(&self, height: f32, text: &str) -> f32 {
        match self {
            GameAssetFont::Fixed(font) => { font.measure(height, text) }
            GameAssetFont::Prop(font) => { font.measure(height, text) }
        }
    }
    fn paint_char(&self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        ch: char,
        pos: egui::Pos2,
        height: f32,
        color: egui::Color32
    ) -> f32 {
        match self {
            GameAssetFont::Fixed(font) => { font.paint_char(ui, wc, ch, pos, height, color) }
            GameAssetFont::Prop(font) => { font.paint_char(ui, wc, ch, pos, height, color) }
        }
    }
}
