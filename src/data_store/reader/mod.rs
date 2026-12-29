pub mod tokenizer;
mod metadata;
mod value;
mod image_converter;
mod pre_processor;
mod tileset;
mod map_data;
mod room;
mod world;
mod sprite;
mod pal_sprite;
mod sprite_animation;
mod tile_animation;
mod sfx;
mod mod_data;
mod font;
mod prop_font;
mod player_char;
mod enemy;

use std::io::{Result, Error};
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use image_converter::ImageConverter;
use value::{*};

pub use tokenizer::{
    Tokenizer,
    Token,
    TokenData,
    TokenPosition,
};

use pre_processor::{
    PreProcessorLine,
};

use super::{
    StringLogger,
    DataAssetId,
    DataAssetType,
    DataStore,
    DataStoreGameInfo,
    DataAssetIdGenerator,
    DataStoreTables,
    DataStoreTableItem,
    DataStoreItemTable,
    DataStoreEffectTable,
    DataStoreStringTable,
    DataStoreStringTableItem,
    DataAssetCollection,
    DataAssetIdCollection,
    FontDataAssetId,
};
use super::utils::{
    get_asset_type_upper_name,
};

pub fn err<S: AsRef<str>>(msg: S, pos: TokenPosition) -> Error {
    if pos.line != 0 {
        Error::other(format!("line {}: {}", pos.line, msg.as_ref()))
    } else {
        Error::other(msg.as_ref())
    }
}

pub fn error<T, S: AsRef<str>>(msg: S, pos: TokenPosition) -> Result<T> {
    Result::Err(err(msg, pos))
}

pub fn error_with_no_position<T, S: Into<String>>(msg: S) -> Result<T> {
    Result::Err(Error::other(msg.into()))
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemTableType {
    Upgrades,
    Collectables,
    Pickups,
}

impl ItemTableType {
    pub fn enum_name(self) -> &'static str {
        match self {
            ItemTableType::Upgrades => { "TABLE_UPGRADE" }
            ItemTableType::Collectables => { "TABLE_COLLECTABLE" }
            ItemTableType::Pickups => { "TABLE_PICKUP" }
        }
    }
}

// simple numeric arrays
static ARRAY_DEFS: LazyLock<HashMap<String,ValueDef>> = LazyLock::new(|| {
    HashMap::from([
        (String::from("uint8_t"),  ValueDef::U8Array),
        (String::from("uint16_t"), ValueDef::U16Array),
        (String::from("uint32_t"), ValueDef::U32Array),
        (String::from("int8_t"),   ValueDef::I8Array),
        (String::from("int16_t"),  ValueDef::I16Array),
    ])
});

// asset types by name
static ASSET_TYPES_BY_ARRAY_NAME: LazyLock<HashMap<String, DataAssetType>> = LazyLock::new(|| {
    HashMap::from([
        (String::from("sfxs"), DataAssetType::Sfx),
        (String::from("maps"), DataAssetType::MapData),
        (String::from("rooms"), DataAssetType::Room),
        (String::from("fonts"), DataAssetType::Font),
        (String::from("worlds"), DataAssetType::World),
        (String::from("tilesets"), DataAssetType::Tileset),
        (String::from("sprites"), DataAssetType::Sprite),
        (String::from("mods"), DataAssetType::ModData),
        (String::from("prop_fonts"), DataAssetType::PropFont),
        (String::from("pal_sprites"), DataAssetType::PalSprite),
        (String::from("sprite_animations"), DataAssetType::SpriteAnimation),
        (String::from("tile_animations"), DataAssetType::TileAnimation),
        (String::from("player_chars"), DataAssetType::PlayerChar),
        (String::from("enemies"), DataAssetType::Enemy),
    ])
});

// asset structs
static ASSET_STRUCT_DEFS: LazyLock<HashMap<String, ValueDefStruct>> = LazyLock::new(|| {
    HashMap::from([
        (String::from("SFX"), sfx::get_asset_def()),
        (String::from("MAP"), map_data::get_asset_def()),
        (String::from("ROOM"), room::get_asset_def()),
        (String::from("FONT"), font::get_asset_def()),
        (String::from("WORLD"), world::get_asset_def()),
        (String::from("IMAGE"), tileset::get_asset_def()),
        (String::from("MOD_DATA"), mod_data::get_asset_def()),
        (String::from("PROP_FONT"), prop_font::get_asset_def()),
        (String::from("PAL_SPRITE"), pal_sprite::get_asset_def()),
        (String::from("SPRITE_ANIMATION"), sprite_animation::get_asset_def()),
        (String::from("TILE_ANIMATION"), tile_animation::get_asset_def()),
        (String::from("PLAYER_CHAR"), player_char::get_asset_def()),
        (String::from("ENEMY"), enemy::get_asset_def()),
    ])
});

// structs for global variables (not arrays)
static PRE_PROCESSOR_DEFS: LazyLock<HashMap<String, ValueDef>> = LazyLock::new(|| {
    HashMap::from([
        // data
        (String::from("DATA_VGA_BITS_PER_PIXEL"), ValueDef::U8),
        (String::from("DATA_VGA_SYNC_BITS"), ValueDef::U8),
        (String::from("DATA_SAVE_TIMESTAMP"), ValueDef::U64),

        // game info
        (String::from("GAME_LOAD_ROOM_EFFECT_ID"), ValueDef::U16),
        (String::from("GAME_MOD_EVENT_EFFECT_IDS"), ValueDef::U16Array),
        (String::from("GAME_START_MENU_FONT_ID"), ValueDef::AssetRef),
        (String::from("GAME_START_TITLE_PAL_SPRITE_ID"), ValueDef::AssetRef),
        (String::from("GAME_START_TITLE_MOD_DATA_ID"), ValueDef::AssetRef),
        (String::from("GAME_START_PLAYER_CHAR_ID"), ValueDef::AssetRef),
        (String::from("GAME_START_WORLD_ID"), ValueDef::AssetRef),
        (String::from("GAME_START_ROOM_ID"), ValueDef::AssetRef),
        (String::from("GAME_WORLD_TILES_PER_BLOCK"), ValueDef::U8),
    ])
});

const IGNORE_PRE_PROCESSOR_DEFINE_PREFIXES: &[&str] = &[
    "SPRITE_WIDTH_",
    "SPRITE_HEIGHT_",
    "SPRITE_STRIDE_",
    "SPRITE_FRAMES_",
    "PAL_SPRITE_WIDTH_",
    "PAL_SPRITE_HEIGHT_",
    "PAL_SPRITE_FRAMES_",
    "PAL_SPRITE_DEPTH_",
];

const IGNORE_PRE_PROCESSOR_IF_CONDITIONS: &[&str] = &[
    "DATA_BYTES",
    "ADD_ROOM_SCRIPTS",
    "METADATA",
];

// metadata types by name
static METADATA_TYPES_BY_ARRAY_NAME: LazyLock<HashMap<String, DataAssetType>> = LazyLock::new(|| {
    HashMap::from([
        (String::from("sprite_metadata"), DataAssetType::Sprite),
    ])
});

// structs for static arrays that store data used by the asset structs
static STATIC_STRUCT_ARRAY_DEFS: LazyLock<HashMap<String,ValueDefStruct>> = LazyLock::new(|| {
    let global_struct_defs_gen_table = &[
        mod_data::get_global_struct_defs,
        room::get_global_struct_defs,
        world::get_global_struct_defs,
        map_data::get_global_struct_defs,
        player_char::get_global_struct_defs,
    ];
    let mut struct_defs = HashMap::new();
    for global_struct_defs_gen in global_struct_defs_gen_table {
        for (name, struct_def) in global_struct_defs_gen().into_iter() {
            struct_defs.insert(name, struct_def);
        }
    }
    struct_defs
});

// item types by name
static ITEM_TYPES_BY_ARRAY_NAME: LazyLock<HashMap<String, ItemTableType>> = LazyLock::new(|| {
    HashMap::from([
        (String::from("table_upgrades"), ItemTableType::Upgrades),
        (String::from("table_collectables"), ItemTableType::Collectables),
        (String::from("table_pickups"), ItemTableType::Pickups),
    ])
});

// item structs
static TABLE_ITEM_STRUCT_DEFS: LazyLock<HashMap<String, ValueDefStruct>> = LazyLock::new(|| {
    HashMap::from([
        (String::from("TABLE_ITEM"), ValueDefStruct::new(vec![
            (String::from("sprite"), ValueDef::AssetRef),
        ])),
    ])
});

// other custom global structs (e.g. ROOM_SCRIPT)
const CUSTOM_STRUCT_READERS: &[fn(&mut ProjectDataReader, &str) -> Result<bool>] = &[
    room::read_custom_global_struct,
];

// metadata structs
static METADATA_STRUCT_DEFS: LazyLock<HashMap<String, ValueDefStruct>> = LazyLock::new(|| {
    HashMap::from([
        (String::from("SPRITE_METADATA"), metadata::sprite::get_metadata_def()),
    ])
});

// allow array types to be overriden based on type/name (e.g. room indices
// in a world region are uint16_t written as enum identifiers or numbers)
fn override_array_type(project_data: &ProjectData, element_type: &str, array_name: &str) -> Option<ValueDef> {
    world::override_array_type(project_data, element_type, array_name)
}

fn font_ref_value_def() -> ValueDef {
    ValueDef::Struct(ValueDefStruct::new(vec![
        (String::from("type"), ValueDef::Identifier),
        (String::from("font"), ValueDef::Custom(custom_read_font_ref)),  // AssetRef
    ]))
}

fn custom_read_font_ref(reader: &mut ProjectDataReader) -> Result<Value> {
    reader.expect_punct('.')?;
    let mut type_token = reader.expect_any_ident("fixed_index or prop_index")?;
    reader.expect_punct('=')?;
    if let Some(type_name) = type_token.drain_ident() {
        if type_name == "fixed_index" || type_name == "prop_index" {
            Ok(Value::AssetRef(reader.read_asset_ref()?))
        } else {
            error(format!("unknown font type: {}", type_name), type_token.pos)
        }
    } else {
        error(format!("unexpected {}", type_token), type_token.pos)
    }
}

fn get_font_ref_asset_id(val_struct: &ValueStruct, project_data: &ProjectData) -> Result<FontDataAssetId> {
    let font_type = val_struct.get_identifier("type")?;
    let font_type_no_prefix = font_type.name.strip_prefix(&project_data.prefix_upper).ok_or_else(|| {
        err(format!("invalid font type: {}", font_type.name), font_type.pos)
    })?;
    let font_ref = val_struct.get_asset_ref("font")?;
    let font_asset_id = font_ref.get_asset_id(project_data)?;
    match font_type_no_prefix {
        "FONT_TYPE_FIXED" => {
            if project_data.asset_ids.get(&DataAssetType::Font).is_some_and(|asset_ids| asset_ids.contains(&font_asset_id)) {
                return Ok(FontDataAssetId::Fixed(font_asset_id));
            }
        }
        "FONT_TYPE_PROP" => {
            if project_data.asset_ids.get(&DataAssetType::PropFont).is_some_and(|asset_ids| asset_ids.contains(&font_asset_id)) {
                return Ok(FontDataAssetId::Prop(font_asset_id));
            }
        }
        _ => {
            return error(format!("invalid font type: {}", font_type.name), font_type.pos);
        }
    }
    error(format!("font type {} doesn't match reference", font_type.name), font_type.pos)
}

pub struct ProjectData {
    prefix: String,
    got_prefix: bool,
    prefix_lower: String,
    prefix_upper: String,
    room_names_with_scripts: HashSet<String>,

    string_table_values: HashMap<String, Vec<String>>,
    asset_metadata: HashMap<DataAssetType, Vec<ValueStruct>>,
    enums: HashMap<String, Vec<String>>,
    item_tables: HashMap<ItemTableType, Vec<ValueStruct>>,
    data_arrays: HashMap<String, Value>,
    struct_arrays: HashMap<String, ValueArray<ValueStruct>>,
    assets: HashMap<DataAssetType, Vec<ValueStruct>>,
    asset_ids: HashMap<DataAssetType, Vec<DataAssetId>>,
    pre_processor_values: HashMap<String, Value>,
}

impl ProjectData {
    const ASSET_TYPES: &[DataAssetType] = &[
        DataAssetType::Sfx,
        DataAssetType::MapData,
        DataAssetType::Room,
        DataAssetType::Font,
        DataAssetType::World,
        DataAssetType::Tileset,
        DataAssetType::Sprite,
        DataAssetType::ModData,
        DataAssetType::PropFont,
        DataAssetType::PalSprite,
        DataAssetType::SpriteAnimation,
        DataAssetType::TileAnimation,
        DataAssetType::PlayerChar,
        DataAssetType::Enemy,
    ];

    pub fn new() -> Self {
        ProjectData {
            prefix: String::from("PROJECT"),
            got_prefix: false,
            prefix_lower: String::new(),
            prefix_upper: String::new(),
            room_names_with_scripts: HashSet::new(),

            string_table_values: HashMap::new(),
            asset_metadata: HashMap::new(),
            data_arrays: HashMap::new(),
            struct_arrays: HashMap::new(),
            assets: HashMap::new(),
            enums: HashMap::new(),
            item_tables: HashMap::new(),
            asset_ids: HashMap::new(),
            pre_processor_values: HashMap::new(),
        }
    }

    // "$<PREFIX>_$<ASSET_TYPE>_ID_xxx" -> (asset_type, "xxx")
    pub fn ident_to_asset_type_and_ident_name<'a>(&self, ident: &'a str) -> Option<(DataAssetType, &'a str)> {
        let ident = ident.strip_prefix(&self.prefix_upper)?;
        for &asset_type in Self::ASSET_TYPES {
            let asset_type_upper_name = get_asset_type_upper_name(asset_type);
            let ident = match ident.strip_prefix(asset_type_upper_name) {
                Some(ident) => { ident }
                None => { continue; }
            };
            let ident = match ident.strip_prefix("_ID_") {
                Some(ident) => { ident }
                None => { continue; }
            };
            return Some((asset_type, ident));
        }

        None
    }

    pub fn get_asset_type_from_ident_prefix(&self, ident: &str) -> Option<DataAssetType> {
        self.ident_to_asset_type_and_ident_name(ident).map(|(asset_type, _)| asset_type)
    }

    pub fn extract_asset_name<'a>(&self, array_prefix: &str, value_name: &'a ValueName) -> Result<&'a str> {
        if let Some(no_prefix) = value_name.name.strip_prefix(&self.prefix_lower) &&
            let Some(no_array_prefix) = no_prefix.strip_prefix(array_prefix) {
                Ok(no_array_prefix)
            } else {
                error(format!("invalid name: '{}'", value_name.name), value_name.pos)
            }
    }

    fn check_name_match(name: &str, parts: &[&str]) -> bool {
        if name.len() != parts.iter().fold(0, |len, p| len + p.len()) {
            return false;
        }

        let mut pos = 0;
        for part in parts {
            if ! name[pos .. pos + part.len()].eq_ignore_ascii_case(part) {
                return false;
            }
            pos += part.len();
        }
        true
    }

    // return the enum with tag "$<PREFIX>_$<ASSET_TYPE>_IDS"
    pub fn get_asset_enum_items(&self, asset_type: DataAssetType) -> Option<&[String]> {
        let upper_type_name = get_asset_type_upper_name(asset_type);
        let enum_tag_parts = &[ &self.prefix_upper, upper_type_name, "_IDS" ];
        for (name, enum_items) in self.enums.iter() {
            if Self::check_name_match(name, enum_tag_parts) {
                return Some(enum_items);
            }
        }
        None
    }

    // return the index of the asset_id in the enum with tag "$<PREFIX>_$<ASSET_TYPE>_IDS"
    pub fn get_asset_id_name(
        &self,
        asset_id: DataAssetId,
        asset_type: DataAssetType,
    ) -> Option<String> {
        let index = self
            .asset_ids
            .get(&asset_type)
            .and_then(|ids| ids.iter().position(|&id| id == asset_id))?;

        let upper_type_name = get_asset_type_upper_name(asset_type);
        let enum_item_prefix = &[ &self.prefix_upper, upper_type_name, "_ID_" ];
        let enum_item_prefix_len = enum_item_prefix.iter().fold(0, |len, p| len + p.len());
        if let Some(asset_ids_enum) = self.get_asset_enum_items(asset_type) &&
            let Some(item_name) = asset_ids_enum.get(index) &&
            item_name.len() > enum_item_prefix_len &&
            Self::check_name_match(&item_name[..enum_item_prefix_len], enum_item_prefix) {
                Some(String::from(&item_name[enum_item_prefix_len..]).to_lowercase())
            } else {
                None
            }
    }

    // look for enum with tag
    //    <prefix><asset_type>_<asset_name>_<type_name>_NAMES
    // and get the nth item's <X> part if it's in the form
    //    <prefix><asset_type>_<asset_name>_<type_name>_<X>
    pub fn get_asset_data_name(
        &self,
        index: usize,
        asset_type: &str,
        asset_name: &str,
        type_name: &str
    ) -> Option<String> {
        let enum_tag_parts = &[ &self.prefix_upper, asset_type, "_", asset_name, "_", type_name, "_NAMES" ];
        let enum_item_prefix = &[ &self.prefix_upper, asset_type, "_", asset_name, "_", type_name, "_" ];
        let enum_item_prefix_len = enum_item_prefix.iter().fold(0, |len, p| len + p.len());
        for (name, enum_items) in self.enums.iter() {
            if Self::check_name_match(name, enum_tag_parts) {
                return if let Some(item_name) = enum_items.get(index) &&
                    item_name.len() > enum_item_prefix_len &&
                    Self::check_name_match(&item_name[..enum_item_prefix_len], enum_item_prefix) {
                        Some(String::from(&item_name[enum_item_prefix_len..]).to_lowercase())
                    } else {
                        None
                    };
            }
        }
        None
    }

    // look for enum with tag
    //    <prefix><asset_type>_<asset_name>_<type_name>_NAMES
    // and get all the items' <X> part if it's in the form
    //    <prefix><asset_type>_<asset_name>_<type_name>_<X>
    pub fn get_asset_data_enum_names<'a>(
        &'a self,
        asset_type: &str,
        asset_name: &str,
        type_name: &str,
    ) -> Vec<&'a str> {
        let enum_tag_parts = &[ &self.prefix_upper, asset_type, "_", asset_name, "_", type_name, "_NAMES" ];
        let enum_item_prefix = &[ &self.prefix_upper, asset_type, "_", asset_name, "_", type_name, "_" ];
        let enum_item_prefix_len = enum_item_prefix.iter().fold(0, |len, p| len + p.len());
        for (name, enum_items) in self.enums.iter() {
            if Self::check_name_match(name, enum_tag_parts) {
                let mut names = Vec::new();
                for item_name in enum_items {
                    if item_name.len() > enum_item_prefix_len &&
                        Self::check_name_match(&item_name[..enum_item_prefix_len], enum_item_prefix) {
                            names.push(&item_name[enum_item_prefix_len..]);
                        }
                }
                return names;
            }
        }
        Vec::new()
    }

    pub fn get_enum_item_name(&self, index: usize, enum_name: &str) -> Option<String> {
        let enum_tag_parts = &[ &self.prefix_upper, enum_name, "S" ];
        let enum_item_prefix = &[ &self.prefix_upper, enum_name, "_" ];
        let enum_item_prefix_len = enum_item_prefix.iter().fold(0, |len, p| len + p.len());
        for (name, enum_items) in self.enums.iter() {
            if Self::check_name_match(name, enum_tag_parts) {
                return if let Some(item_name) = enum_items.get(index) &&
                    item_name.len() > enum_item_prefix_len &&
                    Self::check_name_match(&item_name[..enum_item_prefix_len], enum_item_prefix) {
                        Some(String::from(&item_name[enum_item_prefix_len..]).to_lowercase())
                    } else {
                        None
                    };
            }
        }
        None
    }

    pub fn get_enum_item_names(&self, enum_name: &str) -> Vec<String> {
        let enum_tag_parts = &[ &self.prefix_upper, enum_name, "S" ];
        let enum_item_prefix = &[ &self.prefix_upper, enum_name, "_" ];
        let enum_item_prefix_len = enum_item_prefix.iter().fold(0, |len, p| len + p.len());
        for (name, enum_items) in self.enums.iter() {
            if Self::check_name_match(name, enum_tag_parts) {
                let mut names = Vec::new();
                for item_name in enum_items {
                    if item_name.len() > enum_item_prefix_len &&
                        Self::check_name_match(&item_name[..enum_item_prefix_len], enum_item_prefix) {
                            names.push(String::from(&item_name[enum_item_prefix_len..]).to_lowercase());
                        }
                }
                return names;
            }
        }
        Vec::new()
    }
}

pub struct ProjectDataFile {
    pub store: DataStore,
    pub metadata: super::metadata::DataStoreMetadata,
}

pub struct ProjectDataReader<'a> {
    logger: &'a mut StringLogger,
    tok: Tokenizer,
    unread_token: Option<Token>,
    last_pos: TokenPosition,
    data: ProjectData,
}

impl<'a> ProjectDataReader<'a> {
    fn new(source: String, logger: &'a mut StringLogger) -> Self {
        ProjectDataReader {
            logger,
            tok: Tokenizer::new(source),
            unread_token: None,
            last_pos: TokenPosition { line: 0 },
            data: ProjectData::new(),
        }
    }

    fn read(&mut self) -> Result<Token> {
        if let Some(t) = self.unread_token.take() {
            self.last_pos.line = t.pos.line;
            return Ok(t);
        }
        let t = self.tok.read()?;
        self.last_pos.line = t.pos.line;
        Ok(t)
    }

    fn unread(&mut self, t: Token) -> Result<()> {
        if self.unread_token.is_none() {
            self.unread_token = Some(t);
            return Ok(());
        }
        error("trying to unread a token while a token is already unread", t.pos)?
    }

    fn unexpected(&self, t: &Token) -> Result<()> {
        error(format!("unexpected '{}'", t), t.pos)
    }

    fn expect_token(&mut self) -> Result<Token> {
        match self.read() {
            Ok(Token { data: TokenData::Eof(), pos }) => error("unexpected <eof>", pos),
            Ok(tok) if ! tok.is_eof() => Ok(tok),
            v => v,
        }
    }

    fn expect_ident(&mut self, ident: &str) -> Result<Token> {
        let t = self.read()?;
        if let Some(got_ident) = t.get_ident() && got_ident == ident {
            return Ok(t);
        }
        error(format!("expected {}, found '{}'", ident, t), t.pos)?
    }

    fn expect_any_ident(&mut self, expected: &str) -> Result<Token> {
        let t = self.read()?;
        if t.is_any_ident() {
            return Ok(t);
        }
        error(format!("expected {}, found '{}'", expected, t), t.pos)?
    }

    fn expect_punct(&mut self, ch: char) -> Result<Token> {
        let t = self.read()?;
        if t.is_punct(ch) {
            return Ok(t)
        }
        error(format!("expected '{}', found '{}'", ch, t), t.pos)?
    }

    fn get_asset_type_for_array_name(&self, asset_array_name: &str, pos: TokenPosition) -> Result<DataAssetType> {
        asset_array_name
            .strip_prefix(&self.data.prefix_lower)
            .and_then(|unprefixed_name| ASSET_TYPES_BY_ARRAY_NAME.get(unprefixed_name).copied())
            .ok_or_else(|| {
                err(format!("can't find asset type for '{}'", asset_array_name), pos)
            })
    }

    fn get_item_type_for_array_name(&self, item_array_name: &str, pos: TokenPosition) -> Result<ItemTableType> {
        item_array_name
            .strip_prefix(&self.data.prefix_lower)
            .and_then(|unprefixed_name| ITEM_TYPES_BY_ARRAY_NAME.get(unprefixed_name).copied())
            .ok_or_else(|| {
                err(format!("can't find item type for '{}'", item_array_name), pos)
            })
    }

    fn get_metadata_type_for_array_name(&self, metadata_array_name: &str, pos: TokenPosition) -> Result<DataAssetType> {
        metadata_array_name
            .strip_prefix(&self.data.prefix_lower)
            .and_then(|unprefixed_name| METADATA_TYPES_BY_ARRAY_NAME.get(unprefixed_name).copied())
            .ok_or_else(|| {
                err(format!("can't find metadata asset type for '{}'", metadata_array_name), pos)
            })
    }

    // ========================================================
    // === NUMBER, IDENTIFIER
    // ========================================================

    fn read_identifier_or_number(&mut self) -> Result<ValueIdentifierOrNumber> {
        let mut t = self.read()?;
        if let Some(ident) = t.drain_ident() {
            Ok(ValueIdentifierOrNumber::Identifier(ident))
        } else if let Some(num) = t.get_number() {
            Ok(ValueIdentifierOrNumber::Number(num))
        } else {
            error(format!("expected identifier or number, found '{}'", t), t.pos)
        }
    }

    fn read_number(&mut self, max: u64) -> Result<u64> {
        let t = self.read()?;
        if let Some(n) = t.get_number() {
            if n <= max {
                return Ok(n)
            }
            error(format!("number too large: {} (must be <= {})", n, max), t.pos)
        } else {
            error(format!("expected number, found '{}'", t), t.pos)
        }
    }

    fn read_signed_number(&mut self, min: i64, max: i64) -> Result<i64> {
        let t = self.read()?;
        if let Some(n) = t.get_number() {
            if n > (i64::MAX as u64) || (n as i64) > max {
                return error(format!("number too large: {} (must be <= {})", n, max), t.pos);
            }
            return Ok(n as i64)
        }
        if t.is_punct('-') {
            let t = self.read()?;
            if let Some(n) = t.get_number() {
                if n > (i64::MAX as u64) || -(n as i64) < min {
                    return error(format!("number too small: {} (must be >= {})", n, min), t.pos);
                }
                return Ok(-(n as i64))
            }
            error(format!("expected number, found '{}'", t), t.pos)?
        }
        error(format!("expected '-' or number, found '{}'", t), t.pos)?
    }

    // =========================================================
    // === VALUE PARSER
    // =========================================================

    fn get_value_def(&self, value_name: &str, table: &'a HashMap<String,ValueDef>) -> Option<&'a ValueDef> {
        if let Some(name) = value_name.strip_prefix(&self.data.prefix_upper) {
            table.get(name)
        } else {
            None
        }
    }

    fn get_struct_def(&self, struct_name: &str, table: &'a HashMap<String,ValueDefStruct>) -> Option<&'a ValueDefStruct> {
        if let Some(name) = struct_name.strip_prefix(&self.data.prefix_upper) {
            table.get(name)
        } else {
            None
        }
    }

    fn read_loop(&mut self) -> Result<Option<Token>> {
        let t = self.expect_token()?;
        if t.is_punct('}') {
            return Ok(None);
        }
        if ! t.is_punct(',') {
            return Ok(Some(t));
        }
        let t = self.expect_token()?;
        if t.is_punct('}') {
            return Ok(None);
        }
        Ok(Some(t))
    }

    fn read_sample_data_ref(&mut self) -> Result<Value> {
        self.expect_punct('{')?;
        self.expect_punct('.')?;
        self.expect_any_ident("field name")?;
        self.expect_punct('=')?;
        let mut name_token = self.expect_any_ident("array name")?;
        self.expect_punct('}')?;
        if let Some(name) = name_token.drain_ident() {
            Ok(Value::ArrayRef(ValueName::new(name, name_token.pos)))
        } else {
            error(format!("unexpected {}", name_token), name_token.pos)
        }
    }

    fn read_array<T>(&mut self, read_element: fn(&mut ProjectDataReader) -> Result<T>) -> Result<ValueArray<T>> {
        let mut data = Vec::new();
        let start = self.expect_punct('{')?;
        while let Some(t) = self.read_loop()? {
            self.unread(t)?;
            data.push(read_element(self)?);
        }
        Ok(ValueArray::new(data, start.pos))
    }

    fn read_struct(&mut self, struct_def: &ValueDefStruct) -> Result<ValueStruct> {
        let start = self.expect_punct('{')?;
        let mut values = HashMap::new();
        let mut stray_tok: Option<Token> = None;
        for (name, value_def) in struct_def.value_defs.iter() {
            if let Some(stray) = stray_tok {
                return error(format!("expected ',', got '{}'", stray), stray.pos);
            }
            values.insert(name.clone(), self.read_value(value_def)?);
            let comma = self.read()?;
            stray_tok = if ! comma.is_punct(',') {
                Some(comma)
            } else {
                None
            };
        }
        if let Some(stray) = stray_tok.take() {
            self.unread(stray)?;
        }
        self.expect_punct('}')?;
        Ok(ValueStruct::new(values, start.pos))
    }

    fn read_asset_ref(&mut self) -> Result<ValueAssetRef> {
        let mut token = self.expect_token()?;

        if let Some(ident) = token.drain_ident() {
            if ident == "NULL" {
                return Ok(ValueAssetRef::none(token.pos));
            } else {
                return Ok(ValueAssetRef::identifier(ident, token.pos));
            }
        }

        if let Some(number) = token.get_number() {
            if number == u16::MAX as u64 {
                return Ok(ValueAssetRef::none(token.pos));
            }
        } else if token.is_punct('&') {
            let mut asset_array_token = self.expect_any_ident("asset array name")?;
            if let Some(asset_array_name) = asset_array_token.drain_ident() {
                let asset_type = self.get_asset_type_for_array_name(&asset_array_name, asset_array_token.pos)?;
                self.expect_punct('[')?;
                let index = self.read_number(u16::MAX as u64)? as usize;
                self.expect_punct(']')?;
                return Ok(ValueAssetRef::table_element(asset_type, index, token.pos));
            }
        }

        error(format!("expected '&', 'NULL', asset identifier enum or 0xffff, got '{}'", token), token.pos)
    }

    fn read_value(&mut self, value_type: &ValueDef) -> Result<Value> {
        match value_type {
            ValueDef::U8  => { Ok(Value::U8 (self.read_number(u8::MAX  as u64)? as u8, self.last_pos)) }
            ValueDef::U16 => { Ok(Value::U16(self.read_number(u16::MAX as u64)? as u16, self.last_pos)) }
            ValueDef::U32 => { Ok(Value::U32(self.read_number(u32::MAX as u64)? as u32, self.last_pos)) }
            ValueDef::U64 => { Ok(Value::U64(self.read_number(u64::MAX)?, self.last_pos)) }
            ValueDef::I8  => { Ok(Value::I8 (self.read_signed_number(i8::MIN  as i64, i8::MAX  as i64)? as i8, self.last_pos)) }
            ValueDef::I16 => { Ok(Value::I16(self.read_signed_number(i16::MIN as i64, i16::MAX as i64)? as i16, self.last_pos)) }
            ValueDef::I32 => { Ok(Value::I32(self.read_signed_number(i32::MIN as i64, i32::MAX as i64)? as i32, self.last_pos)) }

            ValueDef::U8Array => {
                Ok(Value::U8Array(
                    self.read_array(|r| { Ok(r.read_number(u8::MAX as u64)? as u8) })?
                ))
            }

            ValueDef::U16Array => {
                Ok(Value::U16Array(
                    self.read_array(|r| { Ok(r.read_number(u16::MAX as u64)? as u16) })?
                ))
            }

            ValueDef::U32Array => {
                Ok(Value::U32Array(
                    self.read_array(|r| { Ok(r.read_number(u32::MAX as u64)? as u32) })?
                ))
            }

            ValueDef::I8Array => {
                Ok(Value::I8Array(
                    self.read_array(|r| { Ok(r.read_signed_number(i8::MIN as i64, i8::MAX as i64)? as i8) })?
                ))
            }

            ValueDef::I16Array => {
                Ok(Value::I16Array(
                    self.read_array(|r| { Ok(r.read_signed_number(i16::MIN as i64, i16::MAX as i64)? as i16) })?
                ))
            }

            ValueDef::IdentifierOrNumberArray => {
                Ok(Value::IdentifierOrNumberArray(
                    self.read_array(|r| { r.read_identifier_or_number() })?
                ))
            }

            ValueDef::StructArray(struct_def) => {
                let start = self.expect_punct('{')?;
                let mut values = Vec::new();
                while let Some(t) = self.read_loop()? {
                    self.unread(t)?;
                    values.push(self.read_struct(struct_def)?);
                }
                Ok(Value::StructArray(ValueArray::new(values, start.pos)))
            }

            ValueDef::Identifier => {
                let mut ident_token = self.expect_any_ident("identifier")?;
                if let Some(ident) = ident_token.drain_ident() {
                    Ok(Value::Identifier(ValueName::new(ident, ident_token.pos)))
                } else {
                    error(format!("unexpected '{}'", ident_token), ident_token.pos)
                }
            }

            ValueDef::ArrayRef => {
                let mut ident_token = self.expect_any_ident("array name")?;
                if let Some(name) = ident_token.drain_ident() {
                    Ok(Value::ArrayRef(ValueName::new(name, ident_token.pos)))
                } else {
                    error(format!("unexpected '{}'", ident_token), ident_token.pos)
                }
            }

            ValueDef::AssetRef => {
                Ok(Value::AssetRef(self.read_asset_ref()?))
            }

            ValueDef::Struct(value_defs) => {
                Ok(Value::Struct(self.read_struct(value_defs)?))
            }

            ValueDef::Custom(reader) => {
                reader(self)
            }
        }
    }

    fn read_static_data_array(&mut self, type_name: &str) -> Result<()> {
        let mut name_token = self.expect_any_ident("array name")?;
        if let Some(name) = name_token.drain_ident() {
            self.expect_punct('[')?;
            self.expect_punct(']')?;
            self.expect_punct('=')?;
            if let Some(value_type) = override_array_type(&self.data, type_name, &name) {
                let value = self.read_value(&value_type)?;
                self.data.data_arrays.insert(name, value);
            } else if let Some(value_type) = ARRAY_DEFS.get(type_name) {
                let value = self.read_value(value_type)?;
                self.data.data_arrays.insert(name, value);
            } else {
                return error(format!("unsupported array type: {}", type_name), name_token.pos);
            }
            self.expect_punct(';')?;
            Ok(())
        } else {
            self.unexpected(&name_token)
        }
    }

    fn read_static_data_struct_array(&mut self) -> Result<()> {
        let mut struct_tag_token = self.expect_any_ident("struct tag")?;
        let mut name_token = self.expect_any_ident("array name")?;
        if let Some(struct_tag) = struct_tag_token.drain_ident() && let Some(name) = name_token.drain_ident() {
            if let Some(struct_def) = self.get_struct_def(&struct_tag, &STATIC_STRUCT_ARRAY_DEFS) {
                self.expect_punct('[')?;
                self.expect_punct(']')?;
                self.expect_punct('=')?;
                self.expect_punct('{')?;
                let mut values = Vec::new();
                while let Some(t) = self.read_loop()? {
                    self.unread(t)?;
                    values.push(self.read_struct(struct_def)?);
                }
                self.expect_punct(';')?;
                self.data.struct_arrays.insert(name, ValueArray::new(values, name_token.pos));
                Ok(())
            } else {
                error(format!("unknown struct tag for static data: {}", struct_tag), struct_tag_token.pos)
            }
        } else {
            self.unexpected(&struct_tag_token)
        }
    }

    fn read_extern_data(&mut self) -> Result<()> {
        self.expect_ident("const")?;
        self.expect_ident("struct")?;
        self.expect_any_ident("struct tag")?;
        self.expect_any_ident("identifier")?;
        self.expect_punct(';')?;
        Ok(())
    }

    fn read_static_data(&mut self) -> Result<()> {
        self.expect_ident("const")?;
        let type_token = self.expect_any_ident("'struct' or type")?;
        if let Some(type_name) = type_token.get_ident() {
            if type_name == "struct" {
                self.read_static_data_struct_array()
            } else {
                self.read_static_data_array(type_name)
            }
        } else {
            self.unexpected(&type_token)
        }
    }

    fn read_asset_array(&mut self, struct_def: &ValueDefStruct) -> Result<()> {
        let mut name_token = self.expect_any_ident("array name for")?;
        if let Some(name) = name_token.drain_ident() {
            self.expect_punct('[')?;
            self.expect_punct(']')?;
            self.expect_punct('=')?;
            self.expect_punct('{')?;
            let mut values = Vec::new();
            while let Some(t) = self.read_loop()? {
                self.unread(t)?;
                values.push(self.read_struct(struct_def)?);
            }
            let asset_type = self.get_asset_type_for_array_name(&name, name_token.pos)?;
            self.data.assets.insert(asset_type, values);
            self.expect_punct(';')?;
            Ok(())
        } else {
            self.unexpected(&name_token)
        }
    }

    fn read_item_array(&mut self, struct_def: &ValueDefStruct) -> Result<()> {
        let mut name_token = self.expect_any_ident("array name for")?;
        if let Some(name) = name_token.drain_ident() {
            self.expect_punct('[')?;
            self.expect_punct(']')?;
            self.expect_punct('=')?;
            self.expect_punct('{')?;
            let mut values = Vec::new();
            while let Some(t) = self.read_loop()? {
                self.unread(t)?;
                values.push(self.read_struct(struct_def)?);
            }
            let table_type = self.get_item_type_for_array_name(&name, name_token.pos)?;
            self.data.item_tables.insert(table_type, values);
            self.expect_punct(';')?;
            Ok(())
        } else {
            self.unexpected(&name_token)
        }
    }

    fn read_asset_metadata_array(&mut self, struct_def: &ValueDefStruct) -> Result<()> {
        let mut name_token = self.expect_any_ident("array name for")?;
        if let Some(name) = name_token.drain_ident() {
            self.expect_punct('[')?;
            self.expect_punct(']')?;
            self.expect_punct('=')?;
            self.expect_punct('{')?;
            let mut values = Vec::new();
            while let Some(t) = self.read_loop()? {
                self.unread(t)?;
                values.push(self.read_struct(struct_def)?);
            }
            let asset_type = self.get_metadata_type_for_array_name(&name, name_token.pos)?;
            self.data.asset_metadata.insert(asset_type, values);
            self.expect_punct(';')?;
            Ok(())
        } else {
            self.unexpected(&name_token)
        }
    }

    fn read_global_struct(&mut self) -> Result<()> {
        self.expect_ident("struct")?;
        let mut struct_tag_token = self.expect_any_ident("struct tag")?;
        if let Some(struct_tag) = struct_tag_token.drain_ident() {
            if let Some(struct_def) = self.get_struct_def(&struct_tag, &ASSET_STRUCT_DEFS) {
                // read struct array of known assets
                self.read_asset_array(struct_def)?;
                return Ok(());
            } else if let Some(struct_def) = self.get_struct_def(&struct_tag, &TABLE_ITEM_STRUCT_DEFS) {
                // read struct array of item table
                self.read_item_array(struct_def)?;
                return Ok(());
            } else if let Some(struct_def) = self.get_struct_def(&struct_tag, &METADATA_STRUCT_DEFS) {
                // read struct array of asset metadata
                self.read_asset_metadata_array(struct_def)?;
                return Ok(());
            } else if let Some(prefixless_tag) = struct_tag.strip_prefix(&self.data.prefix_upper) {
                // read custom structs
                for custom_reader in CUSTOM_STRUCT_READERS {
                    if custom_reader(self, prefixless_tag)? {
                        return Ok(())
                    }
                }
            }
            error(format!("unknown struct tag for non-static data: {}", struct_tag), struct_tag_token.pos)
        } else {
            self.unexpected(&struct_tag_token)
        }
    }

    fn read_string_table(&mut self) -> Result<()> {
        self.expect_ident("char")?;
        self.expect_punct('*')?;
        let mut name_token = self.expect_any_ident("string table name")?;
        if let Some(name) = name_token.drain_ident() {
            self.expect_punct('[')?;
            self.expect_punct(']')?;
            self.expect_punct('=')?;
            self.expect_punct('{')?;
            let mut strings = Vec::new();
            while let Some(mut t) = self.read_loop()? {
                if let Some(string) = t.drain_string() {
                    strings.push(string);
                } else {
                    return error(format!("expected string, got '{}'", t), t.pos);
                }
            }
            self.expect_punct(';')?;
            self.data.string_table_values.insert(name, strings);
            Ok(())
        } else {
            self.unexpected(&name_token)
        }
    }

    fn read_global_data(&mut self) -> Result<()> {
        let char_or_struct_token = self.expect_any_ident("'struct' or 'char'")?;
        if char_or_struct_token.is_ident("struct") {
            self.unread(char_or_struct_token)?;
            return self.read_global_struct();
        }
        if char_or_struct_token.is_ident("char") {
            self.unread(char_or_struct_token)?;
            return self.read_string_table();
        }
        self.unexpected(&char_or_struct_token)
    }

    fn read_enum(&mut self) -> Result<()> {
        let mut enum_tag_token = self.expect_any_ident("enum tag")?;
        if let Some(enum_tag) = enum_tag_token.drain_ident() {
            self.expect_punct('{')?;
            let mut values = Vec::new();
            while let Some(mut t) = self.read_loop()? {
                if let Some(name) = t.drain_ident() {
                    values.push(name);
                } else {
                    return error(format!("expected enum identifier, got '{}'", t), t.pos);
                }
            }
            self.data.enums.insert(enum_tag, values);
            self.expect_punct(';')?;
            Ok(())
        } else {
            self.unexpected(&enum_tag_token)
        }
    }

    // =========================================================
    // === PRE-PROCESSOR LINES
    // =========================================================

    fn parse_number(source: impl Into<String>, pos: TokenPosition) -> Result<u64> {
        let mut tok = Tokenizer::new(source.into());
        let t = tok.read()?;
        t.get_number().ok_or_else(|| {
            err(format!("expected number, got {}", t), pos)
        })
    }

    fn read_single_value(&mut self, input: &str, value_def: &ValueDef, pos: TokenPosition) -> Result<Value> {
        let mut tokenizer = Tokenizer::new(input.to_owned());
        std::mem::swap(&mut self.tok, &mut tokenizer);
        let result_value = self.read_value(value_def);
        std::mem::swap(&mut self.tok, &mut tokenizer);

        result_value.map(|v| v.with_pos(pos))
    }

    fn handle_pre_processor_line(&mut self, line: String, pos: TokenPosition) -> Result<()> {
        match pre_processor::parse_line(&line)? {
            PreProcessorLine::Define { name, value } => {
                if let Some(value_def) = self.get_value_def(name, &PRE_PROCESSOR_DEFS) {
                    let val = self.read_single_value(value, value_def, pos)?;
                    self.data.pre_processor_values.insert(name.to_owned(), val);
                } else if ! name.strip_prefix(&self.data.prefix_upper).is_some_and(|name| {
                    IGNORE_PRE_PROCESSOR_DEFINE_PREFIXES.iter().find(|&p| { name.starts_with(p) }).is_some()
                }) {
                    self.logger.log(format!(
                        "-> ignoring unknown pre-processor define: '{}' = '{}'",
                        name,
                        value,
                    ));
                }
            }
            PreProcessorLine::If { value } => {
                if ! value.strip_prefix(&self.data.prefix_upper).is_some_and(|name| {
                    IGNORE_PRE_PROCESSOR_IF_CONDITIONS.iter().find(|&cond| *cond == name).is_some()
                }) {
                    self.logger.log(format!(
                        "-> ignoring unknown pre-processor line: #if {}",
                        value,
                    ));
                }
            }
            PreProcessorLine::Elif { value } => {
                self.logger.log(format!(
                    "-> ignoring unknown pre-processor line: #elif {}",
                    value,
                ));
            }
            PreProcessorLine::Else { value } => {
                self.logger.log(format!(
                    "-> ignoring unknown pre-processor line: #else {}",
                    value,
                ));
            }
            PreProcessorLine::Endif { value } => {
                if ! value.strip_prefix("/* ")
                    .and_then(|line| line.strip_prefix(&self.data.prefix_upper))
                    .and_then(|line| line.strip_suffix(" */"))
                    .is_some_and(|name| {
                        name == "DATA_BYTES" ||
                            name == "ADD_ROOM_SCRIPTS" ||
                            name == "METADATA"
                    }) {
                        self.logger.log(format!(
                            "-> ignoring unknown pre-processor line: #endif {}",
                            value,
                        ));
                    }
            }
            PreProcessorLine::Other { line } => {
                self.logger.log(format!(
                    "-> ignoring unknown pre-processor line: {}",
                    line,
                ));
            }
        }
        Ok(())
    }

    fn set_project_prefix(&mut self, prefix: &str, version: &str, pos: TokenPosition) -> Result<()> {
        self.logger.log(format!("-> got project prefix '{}'", prefix));
        self.data.prefix_upper.push_str(prefix);
        self.data.prefix_upper.push('_');
        self.data.prefix_upper.make_ascii_uppercase();
        self.data.prefix_lower.push_str(prefix);
        self.data.prefix_lower.push('_');
        self.data.prefix_lower.make_ascii_lowercase();
        self.data.prefix = prefix.to_owned();
        self.data.got_prefix = true;

        let file_version = Self::parse_number(version.to_owned(), pos)?;
        if file_version > DataStore::VERSION as u64 {
            return error(
                format!(
                    "refusing to parse unknown file version {} (max supported: {})",
                    file_version,
                    DataStore::VERSION
                ),
                pos
            );
        }
        self.logger.log(format!("-> got file version {}", file_version));
        Ok(())
    }

    // =========================================================
    // === PARSER DISPATCH
    // =========================================================

    fn read_data(&mut self) -> Result<()> {
        loop {
            let mut t = self.read()?;

            if t.is_eof() { break; }

            // pre-processor lines
            if let Some(line) = t.drain_pre_processor() {
                if let Some((prefix, version)) = pre_processor::get_data_file_version(&line)? {
                    if ! self.data.got_prefix {
                        self.set_project_prefix(prefix, version, t.pos)?;
                        continue;
                    }

                    return error(format!("found invalid second data file version: {}", line), t.pos);
                }

                if self.data.got_prefix {
                    self.handle_pre_processor_line(line, t.pos)?;
                    continue;
                }
            }

            if ! self.data.got_prefix {
                return error("must have '#define <PREFIX>_DATA_FILE_VERSION' before anything else", t.pos);
            }

            if let Some(ident) = t.get_ident() {
                if ident == "extern" {
                    // room script table declarations: ignore
                    self.read_extern_data()?;
                    continue;
                } else if ident == "static" {
                    // asset data (image pixels, mod patterns, etc):
                    // read to (`data.data_arrays`, `data.struct_arrays`)
                    self.read_static_data()?;
                    continue;
                } else if ident == "const" {
                    // main asset structs: read to `data.asset`
                    self.read_global_data()?;
                    continue;
                } else if ident == "enum" {
                    // asset ids and sub-item names
                    // (room triggers, animation loops, etc):
                    // read to `data.enums`
                    self.read_enum()?;
                    continue;
                }
            }

            error(format!("unexpected '{}'", t), t.pos)?;
        }
        Ok(())
    }

    // =========================================================
    // === CONVERT DATA TO STORE
    // =========================================================

    fn create_string_table(&self, name: &str) -> Result<DataStoreStringTable> {
        let enum_name = format!("TABLE_{}", name.to_ascii_uppercase());
        let names = self.data.get_enum_item_names(&enum_name);

        let table_name = format!("{}table_{}s", self.data.prefix_lower, name);
        if let Some(values) = self.data.string_table_values.get(&table_name) {
            let mut items = Vec::new();
            for (index, value) in values.iter().enumerate() {
                let name = names.get(index)
                    .map(|name| {
                        name.replace("__", "/")
                    })
                    .unwrap_or_else(|| {
                        format!("item_{}", index)
                    });
                items.push(DataStoreStringTableItem {
                    name,
                    value: value.clone(),
                });
            }
            Ok(DataStoreStringTable { items })
        } else {
            Ok(DataStoreStringTable { items: Vec::new() })
        }
    }

    fn create_item_table(&self, item_table_type: ItemTableType) -> Result<DataStoreItemTable> {
        let mut items = Vec::new();
        if let Some(values) = self.data.item_tables.get(&item_table_type) {
            for (index, data) in values.iter().enumerate() {
                let name = self.data.get_enum_item_name(index, item_table_type.enum_name())
                    .map(|name| {
                        name.replace("__", "/")
                    })
                    .unwrap_or_else(|| {
                        format!("item_{}", index)
                    });
                let sprite_ref = data.get_asset_ref("sprite")?;
                let sprite_id = sprite_ref.get_asset_id(&self.data)?;
                items.push(DataStoreTableItem { name, sprite_id });
            }
        }
        Ok(DataStoreItemTable { items })
    }

    fn create_effect_table(&self, enum_name: &str) -> DataStoreEffectTable {
        let names = self.data.get_enum_item_names(enum_name)
            .iter()
            .map(|name| {
                name.replace("__", "/")
            })
            .collect::<Vec<_>>();
        DataStoreEffectTable {
            names,
        }
    }

    fn create_metadata(&self) -> Result<super::metadata::DataStoreMetadata> {
        let mut sprites = HashMap::new();
        for (asset_type, structs) in self.data.asset_metadata.iter() {
            if let Some(asset_ids_of_type) = self.data.asset_ids.get(asset_type) {
                for (&asset_id, asset_struct) in asset_ids_of_type.iter().zip(structs.iter()) {
                    match asset_type {
                        DataAssetType::Sprite => {
                            sprites.insert(asset_id, metadata::sprite::create(asset_struct)?);
                        }
                        _ => {
                            error_with_no_position(format!("unknown metadata asset type: '{:?}'", asset_type))?;
                        }
                    }
                }
            }
        }

        Ok(super::metadata::DataStoreMetadata {
            sprites,
        })
    }

    fn create_game_info(&self, values: &ValueStruct) -> Result<DataStoreGameInfo> {
        let menu_font_ref = values.get_asset_ref("GAME_START_MENU_FONT_ID")?;
        let title_pal_sprite_ref = values.get_asset_ref("GAME_START_TITLE_PAL_SPRITE_ID")?;
        let title_mod_data_ref = values.get_asset_ref("GAME_START_TITLE_MOD_DATA_ID")?;
        let player_char_ref = values.get_asset_ref("GAME_START_PLAYER_CHAR_ID")?;
        let start_world_ref = values.get_asset_ref("GAME_START_WORLD_ID")?;
        let start_room_ref = values.get_asset_ref("GAME_START_ROOM_ID")?;

        let load_room_effect_id = values.get_u16("GAME_LOAD_ROOM_EFFECT_ID")?;
        let mod_event_effect_array = values.get_u16_array("GAME_MOD_EVENT_EFFECT_IDS")?;
        let mod_event_effect_ids = mod_event_effect_array.values.clone().try_into().unwrap_or([u16::MAX; 16]);

        let world_tiles_per_block = values.get_u8("GAME_WORLD_TILES_PER_BLOCK")? as u32;

        Ok(DataStoreGameInfo {
            menu_font_id: menu_font_ref.get_asset_id_or_none(&self.data)?,
            title_pal_sprite_id: title_pal_sprite_ref.get_asset_id_or_none(&self.data)?,
            title_mod_data_id: title_mod_data_ref.get_asset_id_or_none(&self.data)?,
            player_char_id: player_char_ref.get_asset_id_or_none(&self.data)?,
            start_world_id: start_world_ref.get_asset_id_or_none(&self.data)?,
            start_room_id: start_room_ref.get_asset_id_or_none(&self.data)?,
            load_room_effect_id,
            mod_event_effect_ids,
            world_tiles_per_block,
        })
    }

    fn create_pre_processor_values_struct(&self) -> Result<ValueStruct> {
        let mut values = HashMap::new();
        for (name, value) in self.data.pre_processor_values.iter() {
            if let Some(name) = name.strip_prefix(&self.data.prefix_upper) {
                values.insert(name.to_owned(), value.clone());
            }
        }
        Ok(ValueStruct::new(values, TokenPosition { line: 0 }))
    }

    fn create_store(self, id_generator: DataAssetIdGenerator) -> Result<DataStore> {
        let pp = self.create_pre_processor_values_struct()?;
        let vga_bits_per_pixel = pp.get_u8("DATA_VGA_BITS_PER_PIXEL")?;
        let vga_sync_bits = pp.get_u8("DATA_VGA_SYNC_BITS")?;

        if vga_bits_per_pixel != 8 && vga_bits_per_pixel != 6 {
            return error(
                format!("invalid value for vga bits per pixel: {} (must be 8 or 6)", vga_bits_per_pixel),
                pp.get_value_pos("DATA_VGA_BITS_PER_PIXEL")?,
            );
        }

        // create assets
        let mut assets = DataAssetCollection::new();
        let mut asset_ids = DataAssetIdCollection::new();
        let image_converter = ImageConverter::new(vga_bits_per_pixel);
        for (asset_type, asset_structs) in self.data.assets.iter() {
            if let Some(asset_ids_of_type) = self.data.asset_ids.get(asset_type) {
                for (index, asset_struct) in asset_structs.iter().enumerate() {
                    match asset_type {
                        DataAssetType::Tileset => {
                            if let Some(&id) = asset_ids_of_type.get(index) {
                                asset_ids.tilesets.push(id);
                                assets.tilesets.insert(id, tileset::create(id, asset_struct, &self.data, &image_converter)?);
                            }
                        }
                        DataAssetType::MapData => {
                            if let Some(&id) = asset_ids_of_type.get(index) {
                                asset_ids.maps.push(id);
                                assets.maps.insert(id, map_data::create(id, asset_struct, &self.data)?);
                            }
                        }
                        DataAssetType::Room => {
                            if let Some(&id) = asset_ids_of_type.get(index) {
                                asset_ids.rooms.push(id);
                                assets.rooms.insert(id, room::create(id, asset_struct, &self.data)?);
                            }
                        }
                        DataAssetType::World => {
                            if let Some(&id) = asset_ids_of_type.get(index) {
                                asset_ids.worlds.push(id);
                                assets.worlds.insert(id, world::create(id, asset_struct, &self.data)?);
                            }
                        }
                        DataAssetType::Sprite => {
                            if let Some(&id) = asset_ids_of_type.get(index) {
                                asset_ids.sprites.push(id);
                                assets.sprites.insert(id, sprite::create(id, asset_struct, &self.data, &image_converter)?);
                            }
                        }
                        DataAssetType::PalSprite => {
                            if let Some(&id) = asset_ids_of_type.get(index) {
                                asset_ids.pal_sprites.push(id);
                                assets.pal_sprites.insert(id, pal_sprite::create(id, asset_struct, &self.data)?);
                            }
                        }
                        DataAssetType::SpriteAnimation => {
                            if let Some(&id) = asset_ids_of_type.get(index) {
                                asset_ids.animations.push(id);
                                assets.animations.insert(id, sprite_animation::create(id, asset_struct, &self.data)?);
                            }
                        }
                        DataAssetType::TileAnimation => {
                            if let Some(&id) = asset_ids_of_type.get(index) {
                                asset_ids.tile_anims.push(id);
                                assets.tile_anims.insert(id, tile_animation::create(id, asset_struct, &self.data)?);
                            }
                        }
                        DataAssetType::Sfx => {
                            if let Some(&id) = asset_ids_of_type.get(index) {
                                asset_ids.sfxs.push(id);
                                assets.sfxs.insert(id, sfx::create(id, asset_struct, &self.data)?);
                            }
                        }
                        DataAssetType::ModData => {
                            if let Some(&id) = asset_ids_of_type.get(index) {
                                asset_ids.mods.push(id);
                                assets.mods.insert(id, mod_data::create(id, asset_struct, &self.data)?);
                            }
                        }
                        DataAssetType::Font => {
                            if let Some(&id) = asset_ids_of_type.get(index) {
                                asset_ids.fonts.push(id);
                                assets.fonts.insert(id, font::create(id, asset_struct, &self.data)?);
                            }
                        }
                        DataAssetType::PropFont => {
                            if let Some(&id) = asset_ids_of_type.get(index) {
                                asset_ids.prop_fonts.push(id);
                                assets.prop_fonts.insert(id, prop_font::create(id, asset_struct, &self.data)?);
                            }
                        }
                        DataAssetType::PlayerChar => {
                            if let Some(&id) = asset_ids_of_type.get(index) {
                                asset_ids.player_chars.push(id);
                                assets.player_chars.insert(id, player_char::create(id, asset_struct, &self.data)?);
                            }
                        }
                        DataAssetType::Enemy => {
                            if let Some(&id) = asset_ids_of_type.get(index) {
                                asset_ids.enemies.push(id);
                                assets.enemies.insert(id, enemy::create(id, asset_struct, &self.data)?);
                            }
                        }
                    }
                }
            }
        }

        // create item tables
        let interact_prompt = self.create_string_table("interact_prompt")?;
        let tables = DataStoreTables {
            upgrade: self.create_item_table(ItemTableType::Upgrades)?,
            collectable: self.create_item_table(ItemTableType::Collectables)?,
            pickup: self.create_item_table(ItemTableType::Pickups)?,
            effect: self.create_effect_table("TABLE_EFFECT"),
            flag: self.create_effect_table("TABLE_FLAG"),
            interact_prompt,
        };

        // collect game info from pre-processor defines
        let game_info = self.create_game_info(&pp)?;

        Ok(DataStore {
            id_generator,
            game_info,
            assets,
            asset_ids,
            tables,
            project_prefix: self.data.prefix.clone(),
            vga_bits_per_pixel,
            vga_sync_bits,
        })
    }
}

pub fn deserialize_project(input: String, logger: &mut StringLogger) -> Result<ProjectDataFile> {
    let mut reader = ProjectDataReader::new(input, logger);
    reader.read_data()?;

    // generate asset ids
    let mut id_generator = DataAssetIdGenerator::new();
    for (asset_type, asset_structs) in reader.data.assets.iter() {
        let ids: Vec<DataAssetId> = (0..asset_structs.len()).map(|_| id_generator.gen_id()).collect();
        reader.data.asset_ids.insert(*asset_type, ids);
    }

    // convert data/metadata
    let metadata = reader.create_metadata()?;
    let store = reader.create_store(id_generator)?;
    Ok(ProjectDataFile {
        metadata,
        store,
    })
}

fn add_asset_ids(
    project_data: &mut ProjectData,
    store: &DataStore,
) {
    for asset_type in DataAssetType::items() {
        let asset_type_upper_name = get_asset_type_upper_name(asset_type);
        let asset_ids = store.asset_ids.ids_of_type(asset_type).copied().collect::<Vec<_>>();
        let enum_name = format!("{}{}_IDS", project_data.prefix_upper, asset_type_upper_name);
        let enum_values = asset_ids.iter().map(|&asset_id| {
            if let Some(asset) = store.assets.get_asset(asset_id) {
                let name_id = super::DataAsset::name_to_identifier(&asset.name);
                let name_id_upper = name_id.to_ascii_uppercase();
                format!("{}{}_ID_{}", project_data.prefix_upper, asset_type_upper_name, name_id_upper)
            } else {
                // add invalid name to preserve the number of assets in the enum list:
                format!("{}{}_ID_?", project_data.prefix_upper, asset_type_upper_name)
            }
        }).collect::<Vec<_>>();

        project_data.enums.insert(enum_name, enum_values);
        project_data.asset_ids.insert(asset_type, asset_ids);
    }
}

pub fn deserialize_map(
    input: String,
    map_id: DataAssetId,
    store: &DataStore,
    logger: &mut StringLogger
) -> Result<super::MapData> {
    let mut reader = ProjectDataReader::new(input, logger);
    reader.read_data()?;

    add_asset_ids(&mut reader.data, store);

    if let Some((_, asset_structs)) = reader.data.assets.iter().next() && let Some(asset_struct) = asset_structs.first() {
        map_data::create(map_id, asset_struct, &reader.data)
    } else {
        Err(Error::other("map data not found in file"))
    }
}

pub fn deserialize_room(
    input: String,
    room_id: DataAssetId,
    store: &DataStore,
    logger: &mut StringLogger
) -> Result<super::Room> {
    let mut reader = ProjectDataReader::new(input, logger);
    reader.read_data()?;

    add_asset_ids(&mut reader.data, store);

    if let Some((_, asset_structs)) = reader.data.assets.iter().next() && let Some(asset_struct) = asset_structs.first() {
        room::create(room_id, asset_struct, &reader.data)
    } else {
        Err(Error::other("room data not found in file"))
    }
}

pub fn deserialize_world(
    input: String,
    world_id: DataAssetId,
    store: &DataStore,
    logger: &mut StringLogger
) -> Result<super::World> {
    let mut reader = ProjectDataReader::new(input, logger);
    reader.read_data()?;

    add_asset_ids(&mut reader.data, store);

    if let Some((_, asset_structs)) = reader.data.assets.iter().next() && let Some(asset_struct) = asset_structs.first() {
        world::create(world_id, asset_struct, &reader.data)
    } else {
        Err(Error::other("world data not found in file"))
    }
}

pub fn deserialize_sprite_animation(
    input: String,
    animation_id: DataAssetId,
    store: &DataStore,
    logger: &mut StringLogger
) -> Result<super::SpriteAnimation> {
    let mut reader = ProjectDataReader::new(input, logger);
    reader.read_data()?;

    add_asset_ids(&mut reader.data, store);

    if let Some((_, asset_structs)) = reader.data.assets.iter().next() && let Some(asset_struct) = asset_structs.first() {
        sprite_animation::create(animation_id, asset_struct, &reader.data)
    } else {
        Err(Error::other("animation data not found in file"))
    }
}

pub fn deserialize_tile_animation(
    input: String,
    tile_anim_id: DataAssetId,
    store: &DataStore,
    logger: &mut StringLogger
) -> Result<super::TileAnimation> {
    let mut reader = ProjectDataReader::new(input, logger);
    reader.read_data()?;

    add_asset_ids(&mut reader.data, store);

    if let Some((_, asset_structs)) = reader.data.assets.iter().next() && let Some(asset_struct) = asset_structs.first() {
        tile_animation::create(tile_anim_id, asset_struct, &reader.data)
    } else {
        Err(Error::other("tile animation not found in file"))
    }
}
