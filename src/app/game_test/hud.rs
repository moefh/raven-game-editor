use crate::data_store::{
    DataAssetId,
    Sprite,
};

use super::{
    GameAssets,
};

pub struct Hud {
    health_meter_sprite_id: Option<DataAssetId>,
    health_tanks_sprite_id: Option<DataAssetId>,
}

impl Hud {
    pub fn new() -> Self {
        Hud {
            health_meter_sprite_id: None,
            health_tanks_sprite_id: None,
        }
    }

    pub fn load_asset_ids(&mut self, assets: &GameAssets) {
        self.health_meter_sprite_id = Some(assets.player_char.hud_health_meter_sprite_id);
        self.health_tanks_sprite_id = Some(assets.player_char.hud_health_tanks_sprite_id);
    }

    pub fn health_meter_sprite<'a>(&self, assets: &'a GameAssets) -> Option<&'a Sprite> {
        self.health_meter_sprite_id.and_then(|id| assets.store.assets.sprites.get(&id))
    }

    pub fn health_tanks_sprite<'a>(&self, assets: &'a GameAssets) -> Option<&'a Sprite> {
        self.health_tanks_sprite_id.and_then(|id| assets.store.assets.sprites.get(&id))
    }
}
