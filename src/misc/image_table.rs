use std::sync::LazyLock;

use crate::data_store::{DataAssetType, Tileset};
use crate::image::{StaticImageId, StaticImageData, StaticImageStore};

const TILE_SIZE: u32 = Tileset::TILE_SIZE;

pub struct StaticImages {
    fx_tiles_id: StaticImageId,
    anim_tiles_id: StaticImageId,
    bad_tile_id: StaticImageId,
    no_change_tile_id: StaticImageId,
    store: StaticImageStore,
}

impl StaticImages {
    pub fn fx_tiles(&self) -> &StaticImageData { self.image(self.fx_tiles_id) }
    pub fn anim_tiles(&self) -> &StaticImageData { self.image(self.anim_tiles_id) }
    pub fn bad_tile(&self) -> &StaticImageData { self.image(self.bad_tile_id) }
    pub fn no_change_tile(&self) -> &StaticImageData { self.image(self.no_change_tile_id) }

    fn image(&self, id: StaticImageId) -> &StaticImageData {
        self.store.get(id).unwrap()
    }
}

pub static STATIC_IMAGES: LazyLock<StaticImages> = LazyLock::new(|| {
    let mut store = StaticImageStore::new();
    let fx_tiles_id = store.load_image("effects tiles", TILE_SIZE, TILE_SIZE, include_bytes!("../../assets/EffectsBitmap.png"));
    let anim_tiles_id = store.load_image("animation tiles", TILE_SIZE, TILE_SIZE, include_bytes!("../../assets/AnimationBitmap.png"));
    let bad_tile_id = store.load_image("bad tile", TILE_SIZE, TILE_SIZE, include_bytes!("../../assets/BadTile.png"));
    let no_change_tile_id = store.load_image("no change tile", TILE_SIZE, TILE_SIZE, include_bytes!("../../assets/NoChangeTile.png"));
    StaticImages {
        store,
        fx_tiles_id,
        anim_tiles_id,
        bad_tile_id,
        no_change_tile_id,
    }
});

pub fn get_asset_type_image(asset_type: DataAssetType) -> ImageRef {
    match asset_type {
        DataAssetType::Tileset => IMAGE_REFS.tileset,
        DataAssetType::MapData => IMAGE_REFS.map_data,
        DataAssetType::Room => IMAGE_REFS.room,
        DataAssetType::World => IMAGE_REFS.world,
        DataAssetType::Sprite => IMAGE_REFS.sprite,
        DataAssetType::PalSprite => IMAGE_REFS.pal_sprite,
        DataAssetType::SpriteAnimation => IMAGE_REFS.animation,
        DataAssetType::TileAnimation => IMAGE_REFS.tile_anim,
        DataAssetType::Sfx => IMAGE_REFS.sfx,
        DataAssetType::ModData => IMAGE_REFS.mod_data,
        DataAssetType::Font => IMAGE_REFS.font,
        DataAssetType::PropFont => IMAGE_REFS.prop_font,
        DataAssetType::PlayerChar => IMAGE_REFS.player_char,
        DataAssetType::Enemy => IMAGE_REFS.enemy,
    }
}

#[macro_export]
macro_rules! include_ref_image {
    ($image_ref:expr $(,)?) => {
        egui::ImageSource::Bytes {
            uri: ::std::borrow::Cow::Borrowed($image_ref.uri),
            bytes: egui::load::Bytes::Static($image_ref.bytes),
        }
    };
}

#[macro_export]
macro_rules! image_table {
    ( $( $name:ident: $file:literal ),+ $(,)? ) => (
        pub struct ImageRef {
            pub uri: &'static str,
            pub bytes: &'static [u8],
        }

        #[allow(dead_code)]
        pub struct ImageTable {
            $( pub $name: egui::ImageSource<'static>, )*
        }

        #[allow(dead_code)]
        pub struct ImageRefsTable {
            $( pub $name: ImageRef, )*
        }

        pub const IMAGES: ImageTable = ImageTable {
            $( $name: egui::include_image!($file), )*
        };

        pub const IMAGE_REFS: ImageRefsTable = ImageRefsTable {
            $( $name: $crate::misc::image_table::ImageRef { uri: concat!("bytes://", $file), bytes: include_bytes!($file) }, )*
        };
    );

    () => ()
}

image_table! {
    // menu
    pico: "../../assets/PicoIcon.png",
    new: "../../assets/NewIcon.png",
    open: "../../assets/OpenIcon.png",
    save: "../../assets/SaveIcon.png",
    properties: "../../assets/PropertiesIcon.png",
    import: "../../assets/ImportIcon.png",
    export: "../../assets/ExportIcon.png",
    chicken: "../../assets/ChickenIcon.png",
    trash: "../../assets/TrashIcon.png",
    add: "../../assets/AddIcon.png",
    undo: "../../assets/UndoIcon.png",
    redo: "../../assets/RedoIcon.png",
    cut: "../../assets/CutIcon.png",
    copy: "../../assets/CopyIcon.png",
    paste: "../../assets/PasteIcon.png",
    info: "../../assets/InfoIcon.png",
    header: "../../assets/HeaderIcon.png",
    compare: "../../assets/CompareIcon.png",
    reload: "../../assets/ReloadIcon.png",
    table: "../../assets/TableIcon.png",
    blank: "../../assets/BlankIcon.png",

    // triggers
    room_item: "../../assets/RoomItemIcon.png",
    room_effect: "../../assets/RoomEffectIcon.png",
    room_anim: "../../assets/RoomAnimationIcon.png",

    // window title
    close: "../../assets/Close.png",
    maximize: "../../assets/MaximizeIcon.png",
    un_maximize: "../../assets/UnmaximizeIcon.png",

    // buttons
    pen: "../../assets/PenIcon.png",
    pencil_fg: "../../assets/PencilFgIcon.png",
    pencil_bg: "../../assets/PencilBgIcon.png",
    pencil_para: "../../assets/PencilParaIcon.png",
    fill: "../../assets/FillIcon.png",
    select: "../../assets/SelRectIcon.png",
    v_flip: "../../assets/VFlipIcon.png",
    h_flip: "../../assets/HFlipIcon.png",
    arrow_up: "../../assets/ArrowUpIcon.png",
    arrow_down: "../../assets/ArrowDownIcon.png",
    arrow_left: "../../assets/ArrowLeftIcon.png",
    arrow_right: "../../assets/ArrowRightIcon.png",
    rot_cw: "../../assets/CW90.png",
    rot_ccw: "../../assets/CCW90.png",
    grid: "../../assets/GridIcon.png",
    transparency: "../../assets/TransparencyIcon.png",
    layer_fg: "../../assets/TilesFgIcon.png",
    layer_bg: "../../assets/TilesBgIcon.png",
    layer_bb: "../../assets/TilesBbIcon.png",
    layer_fx: "../../assets/EffectsIcon.png",
    layer_anim: "../../assets/AnimationLayerIcon.png",
    layer_para: "../../assets/ParallaxIcon.png",
    screen: "../../assets/ScreenIcon.png",
    lock: "../../assets/LockIcon.png",
    log: "../../assets/LogIcon.png",
    error: "../../assets/ErrorImage.png",
    ok: "../../assets/OkImage.png",
    fit_zoom: "../../assets/FitZoom.png",
    mouse: "../../assets/MouseIcon.png",
    start_end: "../../assets/StartEndIcon.png",
    collapse_left: "../../assets/CollapseLeftIcon.png",
    collapse_right: "../../assets/CollapseRightIcon.png",
    sfx_disabled: "../../assets/SfxDisabledIcon.png",
    cutscene: "../../assets/CutsceneIcon.png",
    switch: "../../assets/SwitchIcon.png",

    // assets
    tileset: "../../assets/TilesetIcon.png",
    map_data: "../../assets/MapIcon.png",
    room: "../../assets/RoomIcon.png",
    world: "../../assets/WorldIcon.png",
    sprite: "../../assets/SpriteIcon.png",
    pal_sprite: "../../assets/PalSpriteIcon.png",
    animation: "../../assets/AnimationIcon.png",
    tile_anim: "../../assets/TileAnimationIcon.png",
    sfx: "../../assets/SfxIcon.png",
    mod_data: "../../assets/MODicon.png",
    font: "../../assets/FwFontIcon.png",
    prop_font: "../../assets/FontIcon.png",
    player_char: "../../assets/PlayerCharIcon.png",
    enemy: "../../assets/EnemyIcon.png",
}
