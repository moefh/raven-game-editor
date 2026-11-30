use std::collections::HashMap;

use crate::data_store::{
    self,
    DataAssetId,
    DataAssetType,
    DataStore,
    StringLogger,
    DataStoreMetadata,
};

use super::{
    SysDialogs,
    SysDialogResponse,
    SysDialogOpenFile,
};

#[derive(Clone, Copy)]
enum AssetRequest {
    Import(DataAssetId),
    Export(DataAssetId),
}

pub struct AssetImportExport {
    pending_requests: HashMap<String, AssetRequest>,
}

impl AssetImportExport {
    pub fn new() -> Self {
        AssetImportExport {
            pending_requests: HashMap::new(),
        }
    }

    pub fn add_import_request(&mut self, sys_dialog_id: String, asset_id: DataAssetId) {
        self.pending_requests.insert(sys_dialog_id, AssetRequest::Import(asset_id));
    }

    pub fn add_export_request(&mut self, sys_dialog_id: String, asset_id: DataAssetId) {
        self.pending_requests.insert(sys_dialog_id, AssetRequest::Export(asset_id));
    }

    pub fn check_dialog_response(
        &mut self,
        sys_dialogs: &mut SysDialogs,
        store: &mut DataStore,
        metadata: &DataStoreMetadata,
        logger: &mut StringLogger
    ) -> bool {
        let mut has_errors = false;
        self.pending_requests.retain(|request_id, &mut asset_req| {
            if let Some(SysDialogResponse::File(file)) = sys_dialogs.get_response_for(request_id) {
                match asset_req {
                    AssetRequest::Import(asset_id) => {
                        if Self::import_asset(file, asset_id, store, metadata, logger) {
                            has_errors = true;
                        }
                    }
                    AssetRequest::Export(asset_id) => {
                        if Self::export_asset(file, asset_id, store, metadata, logger) {
                            has_errors = true;
                        }
                    }
                }
                false
            } else {
                true
            }
        });
        has_errors
    }

    fn import_asset(
        file: SysDialogOpenFile,
        asset_id: DataAssetId,
        store: &mut DataStore,
        metadata: &DataStoreMetadata,
        logger: &mut StringLogger
    ) -> bool {
        if let Some(asset) = store.assets.get_asset(asset_id) {
            match asset.asset_type {
                DataAssetType::MapData => { Self::import_map(file, asset_id, store, metadata, logger) }
                DataAssetType::Room => { Self::import_room(file, asset_id, store, metadata, logger) }
                DataAssetType::World => { Self::import_world(file, asset_id, store, metadata, logger) }
                DataAssetType::SpriteAnimation => { Self::import_sprite_animation(file, asset_id, store, metadata, logger) }
                DataAssetType::TileAnimation => { Self::import_tile_animation(file, asset_id, store, metadata, logger) }
                _ => {
                    logger.log(format!("ERROR: import asset type {:?} not implemented!", asset.asset_type));
                    true
                }
            }
        } else {
            logger.log(format!("ERROR: import asset {}: asset not found!", asset_id));
            true
        }
    }

    fn import_map(
        file: SysDialogOpenFile,
        map_id: DataAssetId,
        store: &mut DataStore,
        _metadata: &DataStoreMetadata,
        logger: &mut StringLogger
    ) -> bool {
        logger.log("READING MAP");
        let result = file.read_string().and_then(|content| {
            data_store::deserialize_map(&content, map_id, store, logger)
        });
        match result {
            Ok(mut new_map_data) => {
                if let Some(map_data) = store.assets.maps.get_mut(&map_id) {
                    new_map_data.asset.name.replace_range(.., &map_data.asset.name);
                    std::mem::swap(map_data, &mut new_map_data);
                    logger.log(format!("DONE: map imported from {}", file.filename()));
                    false
                } else {
                    logger.log(format!("ERROR: map id {} not found", map_id));
                    true
                }
            }

            Err(e) => {
                logger.log(format!("ERROR importing map: {}", e));
                true
            }
        }
    }

    fn import_room(
        file: SysDialogOpenFile,
        room_id: DataAssetId,
        store: &mut DataStore,
        _metadata: &DataStoreMetadata,
        logger: &mut StringLogger
    ) -> bool {
        logger.log("READING ROOM");
        let result = file.read_string().and_then(|content| {
            data_store::deserialize_room(&content, room_id, store, logger)
        });
        match result {
            Ok(mut new_room) => {
                if let Some(room) = store.assets.rooms.get_mut(&room_id) {
                    new_room.asset.name.replace_range(.., &room.asset.name);
                    std::mem::swap(room, &mut new_room);
                    logger.log(format!("DONE: room imported from {}", file.filename()));
                    false
                } else {
                    logger.log(format!("ERROR: room id {} not found", room_id));
                    true
                }
            }

            Err(e) => {
                logger.log(format!("ERROR importing room: {}", e));
                true
            }
        }
    }

    fn import_world(
        file: SysDialogOpenFile,
        world_id: DataAssetId,
        store: &mut DataStore,
        _metadata: &DataStoreMetadata,
        logger: &mut StringLogger
    ) -> bool {
        logger.log("READING WORLD");
        let result = file.read_string().and_then(|content| {
            data_store::deserialize_world(&content, world_id, store, logger)
        });
        match result {
            Ok(mut new_world) => {
                if let Some(world) = store.assets.worlds.get_mut(&world_id) {
                    new_world.asset.name.replace_range(.., &world.asset.name);
                    std::mem::swap(world, &mut new_world);
                    logger.log(format!("DONE: world imported from {}", file.filename()));
                    false
                } else {
                    logger.log(format!("ERROR: world id {} not found", world_id));
                    true
                }
            }

            Err(e) => {
                logger.log(format!("ERROR importing world: {}", e));
                true
            }
        }
    }

    fn import_sprite_animation(
        file: SysDialogOpenFile,
        anim_id: DataAssetId,
        store: &mut DataStore,
        _metadata: &DataStoreMetadata,
        logger: &mut StringLogger
    ) -> bool {
        logger.log("READING SPRITE ANIMATION");
        let result = file.read_string().and_then(|content| {
            data_store::deserialize_sprite_animation(&content, anim_id, store, logger)
        });
        match result {
            Ok(mut new_animation) => {
                if let Some(animation) = store.assets.animations.get_mut(&anim_id) {
                    new_animation.asset.name.replace_range(.., &animation.asset.name);
                    std::mem::swap(animation, &mut new_animation);
                    logger.log(format!("DONE: sprite animation imported from {}", file.filename()));
                    false
                } else {
                    logger.log(format!("ERROR: sprite animation id {} not found", anim_id));
                    true
                }
            }

            Err(e) => {
                logger.log(format!("ERROR importing sprite animation: {}", e));
                true
            }
        }
    }

    fn import_tile_animation(
        file: SysDialogOpenFile,
        tile_anim_id: DataAssetId,
        store: &mut DataStore,
        _metadata: &DataStoreMetadata,
        logger: &mut StringLogger
    ) -> bool {
        logger.log("READING TILE ANIMATION");
        let result = file.read_string().and_then(|content| {
            data_store::deserialize_tile_animation(&content, tile_anim_id, store, logger)
        });
        match result {
            Ok(mut new_tile_anim) => {
                if let Some(tile_anim) = store.assets.tile_anims.get_mut(&tile_anim_id) {
                    new_tile_anim.asset.name.replace_range(.., &tile_anim.asset.name);
                    std::mem::swap(tile_anim, &mut new_tile_anim);
                    logger.log(format!("DONE: tile animation imported from {}", file.filename()));
                    false
                } else {
                    logger.log(format!("ERROR: tile animation id {} not found", tile_anim_id));
                    true
                }
            }

            Err(e) => {
                logger.log(format!("ERROR importing tile animation: {}", e));
                true
            }
        }
    }

    fn export_asset(
        file: SysDialogOpenFile,
        asset_id: DataAssetId,
        store: &DataStore,
        metadata: &DataStoreMetadata,
        logger: &mut StringLogger
    ) -> bool {
        if let Some(asset) = store.assets.get_asset(asset_id) {
            match asset.asset_type {
                DataAssetType::MapData => { Self::export_map(file, asset_id, store, metadata, logger) }
                DataAssetType::Room => { Self::export_room(file, asset_id, store, metadata, logger) }
                DataAssetType::World => { Self::export_world(file, asset_id, store, metadata, logger) }
                DataAssetType::SpriteAnimation => { Self::export_sprite_animation(file, asset_id, store, metadata, logger) }
                DataAssetType::TileAnimation => { Self::export_tile_animation(file, asset_id, store, metadata, logger) }
                _ => {
                    logger.log(format!("ERROR: exporting asset type {:?} not implemented!", asset.asset_type));
                    true
                }
            }
        } else {
            logger.log(format!("ERROR: exporting asset {}: asset not found!", asset_id));
            true
        }
    }

    fn export_map(
        file: SysDialogOpenFile,
        map_id: DataAssetId,
        store: &DataStore,
        metadata: &DataStoreMetadata,
        logger: &mut StringLogger
    ) -> bool {
        logger.log("WRITING MAP");
        match store.serialize_map(map_id, metadata, logger).and_then(|content| file.write_string(content)) {
            Ok(()) => {
                logger.log(format!("DONE: map saved to {}", file.filename()));
                false
            }
            Err(e) => {
                logger.log(format!("ERROR exporting map: {}", e));
                true
            }
        }
    }

    fn export_room(
        file: SysDialogOpenFile,
        room_id: DataAssetId,
        store: &DataStore,
        metadata: &DataStoreMetadata,
        logger: &mut StringLogger
    ) -> bool {
        logger.log("WRITING ROOM");
        match store.serialize_room(room_id, metadata, logger).and_then(|content| file.write_string(content)) {
            Ok(()) => {
                logger.log(format!("DONE: room saved to {}", file.filename()));
                false
            }
            Err(e) => {
                logger.log(format!("ERROR exporting room: {}", e));
                true
            }
        }
    }

    fn export_world(
        file: SysDialogOpenFile,
        world_id: DataAssetId,
        store: &DataStore,
        metadata: &DataStoreMetadata,
        logger: &mut StringLogger
    ) -> bool {
        logger.log("WRITING WORLD");
        match store.serialize_world(world_id, metadata, logger).and_then(|content| file.write_string(content)) {
            Ok(()) => {
                logger.log(format!("DONE: world saved to {}", file.filename()));
                false
            }
            Err(e) => {
                logger.log(format!("ERROR exporting wold: {}", e));
                true
            }
        }
    }

    fn export_sprite_animation(
        file: SysDialogOpenFile,
        animation_id: DataAssetId,
        store: &DataStore,
        metadata: &DataStoreMetadata,
        logger: &mut StringLogger
    ) -> bool {
        logger.log("WRITING SPRITE ANIMATION");
        match store.serialize_sprite_animation(animation_id, metadata, logger).and_then(|content| file.write_string(content)) {
            Ok(()) => {
                logger.log(format!("DONE: sprite animation saved to {}", file.filename()));
                false
            }
            Err(e) => {
                logger.log(format!("ERROR exporting sprite animation: {}", e));
                true
            }
        }
    }

    fn export_tile_animation(
        file: SysDialogOpenFile,
        tile_anim_id: DataAssetId,
        store: &DataStore,
        metadata: &DataStoreMetadata,
        logger: &mut StringLogger
    ) -> bool {
        logger.log("WRITING TILE ANIMATION");
        match store.serialize_tile_animation(tile_anim_id, metadata, logger).and_then(|content| file.write_string(content)) {
            Ok(()) => {
                logger.log(format!("DONE: tile animation saved to {}", file.filename()));
                false
            }
            Err(e) => {
                logger.log(format!("ERROR exporting tile animation: {}", e));
                true
            }
        }
    }
}
