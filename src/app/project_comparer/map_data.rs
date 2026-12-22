use crate::data_store::{
    calc_asset_data_hash,
    DataStore,
    DataAssetId,
    MapData,
};

pub struct MapListDiff {
    pub diffs: Vec<MapDiff>,
    pub other_only: Vec<DataAssetId>,
    pub cur_only: Vec<DataAssetId>,
}

impl MapListDiff {
    pub fn new() -> Self {
        MapListDiff {
            diffs: Vec::new(),
            cur_only: Vec::new(),
            other_only: Vec::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.diffs.is_empty() && self.cur_only.is_empty() && self.other_only.is_empty()
    }

    pub fn clear(&mut self) {
        self.diffs.clear();
        self.cur_only.clear();
        self.other_only.clear();
    }

    pub fn compare(&mut self, cur_store: &DataStore, other_store: &DataStore) {
        self.diffs.clear();
        self.cur_only.clear();
        self.other_only.clear();

        self.cur_only.splice(.., cur_store.asset_ids.maps.iter().copied());
        for other in other_store.assets.maps.iter() {
            self.cur_only.retain(|cur_id| {
                ! cur_store.assets.maps.get(cur_id).is_some_and(|cur| cur.asset.name == other.asset.name)
            });
            if let Some(cur) = super::get_map_by_name(cur_store, &other.asset.name) {
                if let Some(diff) = MapDiff::compare(cur, other) {
                    self.diffs.push(diff);
                }
            } else {
                self.other_only.push(other.asset.id);
            }
        }
    }
}

pub struct MapTilesDiff {
    pub width: u32,
    pub height: u32,
    pub bitmap: Vec<u8>,
}

impl MapTilesDiff {
    fn new(cur: &MapData, other: &MapData) -> Self {
        let width = cur.width.max(other.width);
        let height = cur.height.max(other.height);
        let mut bitmap = vec![0; (width*height).div_ceil(8) as usize];
        for y in 0..height {
            for x in 0..width {
                for layer in 0..4 {
                    let cur_tile = Self::get_map_layer_tile(cur, layer, x, y);
                    let other_tile = Self::get_map_layer_tile(other, layer, x, y);
                    if cur_tile != other_tile {
                        let bit_index = (y*width + x) as usize;
                        bitmap[bit_index / 8] |= 1 << (bit_index % 8);
                    }
                }
            }
        }

        MapTilesDiff {
            width,
            height,
            bitmap,
        }
    }

    fn get_map_layer_tile(map_data: &MapData, layer: u8, x: u32, y: u32) -> Option<u8> {
        if x >= map_data.width || y >= map_data.height {
            None
        } else {
            let tile_index = (y*map_data.width + x) as usize;
            match layer {
                0 => { map_data.fx_tiles.get(tile_index).copied() }
                1 => { map_data.bb_tiles.get(tile_index).copied() }
                2 => { map_data.bg_tiles.get(tile_index).copied() }
                3 => { map_data.fg_tiles.get(tile_index).copied() }
                _ => { None }
            }
        }
    }
}

pub struct MapDiff {
    pub cur_id: DataAssetId,
    pub other_id: DataAssetId,
    pub tiles: MapTilesDiff,
}

impl MapDiff {
    pub fn compare(cur: &MapData, other: &MapData) -> Option<Self> {
        let cur_hash = calc_asset_data_hash(cur);
        let other_hash = calc_asset_data_hash(other);
        if cur_hash != other_hash {
            Some(MapDiff {
                cur_id: cur.asset.id,
                other_id: other.asset.id,
                tiles: MapTilesDiff::new(cur, other),
            })
        } else {
            None
        }
    }
}
