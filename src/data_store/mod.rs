mod tileset;
mod map_data;
mod room;
mod world;
mod sprite;
mod sprite_animation;
mod tile_animation;
mod pal_sprite;
mod sfx;
mod mod_data;
mod font;
mod prop_font;
mod player_char;
mod enemy;
mod tables;
mod reader;
mod writer;
mod header_def;
mod hash;
pub mod utils;
pub mod metadata;

use std::{fmt, io};
use std::collections::HashMap;

pub use hash::{
    calc_asset_hash,
    calc_asset_data_hash,
    calc_store_tables_hash,
    DataHash,
    DataHasher,
    HashedData,
};
pub use reader::{
    deserialize_project,
    deserialize_map,
    deserialize_room,
    deserialize_world,
    deserialize_sprite_animation,
    deserialize_tile_animation,
};
pub use reader::tokenizer::{
    Tokenizer,
    Token,
    TokenData,
};
pub use metadata::{
    DataStoreMetadata,
};

pub use tileset::Tileset;
pub use map_data::{
    MapData,
    MapTileChange,
};
pub use room::{
    Room,
    RoomMap,
    RoomTrigger,
    RoomParallax,
    RoomTriggerType,
    RoomTriggerTypeIdent,
    RoomTriggerMapLayer,
    RoomTriggerAnimationLayer,
    RoomCutscene,
    RoomCutsceneAction,
    RoomCutsceneActionType,
    RoomCutsceneActionTypeIdent,
    RoomEntityDirection,
};
pub use world::{
    World,
    WorldRegion,
};
pub use sprite::Sprite;
pub use pal_sprite::{
    PalSprite,
    PalSpriteDepth,
};
pub use sprite_animation::{
    SpriteAnimation,
    SpriteAnimationFrame,
    SpriteAnimationLoop,
};
pub use tile_animation::{
    TileAnimation,
    TileAnimationLoop,
};
pub use sfx::Sfx;
pub use mod_data::{
    MOD_PERIOD_TABLE,
    ModData,
    ModSample,
    ModCell,
};
pub use font::Font;
pub use prop_font::PropFont;
pub use player_char::{
    PlayerChar,
    PlayerCharAssetIds,
    PlayerCharSuit,
    PlayerCharWeapon,
    PlayerCharWeaponShoot,
    PlayerCharWeaponBullet,
    PlayerCharMoveset,
};
pub use enemy::{
    Enemy,
    EnemyType,
};
pub use tables::{
    DataStoreEffectTable,
    DataStoreItemTable,
    DataStoreTableItem,
    DataStoreStringTable,
    DataStoreStringTableItem,
};
pub use header_def::write_header_def;

pub struct StringLogger {
    log: String,
    print: bool,
}

impl StringLogger {
    pub fn new(print: bool) -> Self {
        StringLogger {
            log: String::new(),
            print,
        }
    }

    pub fn log<S: AsRef<str>>(&mut self, msg: S) {
        self.log.push_str(msg.as_ref());
        self.log.push('\n');
        if self.print {
            println!("{}", msg.as_ref());
        }
    }

    pub fn read(&self) -> &str {
        &self.log
    }
}

#[derive(Clone, Copy, Debug)]
pub enum FontDataAssetId {
    Fixed(DataAssetId),
    Prop(DataAssetId),
}

#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub h: i32,
    pub w: i32,
}

impl Rect {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Rect { x, y, w, h }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, PartialOrd, Ord)]
pub struct DataAssetId {
    id: u32,
}

impl fmt::Display for DataAssetId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DataAssetType {
    Tileset,
    MapData,
    Room,
    World,
    Sprite,
    PalSprite,
    SpriteAnimation,
    TileAnimation,
    Sfx,
    ModData,
    Font,
    PropFont,
    PlayerChar,
    Enemy,
}

impl DataAssetType {
    pub fn items() -> impl Iterator<Item=Self> {
        [
            DataAssetType::Tileset,
            DataAssetType::MapData,
            DataAssetType::Room,
            DataAssetType::World,
            DataAssetType::Sprite,
            DataAssetType::PalSprite,
            DataAssetType::SpriteAnimation,
            DataAssetType::TileAnimation,
            DataAssetType::Sfx,
            DataAssetType::ModData,
            DataAssetType::Font,
            DataAssetType::PropFont,
            DataAssetType::PlayerChar,
            DataAssetType::Enemy,
        ].into_iter()
    }

    pub fn name(&self) -> &'static str {
        match self {
            DataAssetType::Tileset => "tileset",
            DataAssetType::MapData => "map",
            DataAssetType::Room => "room",
            DataAssetType::World => "world",
            DataAssetType::Sprite => "sprite",
            DataAssetType::PalSprite => "pal_sprite",
            DataAssetType::SpriteAnimation => "animation",
            DataAssetType::TileAnimation => "tile_animation",
            DataAssetType::Sfx => "sfx",
            DataAssetType::ModData => "mod",
            DataAssetType::Font => "font",
            DataAssetType::PropFont => "prop_font",
            DataAssetType::PlayerChar => "player_char",
            DataAssetType::Enemy => "enemy",
        }
    }
}

pub struct DataAsset {
    pub asset_type: DataAssetType,
    pub id: DataAssetId,
    pub name: String,
}

impl DataAsset {
    pub const PATH_SEPARATOR: &str = "/";
    const IDENTIFIER_PATH_SEPARATOR: &str = "__";

    fn new(asset_type: DataAssetType, id: DataAssetId, name: String) -> Self {
        DataAsset {
            asset_type,
            id,
            name,
        }
    }

    fn duplicate(&self, dup_id: DataAssetId, dup_name: String) -> Self {
        DataAsset {
            asset_type: self.asset_type,
            id: dup_id,
            name: dup_name,
        }
    }

    fn name_to_identifier(name: &str) -> String {
        name.replace(Self::PATH_SEPARATOR, Self::IDENTIFIER_PATH_SEPARATOR)
    }

    fn identifier_to_name(identifier: &str) -> String {
        identifier.replace(Self::IDENTIFIER_PATH_SEPARATOR, Self::PATH_SEPARATOR)
    }
}

pub(crate) trait DuplicableAsset<T> {
    fn duplicate(&self, dup_id: DataAssetId, dup_name: String) -> T;
}

pub trait GenericAsset {
    fn asset(&self) -> &DataAsset;
    fn data_size(&self) -> usize;
}

pub struct DataAssetList<T> {
    store: HashMap<DataAssetId, T>
}

impl<T> DataAssetList<T> {
    fn new() -> Self {
        DataAssetList {
            store: HashMap::new(),
        }
    }

    fn insert(&mut self, id: DataAssetId, asset: T) {
        self.store.insert(id, asset);
    }

    fn remove(&mut self, id: &DataAssetId) -> Option<T> {
        self.store.remove(id)
    }

    pub fn contains(&self, id: &DataAssetId) -> bool {
        self.store.contains_key(id)
    }

    pub fn get(&self, id: &DataAssetId) -> Option<&T> {
        self.store.get(id)
    }

    pub fn get_mut(&mut self, id: &DataAssetId) -> Option<&mut T> {
        self.store.get_mut(id)
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.store.values()
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.store.values_mut()
    }
}

impl<T: DuplicableAsset<T>> DataAssetList<T> {
    fn duplicate_asset(&mut self, id: &DataAssetId, dup_name: &str, id_gen: &mut DataAssetIdGenerator) -> Option<DataAssetId> {
        let dup = if let Some(asset) = self.store.get(id) {
            let dup_id = id_gen.gen_id();
            let dup_asset = asset.duplicate(dup_id, dup_name.to_owned());
            Some((dup_id, dup_asset))
        } else {
            None
        };
        if let Some((dup_id, dup_asset)) = dup {
            self.store.insert(dup_id, dup_asset);
            Some(dup_id)
        } else {
            None
        }
    }
}

pub struct DataAssetIdList {
    store: Vec<DataAssetId>
}

impl DataAssetIdList {
    fn new() -> Self {
        DataAssetIdList {
            store: Vec::new(),
        }
    }

    fn push(&mut self, id: DataAssetId) {
        self.store.push(id);
    }

    fn remove_id(&mut self, remove_id: DataAssetId) {
        self.store.retain(|&id| id != remove_id)
    }

    pub fn len(&self) -> usize {
        self.store.len()
    }

    pub fn iter(&self) -> impl Iterator<Item = &DataAssetId> {
        self.store.iter()
    }

    pub fn get_first(&self) -> Option<DataAssetId> {
        self.store.first().copied()
    }

    pub fn copy_to(&self, copy: &mut Vec<DataAssetId>) {
        copy.splice(.., self.store.iter().copied());
    }
}

pub struct DataAssetCollection {
    pub tilesets: DataAssetList<Tileset>,
    pub maps: DataAssetList<MapData>,
    pub rooms: DataAssetList<Room>,
    pub worlds: DataAssetList<World>,
    pub sprites: DataAssetList<Sprite>,
    pub pal_sprites: DataAssetList<PalSprite>,
    pub animations: DataAssetList<SpriteAnimation>,
    pub tile_anims: DataAssetList<TileAnimation>,
    pub sfxs: DataAssetList<Sfx>,
    pub mods: DataAssetList<ModData>,
    pub fonts: DataAssetList<Font>,
    pub prop_fonts: DataAssetList<PropFont>,
    pub player_chars: DataAssetList<PlayerChar>,
    pub enemies: DataAssetList<Enemy>,
}

impl DataAssetCollection {
    fn new() -> Self {
        DataAssetCollection {
            tilesets: DataAssetList::new(),
            maps: DataAssetList::new(),
            rooms: DataAssetList::new(),
            worlds: DataAssetList::new(),
            sprites: DataAssetList::new(),
            pal_sprites: DataAssetList::new(),
            animations: DataAssetList::new(),
            tile_anims: DataAssetList::new(),
            sfxs: DataAssetList::new(),
            mods: DataAssetList::new(),
            fonts: DataAssetList::new(),
            prop_fonts: DataAssetList::new(),
            player_chars: DataAssetList::new(),
            enemies: DataAssetList::new(),
        }
    }

    pub fn get_asset(&self, asset_id : DataAssetId) -> Option<&DataAsset> {
        if let Some(v) = self.tilesets.get(&asset_id) { return Some(&v.asset); }
        if let Some(v) = self.maps.get(&asset_id) { return Some(&v.asset); }
        if let Some(v) = self.rooms.get(&asset_id) { return Some(&v.asset); }
        if let Some(v) = self.worlds.get(&asset_id) { return Some(&v.asset); }
        if let Some(v) = self.sprites.get(&asset_id) { return Some(&v.asset); }
        if let Some(v) = self.pal_sprites.get(&asset_id) { return Some(&v.asset); }
        if let Some(v) = self.animations.get(&asset_id) { return Some(&v.asset); }
        if let Some(v) = self.tile_anims.get(&asset_id) { return Some(&v.asset); }
        if let Some(v) = self.sfxs.get(&asset_id) { return Some(&v.asset); }
        if let Some(v) = self.mods.get(&asset_id) { return Some(&v.asset); }
        if let Some(v) = self.fonts.get(&asset_id) { return Some(&v.asset); }
        if let Some(v) = self.prop_fonts.get(&asset_id) { return Some(&v.asset); }
        if let Some(v) = self.player_chars.get(&asset_id) { return Some(&v.asset); }
        if let Some(v) = self.enemies.get(&asset_id) { return Some(&v.asset); }
        None
    }

    pub fn get_asset_mut(&mut self, asset_id : DataAssetId) -> Option<&mut DataAsset> {
        if let Some(v) = self.tilesets.get_mut(&asset_id) { return Some(&mut v.asset); }
        if let Some(v) = self.maps.get_mut(&asset_id) { return Some(&mut v.asset); }
        if let Some(v) = self.rooms.get_mut(&asset_id) { return Some(&mut v.asset); }
        if let Some(v) = self.worlds.get_mut(&asset_id) { return Some(&mut v.asset); }
        if let Some(v) = self.sprites.get_mut(&asset_id) { return Some(&mut v.asset); }
        if let Some(v) = self.pal_sprites.get_mut(&asset_id) { return Some(&mut v.asset); }
        if let Some(v) = self.animations.get_mut(&asset_id) { return Some(&mut v.asset); }
        if let Some(v) = self.tile_anims.get_mut(&asset_id) { return Some(&mut v.asset); }
        if let Some(v) = self.sfxs.get_mut(&asset_id) { return Some(&mut v.asset); }
        if let Some(v) = self.mods.get_mut(&asset_id) { return Some(&mut v.asset); }
        if let Some(v) = self.fonts.get_mut(&asset_id) { return Some(&mut v.asset); }
        if let Some(v) = self.prop_fonts.get_mut(&asset_id) { return Some(&mut v.asset); }
        if let Some(v) = self.player_chars.get_mut(&asset_id) { return Some(&mut v.asset); }
        if let Some(v) = self.enemies.get_mut(&asset_id) { return Some(&mut v.asset); }
        None
    }

    pub fn get_generic_asset(&self, asset_id : DataAssetId) -> Option<&dyn GenericAsset> {
        if let Some(v) = self.tilesets.get(&asset_id) { return Some(v); }
        if let Some(v) = self.maps.get(&asset_id) { return Some(v); }
        if let Some(v) = self.rooms.get(&asset_id) { return Some(v); }
        if let Some(v) = self.worlds.get(&asset_id) { return Some(v); }
        if let Some(v) = self.sprites.get(&asset_id) { return Some(v); }
        if let Some(v) = self.pal_sprites.get(&asset_id) { return Some(v); }
        if let Some(v) = self.animations.get(&asset_id) { return Some(v); }
        if let Some(v) = self.tile_anims.get(&asset_id) { return Some(v); }
        if let Some(v) = self.sfxs.get(&asset_id) { return Some(v); }
        if let Some(v) = self.mods.get(&asset_id) { return Some(v); }
        if let Some(v) = self.fonts.get(&asset_id) { return Some(v); }
        if let Some(v) = self.prop_fonts.get(&asset_id) { return Some(v); }
        if let Some(v) = self.player_chars.get(&asset_id) { return Some(v); }
        if let Some(v) = self.enemies.get(&asset_id) { return Some(v); }
        None
    }

    fn asset_has_dependents(&self, id: DataAssetId) -> bool {
        for map in self.maps.iter() {
            if map.tileset_id == id {
                return true;
            }
        }
        for anim in self.animations.iter() {
            if anim.sprite_id == id {
                return true;
            }
        }
        for tanim in self.tile_anims.iter() {
            if tanim.parent_tileset_id == id || tanim.anim_tileset_id == id {
                return true;
            }
        }
        for room in self.rooms.iter() {
            if room.maps.iter().any(|m| m.map_id == id) {
                return true;
            }
            if room.cutscenes.iter().any(|cs| {
                cs.actions.iter().any(|a| {
                    match a.action_type {
                        RoomCutsceneActionType::Unknown {..} |
                        RoomCutsceneActionType::SetHudEnabled {..} |
                        RoomCutsceneActionType::WaitFrames {..} |
                        RoomCutsceneActionType::WaitPlayerAnimationEnd {..} |
                        RoomCutsceneActionType::SetDarkness {..} |
                        RoomCutsceneActionType::MoveDarkness {..} |
                        RoomCutsceneActionType::ResizeDarkness {..} |
                        RoomCutsceneActionType::SetPlayerState {..} |
                        RoomCutsceneActionType::ActivateEffect {..} => {
                            false
                        }
                    }
                })
            }) {
                return true;
            }
            if room.triggers.iter().any(|t| {
                match t.trigger_type {
                    RoomTriggerType::Unknown {..} |
                    RoomTriggerType::PlayerSpawn {..} |
                    RoomTriggerType::GetUpgrade {..} |
                    RoomTriggerType::GetCollectable {..} |
                    RoomTriggerType::GetPickup {..} |
                    RoomTriggerType::WallButton {..} |
                    RoomTriggerType::DetectorButton {..} |
                    RoomTriggerType::UnblockTiles {..} |
                    RoomTriggerType::DisableTileAnimation {..} |
                    RoomTriggerType::ChangeTiles {..} |
                    RoomTriggerType::SetEnemyState {..} |
                    RoomTriggerType::RemoveEnemy {..} |
                    RoomTriggerType::PlayCutscene {..} |
                    RoomTriggerType::UpdateAnimation {..} |
                    RoomTriggerType::CancelAnimation {..} |
                    RoomTriggerType::StopSfx {..} |
                    RoomTriggerType::UpdateMod {..} |
                    RoomTriggerType::StopMod {..} |
                    RoomTriggerType::DelayEffect {..} |
                    RoomTriggerType::SetEffect {..} |
                    RoomTriggerType::SetFlag {..} |
                    RoomTriggerType::SaveGame {..} => { false }

                    RoomTriggerType::EnemySpawn { enemy_id, .. } => { enemy_id == id }
                    RoomTriggerType::Door { dest_room_id, .. } => { dest_room_id == id && room.asset.id != id }
                    RoomTriggerType::StartAnimation { anim_id, .. } => { anim_id == id }
                    RoomTriggerType::PlayOneShotAnimation { anim_id, .. } => { anim_id == id }
                    RoomTriggerType::PlaySfx { sfx_id, .. } => { sfx_id == id }
                    RoomTriggerType::PlayMod { mod_data_id, .. } => { mod_data_id == id }
                }
            }) {
                return true;
            }
        }
        for world in self.worlds.iter() {
            for region in world.regions.iter() {
                if region.rooms.contains(&id) {
                    return true;
                }
            }
        }
        for pchar in self.player_chars.iter() {
            match pchar.msg_font_id {
                FontDataAssetId::Fixed(font_id) if font_id == id => { return true; }
                FontDataAssetId::Prop(font_id) if font_id == id => { return true; }
                _ => {}
            }
            if pchar.hud_suits_sprite_id == id { return true; }
            if pchar.hud_weapons_sprite_id == id { return true; }
            if pchar.msg_nintendo_gamepad_sprite_id == id { return true; }
            if pchar.msg_keyboard_gamepad_sprite_id == id { return true; }
            if pchar.msg_psx_gamepad_sprite_id == id { return true; }
            if pchar.msg_xbox_gamepad_sprite_id == id { return true; }
            for suit in pchar.suits.iter() {
                if suit.anim_id == id { return true; }
            }
            for weapon in pchar.weapons.iter() {
                if weapon.shoot.anim_id == id || weapon.bullet.anim_id == id { return true; }
                if weapon.shoot.sfx_id.is_some_and(|sfx_id| sfx_id == id) { return true; }
                if weapon.bullet.hit_sfx_id.is_some_and(|sfx_id| sfx_id == id) { return true; }
            }
        }
        for enemy in self.enemies.iter() {
            if enemy.anim_id == id {
                return true;
            }
        }
        false
    }

    fn data_size(&self) -> usize {
        let sum = self.tilesets.iter().fold(0, |sum, a| sum + a.data_size());
        let sum = self.maps.iter().fold(sum, |sum, a| sum + a.data_size());
        let sum = self.rooms.iter().fold(sum, |sum, a| sum + a.data_size());
        let sum = self.worlds.iter().fold(sum, |sum, a| sum + a.data_size());
        let sum = self.sprites.iter().fold(sum, |sum, a| sum + a.data_size());
        let sum = self.pal_sprites.iter().fold(sum, |sum, a| sum + a.data_size());
        let sum = self.animations.iter().fold(sum, |sum, a| sum + a.data_size());
        let sum = self.tile_anims.iter().fold(sum, |sum, a| sum + a.data_size());
        let sum = self.sfxs.iter().fold(sum, |sum, a| sum + a.data_size());
        let sum = self.mods.iter().fold(sum, |sum, a| sum + a.data_size());
        let sum = self.fonts.iter().fold(sum, |sum, a| sum + a.data_size());
        let sum = self.prop_fonts.iter().fold(sum, |sum, a| sum + a.data_size());
        let sum = self.player_chars.iter().fold(sum, |sum, a| sum + a.data_size());
        self.enemies.iter().fold(sum, |sum, a| sum + a.data_size())
    }
}

pub struct DataAssetIdCollection {
    pub tilesets: DataAssetIdList,
    pub maps: DataAssetIdList,
    pub rooms: DataAssetIdList,
    pub worlds: DataAssetIdList,
    pub sprites: DataAssetIdList,
    pub pal_sprites: DataAssetIdList,
    pub animations: DataAssetIdList,
    pub tile_anims: DataAssetIdList,
    pub sfxs: DataAssetIdList,
    pub mods: DataAssetIdList,
    pub fonts: DataAssetIdList,
    pub prop_fonts: DataAssetIdList,
    pub player_chars: DataAssetIdList,
    pub enemies: DataAssetIdList,
}

impl DataAssetIdCollection {
    fn new() -> Self {
        DataAssetIdCollection {
            tilesets: DataAssetIdList::new(),
            maps: DataAssetIdList::new(),
            rooms: DataAssetIdList::new(),
            worlds: DataAssetIdList::new(),
            sprites: DataAssetIdList::new(),
            pal_sprites: DataAssetIdList::new(),
            animations: DataAssetIdList::new(),
            tile_anims: DataAssetIdList::new(),
            sfxs: DataAssetIdList::new(),
            mods: DataAssetIdList::new(),
            fonts: DataAssetIdList::new(),
            prop_fonts: DataAssetIdList::new(),
            player_chars: DataAssetIdList::new(),
            enemies: DataAssetIdList::new(),
        }
    }

    pub fn ids_of_type(&self, asset_type: DataAssetType) -> impl Iterator<Item = &DataAssetId> {
        match asset_type {
            DataAssetType::Tileset => self.tilesets.iter(),
            DataAssetType::MapData => self.maps.iter(),
            DataAssetType::Room => self.rooms.iter(),
            DataAssetType::World => self.worlds.iter(),
            DataAssetType::Sprite => self.sprites.iter(),
            DataAssetType::PalSprite => self.pal_sprites.iter(),
            DataAssetType::SpriteAnimation => self.animations.iter(),
            DataAssetType::TileAnimation => self.tile_anims.iter(),
            DataAssetType::Sfx => self.sfxs.iter(),
            DataAssetType::ModData => self.mods.iter(),
            DataAssetType::Font => self.fonts.iter(),
            DataAssetType::PropFont => self.prop_fonts.iter(),
            DataAssetType::PlayerChar => self.player_chars.iter(),
            DataAssetType::Enemy => self.enemies.iter(),
        }
    }
}

struct DataAssetIdGenerator {
    next_id: u32,
}

impl DataAssetIdGenerator {
    fn new() -> Self {
        DataAssetIdGenerator {
            next_id: 0,
        }
    }

    fn gen_id(&mut self) -> DataAssetId {
        let id = self.next_id;
        self.next_id += 1;
        DataAssetId { id }
    }
}

pub struct DataStoreTables {
    pub upgrade: DataStoreItemTable,
    pub collectable: DataStoreItemTable,
    pub pickup: DataStoreItemTable,
    pub effect: DataStoreEffectTable,
    pub flag: DataStoreEffectTable,
    pub interact_prompt: DataStoreStringTable,
}

impl DataStoreTables {
    fn new() -> Self {
        DataStoreTables {
            upgrade: DataStoreItemTable::new(),
            collectable: DataStoreItemTable::new(),
            pickup: DataStoreItemTable::new(),
            effect: DataStoreEffectTable::new(),
            flag: DataStoreEffectTable::new(),
            interact_prompt: DataStoreStringTable::new(),
        }
    }

    pub fn data_hash(&self, hasher: &mut DataHasher) {
        self.upgrade.data_hash(hasher);
        self.collectable.data_hash(hasher);
        self.pickup.data_hash(hasher);
        self.effect.data_hash(hasher);
        self.flag.data_hash(hasher);
        self.interact_prompt.data_hash(hasher);
    }

    pub fn data_size(&self) -> usize {
        self.upgrade.data_size() +
            self.collectable.data_size() +
            self.pickup.data_size() +
            self.interact_prompt.data_size()
    }
}

pub struct DataStoreGameInfo {
    pub load_room_effect_id: u16,
    pub mod_event_effect_ids: [u16; 16],
    pub menu_font_id: Option<DataAssetId>,
    pub title_pal_sprite_id: Option<DataAssetId>,
    pub title_mod_data_id: Option<DataAssetId>,
    pub player_char_id: Option<DataAssetId>,
    pub start_world_id: Option<DataAssetId>,
    pub start_room_id: Option<DataAssetId>,
    pub world_tiles_per_block: u32,
}

impl DataStoreGameInfo {
    pub fn new() -> Self {
        DataStoreGameInfo {
            load_room_effect_id: u16::MAX,
            mod_event_effect_ids: [u16::MAX; 16],
            menu_font_id: None,
            title_pal_sprite_id: None,
            title_mod_data_id: None,
            player_char_id: None,
            start_world_id: None,
            start_room_id: None,
            world_tiles_per_block: 22,
        }
    }

    fn depends_on_asset(&self, id: DataAssetId) -> bool {
        self.menu_font_id.is_some_and(|asset_id| asset_id == id) ||
            self.title_pal_sprite_id.is_some_and(|asset_id| asset_id == id) ||
            self.title_mod_data_id.is_some_and(|asset_id| asset_id == id) ||
            self.player_char_id.is_some_and(|asset_id| asset_id == id) ||
            self.start_world_id.is_some_and(|asset_id| asset_id == id) ||
            self.start_room_id.is_some_and(|asset_id| asset_id == id)
    }
}

pub struct DataStore {
    id_generator: DataAssetIdGenerator,
    pub vga_bits_per_pixel: u8,
    pub vga_sync_bits: u8,
    pub project_prefix: String,
    pub game_info: DataStoreGameInfo,
    pub assets: DataAssetCollection,
    pub asset_ids: DataAssetIdCollection,
    pub tables: DataStoreTables,
}

impl DataStore {
    pub const VERSION: u32 = 15;
    pub const VERSION_DATE: &str = "2026-12-11";

    pub fn new() -> Self {
        DataStore {
            id_generator: DataAssetIdGenerator::new(),
            vga_bits_per_pixel: 8,
            vga_sync_bits: 0xc0,
            game_info: DataStoreGameInfo::new(),
            project_prefix: String::from("PROJECT"),
            assets: DataAssetCollection::new(),
            asset_ids: DataAssetIdCollection::new(),
            tables: DataStoreTables::new(),
        }
    }

    pub fn serialize_project(
        &self,
        metadata: &DataStoreMetadata,
        logger: &mut StringLogger
    ) -> Result<String, io::Error> {
        writer::serialize_project(self, metadata, logger)
    }

    pub fn serialize_map(
        &self,
        map_id: DataAssetId,
        metadata: &DataStoreMetadata,
        logger: &mut StringLogger
    ) -> Result<String, io::Error> {
        writer::serialize_map(map_id, self, metadata, logger)
    }

    pub fn serialize_room(
        &self,
        room_id: DataAssetId,
        metadata: &DataStoreMetadata,
        logger: &mut StringLogger
    ) -> Result<String, io::Error> {
        writer::serialize_room(room_id, self, metadata, logger)
    }

    pub fn serialize_world(
        &self,
        world_id: DataAssetId,
        metadata: &DataStoreMetadata,
        logger: &mut StringLogger
    ) -> Result<String, io::Error> {
        writer::serialize_world(world_id, self, metadata, logger)
    }

    pub fn serialize_sprite_animation(
        &self,
        animation_id: DataAssetId,
        metadata: &DataStoreMetadata,
        logger: &mut StringLogger
    ) -> Result<String, io::Error> {
        writer::serialize_sprite_animation(animation_id, self, metadata, logger)
    }

    pub fn serialize_tile_animation(
        &self,
        tile_anim_id: DataAssetId,
        metadata: &DataStoreMetadata,
        logger: &mut StringLogger
    ) -> Result<String, io::Error> {
        writer::serialize_tile_animation(tile_anim_id, self, metadata, logger)
    }

    fn gen_id(&mut self) -> DataAssetId {
        self.id_generator.gen_id()
    }

    pub fn num_assets(&self) -> usize {
        self.assets.tilesets.store.len() +
            self.assets.maps.store.len() +
            self.assets.rooms.store.len() +
            self.assets.worlds.store.len() +
            self.assets.sprites.store.len() +
            self.assets.pal_sprites.store.len() +
            self.assets.animations.store.len() +
            self.assets.tile_anims.store.len() +
            self.assets.sfxs.store.len() +
            self.assets.mods.store.len() +
            self.assets.fonts.store.len() +
            self.assets.prop_fonts.store.len() +
            self.assets.player_chars.store.len() +
            self.assets.enemies.store.len()
    }

    pub fn data_size(&self) -> usize {
        self.tables.data_size() + self.assets.data_size()
    }

    pub fn asset_has_dependents(&self, id: DataAssetId) -> bool {
        if self.game_info.depends_on_asset(id) {
            return true;
        }
        for table in [&self.tables.upgrade, &self.tables.collectable, &self.tables.pickup] {
            for item in &table.items {
                if item.sprite_id == id {
                    return true;
                }
            }
        }
        self.assets.asset_has_dependents(id)
    }

    pub fn remove_asset(&mut self, id: DataAssetId, metadata: &mut DataStoreMetadata) -> Option<DataAsset> {
        if let Some(v) = self.assets.tilesets.remove(&id) { self.asset_ids.tilesets.remove_id(id); return Some(v.asset); }
        if let Some(v) = self.assets.maps.remove(&id) { self.asset_ids.maps.remove_id(id); return Some(v.asset); }
        if let Some(v) = self.assets.rooms.remove(&id) { self.asset_ids.rooms.remove_id(id); return Some(v.asset); }
        if let Some(v) = self.assets.worlds.remove(&id) { self.asset_ids.worlds.remove_id(id); return Some(v.asset); }
        if let Some(v) = self.assets.pal_sprites.remove(&id) { self.asset_ids.pal_sprites.remove_id(id); return Some(v.asset); }
        if let Some(v) = self.assets.animations.remove(&id) { self.asset_ids.animations.remove_id(id); return Some(v.asset); }
        if let Some(v) = self.assets.tile_anims.remove(&id) { self.asset_ids.tile_anims.remove_id(id); return Some(v.asset); }
        if let Some(v) = self.assets.sfxs.remove(&id) { self.asset_ids.sfxs.remove_id(id); return Some(v.asset); }
        if let Some(v) = self.assets.mods.remove(&id) { self.asset_ids.mods.remove_id(id); return Some(v.asset); }
        if let Some(v) = self.assets.fonts.remove(&id) { self.asset_ids.fonts.remove_id(id); return Some(v.asset); }
        if let Some(v) = self.assets.prop_fonts.remove(&id) { self.asset_ids.prop_fonts.remove_id(id); return Some(v.asset); }
        if let Some(v) = self.assets.player_chars.remove(&id) { self.asset_ids.player_chars.remove_id(id); return Some(v.asset); }
        if let Some(v) = self.assets.enemies.remove(&id) { self.asset_ids.enemies.remove_id(id); return Some(v.asset); }
        if let Some(v) = self.assets.sprites.remove(&id) {
            self.asset_ids.sprites.remove_id(id);
            metadata.remove_sprite(id);
            return Some(v.asset);
        }
        None
    }

    pub fn duplicate_asset(&mut self, id: DataAssetId, dup_name: &str, metadata: &mut DataStoreMetadata) -> Option<DataAssetId> {
        if let Some(dup_id) = self.assets.tilesets.duplicate_asset(&id, dup_name, &mut self.id_generator) {
            self.asset_ids.tilesets.push(dup_id);
            return Some(dup_id);
        }
        if let Some(dup_id) = self.assets.maps.duplicate_asset(&id, dup_name, &mut self.id_generator) {
            self.asset_ids.maps.push(dup_id);
            return Some(dup_id);
        }
        if let Some(dup_id) = self.assets.rooms.duplicate_asset(&id, dup_name, &mut self.id_generator) {
            self.asset_ids.rooms.push(dup_id);
            return Some(dup_id);
        }
        if let Some(dup_id) = self.assets.worlds.duplicate_asset(&id, dup_name, &mut self.id_generator) {
            self.asset_ids.worlds.push(dup_id);
            return Some(dup_id);
        }
        if let Some(dup_id) = self.assets.sprites.duplicate_asset(&id, dup_name, &mut self.id_generator) {
            self.asset_ids.sprites.push(dup_id);
            metadata.duplicate_sprite(id, dup_id);
            return Some(dup_id);
        }
        if let Some(dup_id) = self.assets.pal_sprites.duplicate_asset(&id, dup_name, &mut self.id_generator) {
            self.asset_ids.pal_sprites.push(dup_id);
            return Some(dup_id);
        }
        if let Some(dup_id) = self.assets.animations.duplicate_asset(&id, dup_name, &mut self.id_generator) {
            self.asset_ids.animations.push(dup_id);
            return Some(dup_id);
        }
        if let Some(dup_id) = self.assets.tile_anims.duplicate_asset(&id, dup_name, &mut self.id_generator) {
            self.asset_ids.tile_anims.push(dup_id);
            return Some(dup_id);
        }
        if let Some(dup_id) = self.assets.sfxs.duplicate_asset(&id, dup_name, &mut self.id_generator) {
            self.asset_ids.sfxs.push(dup_id);
            return Some(dup_id);
        }
        if let Some(dup_id) = self.assets.mods.duplicate_asset(&id, dup_name, &mut self.id_generator) {
            self.asset_ids.mods.push(dup_id);
            return Some(dup_id);
        }
        if let Some(dup_id) = self.assets.fonts.duplicate_asset(&id, dup_name, &mut self.id_generator) {
            self.asset_ids.fonts.push(dup_id);
            return Some(dup_id);
        }
        if let Some(dup_id) = self.assets.prop_fonts.duplicate_asset(&id, dup_name, &mut self.id_generator) {
            self.asset_ids.prop_fonts.push(dup_id);
            return Some(dup_id);
        }
        if let Some(dup_id) = self.assets.player_chars.duplicate_asset(&id, dup_name, &mut self.id_generator) {
            self.asset_ids.player_chars.push(dup_id);
            return Some(dup_id);
        }
        if let Some(dup_id) = self.assets.enemies.duplicate_asset(&id, dup_name, &mut self.id_generator) {
            self.asset_ids.enemies.push(dup_id);
            return Some(dup_id);
        }
        None
    }

    pub fn add_tileset(&mut self, name: String) -> Option<DataAssetId> {
        let id = self.gen_id();
        self.asset_ids.tilesets.push(id);
        self.assets.tilesets.insert(id, Tileset::new(id, name));
        Some(id)
    }

    pub fn add_map(&mut self, name: String, tileset_id: DataAssetId) -> Option<DataAssetId> {
        if ! self.assets.tilesets.contains(&tileset_id) {
            return None;
        }
        let id = self.gen_id();
        self.asset_ids.maps.push(id);
        self.assets.maps.insert(id, MapData::new(id, name, tileset_id));
        Some(id)
    }

    pub fn add_room(&mut self, name: String) -> Option<DataAssetId> {
        let id = self.gen_id();
        self.asset_ids.rooms.push(id);
        self.assets.rooms.insert(id, Room::new(id, name));
        Some(id)
    }

    pub fn add_world(&mut self, name: String) -> Option<DataAssetId> {
        let id = self.gen_id();
        self.asset_ids.worlds.push(id);
        self.assets.worlds.insert(id, World::new(id, name));
        Some(id)
    }

    pub fn add_sprite(&mut self, name: String) -> Option<DataAssetId> {
        let id = self.gen_id();
        self.asset_ids.sprites.push(id);
        self.assets.sprites.insert(id, Sprite::new(id, name));
        Some(id)
    }

    pub fn add_pal_sprite(&mut self, name: String) -> Option<DataAssetId> {
        let id = self.gen_id();
        self.asset_ids.pal_sprites.push(id);
        self.assets.pal_sprites.insert(id, PalSprite::new(id, name));
        Some(id)
    }

    pub fn add_animation(&mut self, name: String, sprite_id: DataAssetId) -> Option<DataAssetId> {
        if ! self.assets.sprites.contains(&sprite_id) {
            return None;
        }
        let id = self.gen_id();
        self.asset_ids.animations.push(id);
        self.assets.animations.insert(id, SpriteAnimation::new(id, name, sprite_id));
        Some(id)
    }

    pub fn add_tile_anim(
        &mut self,
        name: String,
        parent_tileset_id: DataAssetId,
        anim_tileset_id: DataAssetId
    ) -> Option<DataAssetId> {
        if ! self.assets.tilesets.contains(&parent_tileset_id) || ! self.assets.tilesets.contains(&anim_tileset_id) {
            return None;
        }
        let id = self.gen_id();
        self.asset_ids.tile_anims.push(id);
        self.assets.tile_anims.insert(id, TileAnimation::new(id, name, parent_tileset_id, anim_tileset_id));
        Some(id)
    }

    pub fn add_sfx(&mut self, name: String) -> Option<DataAssetId> {
        let id = self.gen_id();
        self.asset_ids.sfxs.push(id);
        self.assets.sfxs.insert(id, Sfx::new(id, name));
        Some(id)
    }

    pub fn add_mod(&mut self, name: String) -> Option<DataAssetId> {
        let id = self.gen_id();
        self.asset_ids.mods.push(id);
        self.assets.mods.insert(id, ModData::new(id, name));
        Some(id)
    }

    pub fn add_font(&mut self, name: String) -> Option<DataAssetId> {
        let id = self.gen_id();
        self.asset_ids.fonts.push(id);
        self.assets.fonts.insert(id, Font::new(id, name));
        Some(id)
    }

    pub fn add_prop_font(&mut self, name: String) -> Option<DataAssetId> {
        let id = self.gen_id();
        self.asset_ids.prop_fonts.push(id);
        self.assets.prop_fonts.insert(id, PropFont::new(id, name));
        Some(id)
    }

    pub fn add_player_char(
        &mut self,
        name: String,
        asset_ids: PlayerCharAssetIds,
    ) -> Option<DataAssetId> {
        let id = self.gen_id();
        self.asset_ids.player_chars.push(id);
        self.assets.player_chars.insert(id, PlayerChar::new(id, name, asset_ids));
        Some(id)
    }

    pub fn add_enemy(&mut self, name: String, anim_id: DataAssetId) -> Option<DataAssetId> {
        let id = self.gen_id();
        self.asset_ids.enemies.push(id);
        self.assets.enemies.insert(id, Enemy::new(id, name, anim_id));
        Some(id)
    }
}
