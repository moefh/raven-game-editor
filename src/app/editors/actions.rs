use crate::data_store::{
    DataAssetType,
    DataAssetId,
    DataStore,
};

use super::{
    copy_font_chars_to_prop_font,
    fix_after_tileset_tiles_added,
    fix_after_tileset_tiles_removed,
    fix_after_tileset_tiles_shuffled,
    fix_after_sprite_frames_added,
    fix_after_sprite_frames_removed,
    fix_after_pal_sprite_frames_added,
    fix_after_pal_sprite_frames_removed,
    fix_after_data_table_item_removed,
    fix_after_data_table_items_swapped,
    WindowContext,
    EditorStore,
    DataTableReference,
};
use super::super::{
    add_asset,
    make_unique_asset_name,
    AppWindows,
    AssetImportExport,
    GameTest,
};

pub enum EditorAction {
    StartGameRunnerOnMap { map_id: DataAssetId },
    StartGameRunnerOnRoom { room_id: DataAssetId },
    OpenGameRunnerState {},
    ImportMap { map_id: DataAssetId },
    ImportRoom { room_id: DataAssetId },
    ImportWorld { world_id: DataAssetId },
    ImportSpriteAnimation { animation_id: DataAssetId },
    ImportTileAnimation { tile_anim_id: DataAssetId },
    ExportMap { map_id: DataAssetId },
    ExportRoom { room_id: DataAssetId },
    ExportWorld { world_id: DataAssetId },
    ExportSpriteAnimation { animation_id: DataAssetId },
    ExportTileAnimation { tile_anim_id: DataAssetId },
    PropFontFromFont { font_id: DataAssetId },
    TilesetTilesAdded { tileset_id: DataAssetId, hole_start: u8, hole_size: u8, num_tiles_after_hole: u8 },
    TilesetTilesRemoved { tileset_id: DataAssetId, hole_start: u8, hole_size: u8, num_tiles_after_hole: u8 },
    TilesetTilesShuffled { tileset_id: DataAssetId, shuffle: Vec<u32> },
    SpriteFramesAdded { sprite_id: DataAssetId, hole_start: u32, hole_size: u32, num_frames_after_hole: u32 },
    SpriteFramesRemoved { sprite_id: DataAssetId, hole_start: u32, hole_size: u32, num_frames_after_hole: u32 },
    PalSpriteFramesAdded { pal_sprite_id: DataAssetId, hole_start: u32, hole_size: u32, num_frames_after_hole: u32 },
    PalSpriteFramesRemoved { pal_sprite_id: DataAssetId, hole_start: u32, hole_size: u32, num_frames_after_hole: u32 },
    DataTableItemRemoved { table_ref: DataTableReference, index: usize },
    DataTableItemsSwapped { table_ref: DataTableReference, index1: usize, index2: usize },
}

impl EditorAction {
    pub fn run(
        self,
        wc: &mut WindowContext,
        store: &mut DataStore,
        editors: &mut EditorStore,
        windows: &mut AppWindows,
        asset_io: &mut AssetImportExport,
        game_test: &mut GameTest,
    ) {
        match self {
            EditorAction::StartGameRunnerOnMap { map_id } => {
                for room in store.assets.rooms.iter() {
                    for room_map in &room.maps {
                        if room_map.map_id == map_id {
                            game_test.set_room(Some(room.asset.id), store);
                            windows.collection.game_test.open(wc.egui.ctx);
                            return;
                        }
                    }
                }
                wc.dialogs.open_message_box(
                    wc.window_tracker,
                    "Room Not Found",
                    "You must create a room containing this map."
                );
            }

            EditorAction::StartGameRunnerOnRoom { room_id } => {
                game_test.set_room(Some(room_id), store);
                windows.collection.game_test.open(wc.egui.ctx);
            }

            EditorAction::OpenGameRunnerState {} => {
                windows.collection.game_test_state.open(wc.egui.ctx);
            }

            EditorAction::ImportMap { map_id } => {
                let request_id = format!("import_map_{}", map_id);
                asset_io.add_import_request(request_id.clone(), map_id);
                wc.sys_dialogs.open_file(
                    Some(wc.egui.window),
                    request_id,
                    "map",
                    "Import Map",
                    &[
                        ("Raven Map files (*.ravmap)", &["ravmap"]),
                        ("All files (*.*)", &["*"]),
                    ]
                );
            }

            EditorAction::ExportMap { map_id } => {
                if let Some(map_data) = store.assets.maps.get(&map_id) {
                    let request_id = format!("export_map_{}", map_id);
                    asset_io.add_export_request(request_id.clone(), map_id);
                    wc.sys_dialogs.save_file(
                        Some(wc.egui.window),
                        request_id,
                        "map",
                        "Export Map",
                        &map_data.asset.name,
                        &[
                            ("Raven map files (*.ravmap)", &["ravmap"]),
                            ("All files (*.*)", &["*"]),
                        ]
                    );
                }
            }

            EditorAction::ImportRoom { room_id } => {
                let request_id = format!("import_room_{}", room_id);
                asset_io.add_import_request(request_id.clone(), room_id);
                wc.sys_dialogs.open_file(
                    Some(wc.egui.window),
                    request_id,
                    "room",
                    "Import Room",
                    &[
                        ("Raven Room files (*.ravroom)", &["ravroom"]),
                        ("All files (*.*)", &["*"]),
                    ]
                );
            }

            EditorAction::ExportRoom { room_id } => {
                if let Some(room) = store.assets.rooms.get(&room_id) {
                    let request_id = format!("export_room_{}", room_id);
                    asset_io.add_export_request(request_id.clone(), room_id);
                    wc.sys_dialogs.save_file(
                        Some(wc.egui.window),
                        request_id,
                        "room",
                        "Export Room",
                        &room.asset.name,
                        &[
                            ("Raven room files (*.ravroom)", &["ravroom"]),
                            ("All files (*.*)", &["*"]),
                        ]
                    );
                }
            }

            EditorAction::ImportWorld { world_id } => {
                let request_id = format!("import_world_{}", world_id);
                asset_io.add_import_request(request_id.clone(), world_id);
                wc.sys_dialogs.open_file(
                    Some(wc.egui.window),
                    request_id,
                    "world",
                    "Import World",
                    &[
                        ("Raven World files (*.ravworld)", &["ravworld"]),
                        ("All files (*.*)", &["*"]),
                    ]
                );
            }

            EditorAction::ExportWorld { world_id } => {
                if let Some(world) = store.assets.worlds.get(&world_id) {
                    let request_id = format!("export_world_{}", world_id);
                    asset_io.add_export_request(request_id.clone(), world_id);
                    wc.sys_dialogs.save_file(
                        Some(wc.egui.window),
                        request_id,
                        "world",
                        "Export World",
                        &world.asset.name,
                        &[
                            ("Raven world files (*.ravworld)", &["ravworld"]),
                            ("All files (*.*)", &["*"]),
                        ]
                    );
                }
            }

            EditorAction::ImportSpriteAnimation { animation_id } => {
                let request_id = format!("import_animation_{}", animation_id);
                asset_io.add_import_request(request_id.clone(), animation_id);
                wc.sys_dialogs.open_file(
                    Some(wc.egui.window),
                    request_id,
                    "sprite_animation",
                    "Import Sprite Animation",
                    &[
                        ("Raven sprite animation files (*.ravanim)", &["ravanim"]),
                        ("All files (*.*)", &["*"]),
                    ]
                );
            }

            EditorAction::ExportSpriteAnimation { animation_id } => {
                if let Some(animation) = store.assets.animations.get(&animation_id) {
                    let request_id = format!("export_sprite_animation_{}", animation_id);
                    asset_io.add_export_request(request_id.clone(), animation_id);
                    wc.sys_dialogs.save_file(
                        Some(wc.egui.window),
                        request_id,
                        "sprite_animation",
                        "Export Sprite Animation",
                        &animation.asset.name,
                        &[
                            ("Raven sprite animation files (*.ravanim)", &["ravanim"]),
                            ("All files (*.*)", &["*"]),
                        ]
                    );
                }
            }

            EditorAction::ImportTileAnimation { tile_anim_id } => {
                let request_id = format!("import_tile_animation_{}", tile_anim_id);
                asset_io.add_import_request(request_id.clone(), tile_anim_id);
                wc.sys_dialogs.open_file(
                    Some(wc.egui.window),
                    request_id,
                    "tile_animation",
                    "Import Tile Animation",
                    &[
                        ("Raven tile animation files (*.ravtanim)", &["ravtanim"]),
                        ("All files (*.*)", &["*"]),
                    ]
                );
            }

            EditorAction::ExportTileAnimation { tile_anim_id } => {
                if let Some(tanim) = store.assets.tile_anims.get(&tile_anim_id) {
                    let request_id = format!("export_tile_animation_{}", tile_anim_id);
                    asset_io.add_export_request(request_id.clone(), tile_anim_id);
                    wc.sys_dialogs.save_file(
                        Some(wc.egui.window),
                        request_id,
                        "tile_animation",
                        "Export Tile Animation",
                        &tanim.asset.name,
                        &[
                            ("Raven Tile Animation files (*.ravtanim)", &["ravtanim"]),
                            ("All files (*.*)", &["*"]),
                        ]
                    );
                }
            }

            EditorAction::PropFontFromFont { font_id } => {
                let prop_font_id = match add_asset(
                    DataAssetType::PropFont,
                    None,
                    store,
                    editors,
                    wc.window_tracker,
                ) {
                    Ok(prop_font_id) => { prop_font_id }
                    Err((err_title, err_msg)) => {
                        wc.dialogs.open_message_box(wc.window_tracker, err_title, err_msg);
                        return;
                    }
                };
                if let Some(font) = store.assets.fonts.get(&font_id) {
                    let prop_font_name = make_unique_asset_name(
                        DataAssetType::PropFont,
                        &font.asset.name,
                        false,
                        store
                    );
                    if let Some(prop_font) = store.assets.prop_fonts.get_mut(&prop_font_id) {
                        prop_font.asset.name = prop_font_name;
                        copy_font_chars_to_prop_font(font, prop_font);
                    }
                }
                editors.activate_editor(wc.egui.ctx, prop_font_id);
            }

            EditorAction::TilesetTilesAdded { tileset_id, hole_start, hole_size, num_tiles_after_hole } => {
                fix_after_tileset_tiles_added(wc, store, editors, tileset_id, hole_start, hole_size, num_tiles_after_hole);
            }

            EditorAction::TilesetTilesRemoved { tileset_id, hole_start, hole_size, num_tiles_after_hole } => {
                fix_after_tileset_tiles_removed(wc, store, editors, tileset_id, hole_start, hole_size, num_tiles_after_hole);
            }

            EditorAction::TilesetTilesShuffled { tileset_id, shuffle } => {
                fix_after_tileset_tiles_shuffled(wc, store, editors, tileset_id, shuffle);
            }

            EditorAction::SpriteFramesAdded { sprite_id, hole_start, hole_size, num_frames_after_hole } => {
                fix_after_sprite_frames_added(wc, store, editors, sprite_id, hole_start, hole_size, num_frames_after_hole);
            }

            EditorAction::SpriteFramesRemoved { sprite_id, hole_start, hole_size, num_frames_after_hole } => {
                fix_after_sprite_frames_removed(wc, store, editors, sprite_id, hole_start, hole_size, num_frames_after_hole);
            }

            EditorAction::PalSpriteFramesAdded { pal_sprite_id, hole_start, hole_size, num_frames_after_hole } => {
                fix_after_pal_sprite_frames_added(wc, store, editors, pal_sprite_id, hole_start, hole_size, num_frames_after_hole);
            }

            EditorAction::PalSpriteFramesRemoved { pal_sprite_id, hole_start, hole_size, num_frames_after_hole } => {
                fix_after_pal_sprite_frames_removed(wc, store, editors, pal_sprite_id, hole_start, hole_size, num_frames_after_hole);
            }

            EditorAction::DataTableItemRemoved { table_ref, index } => {
                fix_after_data_table_item_removed(wc, store, editors, table_ref, index);
            }

            EditorAction::DataTableItemsSwapped { table_ref, index1, index2 } => {
                fix_after_data_table_items_swapped(wc, store, editors, table_ref, index1, index2);
            }
        }
    }
}
