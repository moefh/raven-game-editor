mod tileset;
mod tile_animation;
mod map_data;
mod room;
mod world;
mod sprite;
mod pal_sprite;
mod sprite_animation;
mod mod_data;
mod sfx;
mod font;
mod prop_font;
mod player_char;
mod enemy;
mod base;
mod utils;

use super::asset_utils::{*};

pub use utils::{*};
pub use tileset::{*};
pub use tile_animation::{*};
pub use map_data::{*};
pub use room::{*};
pub use world::{*};
pub use sprite::{*};
pub use pal_sprite::{*};
pub use sprite_animation::{*};
pub use mod_data::{*};
pub use sfx::{*};
pub use font::{*};
pub use prop_font::{*};
pub use player_char::{*};
pub use enemy::{*};
pub use base::{*};

use crate::data_store::{
    DataStore,
    DataAssetType,
};

#[derive(Clone, Copy)]
pub enum ProjectComparerAssetDiffRef {
    Changed(usize),
    CurOnly(usize),
    OtherOnly(usize),
}

impl ProjectComparerAssetDiffRef {
    pub fn is_changed(self, index: usize) -> bool {
        match self {
            ProjectComparerAssetDiffRef::Changed(n) => { n == index }
            _ => { false }
        }
    }

    pub fn is_cur_only(self, index: usize) -> bool {
        match self {
            ProjectComparerAssetDiffRef::CurOnly(n) => { n == index }
            _ => { false }
        }
    }

    pub fn is_other_only(self, index: usize) -> bool {
        match self {
            ProjectComparerAssetDiffRef::OtherOnly(n) => { n == index }
            _ => { false }
        }
    }
}

pub struct ProjectComparer {
    pub base_project: BaseProjectDiff,
    pub tilesets: TilesetListDiff,
    pub tile_anims: TileAnimationListDiff,
    pub maps: MapListDiff,
    pub rooms: RoomListDiff,
    pub worlds: WorldListDiff,
    pub sprites: SpriteListDiff,
    pub pal_sprites: PalSpriteListDiff,
    pub animations: SpriteAnimationListDiff,
    pub mods: ModListDiff,
    pub sfxs: SfxListDiff,
    pub fonts: FontListDiff,
    pub prop_fonts: PropFontListDiff,
    pub player_chars: PlayerCharListDiff,
    pub enemies: EnemyListDiff,
}

impl ProjectComparer {
    pub fn new() -> Self {
        ProjectComparer {
            base_project: BaseProjectDiff::new(),
            tilesets: TilesetListDiff::new(),
            tile_anims: TileAnimationListDiff::new(),
            maps: MapListDiff::new(),
            rooms: RoomListDiff::new(),
            worlds: WorldListDiff::new(),
            sprites: SpriteListDiff::new(),
            pal_sprites: PalSpriteListDiff::new(),
            animations: SpriteAnimationListDiff::new(),
            mods: ModListDiff::new(),
            sfxs: SfxListDiff::new(),
            fonts: FontListDiff::new(),
            prop_fonts: PropFontListDiff::new(),
            player_chars: PlayerCharListDiff::new(),
            enemies: EnemyListDiff::new(),
        }
    }

    pub fn has_any_asset_differences(&self) -> bool {
        ! (self.tilesets.is_empty() &&
           self.tile_anims.is_empty() &&
           self.maps.is_empty() &&
           self.rooms.is_empty() &&
           self.worlds.is_empty() &&
           self.sprites.is_empty() &&
           self.animations.is_empty() &&
           self.pal_sprites.is_empty() &&
           self.mods.is_empty() &&
           self.sfxs.is_empty() &&
           self.fonts.is_empty() &&
           self.prop_fonts.is_empty() &&
           self.player_chars.is_empty() &&
           self.enemies.is_empty())
    }

    pub fn has_asset_differences(&self, asset_type: DataAssetType) -> bool {
        match asset_type {
            DataAssetType::Tileset => { ! self.tilesets.is_empty() }
            DataAssetType::TileAnimation => { ! self.tile_anims.is_empty() }
            DataAssetType::MapData => { ! self.maps.is_empty() }
            DataAssetType::Room => { ! self.rooms.is_empty() }
            DataAssetType::World => { ! self.worlds.is_empty() }
            DataAssetType::Sprite => { ! self.sprites.is_empty() }
            DataAssetType::SpriteAnimation => { ! self.animations.is_empty() }
            DataAssetType::PalSprite => { ! self.pal_sprites.is_empty() }
            DataAssetType::ModData => { ! self.mods.is_empty() }
            DataAssetType::Sfx => { ! self.sfxs.is_empty() }
            DataAssetType::Font => { ! self.fonts.is_empty() }
            DataAssetType::PropFont => { ! self.prop_fonts.is_empty() }
            DataAssetType::PlayerChar => { ! self.player_chars.is_empty() }
            DataAssetType::Enemy => { ! self.enemies.is_empty() }
        }
    }

    pub fn clear(&mut self) {
        self.base_project.clear();
        self.tilesets.clear();
        self.tile_anims.clear();
        self.maps.clear();
        self.rooms.clear();
        self.worlds.clear();
        self.sprites.clear();
        self.pal_sprites.clear();
        self.animations.clear();
        self.mods.clear();
        self.sfxs.clear();
        self.fonts.clear();
        self.prop_fonts.clear();
        self.player_chars.clear();
        self.enemies.clear();
    }

    pub fn run(&mut self, cur_store: &DataStore, other_store: &DataStore) {
        self.base_project.compare(cur_store, other_store);
        self.tilesets.compare(cur_store, other_store);
        self.tile_anims.compare(cur_store, other_store);
        self.maps.compare(cur_store, other_store);
        self.rooms.compare(cur_store, other_store);
        self.worlds.compare(cur_store, other_store);
        self.sprites.compare(cur_store, other_store);
        self.pal_sprites.compare(cur_store, other_store);
        self.animations.compare(cur_store, other_store);
        self.mods.compare(cur_store, other_store);
        self.sfxs.compare(cur_store, other_store);
        self.fonts.compare(cur_store, other_store);
        self.prop_fonts.compare(cur_store, other_store);
        self.player_chars.compare(cur_store, other_store);
        self.enemies.compare(cur_store, other_store);
    }
}
