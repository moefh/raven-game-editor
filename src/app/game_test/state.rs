use std::collections::{
    BTreeSet,
    BTreeMap,
};

use crate::data_store::{
    DataStore,
    DataAssetId,
    RoomMap,
    RoomTriggerType,
    RoomTriggerMapLayer,
    RoomEntityDirection,
    RoomTriggerAnimationLayer,
    MapData,
    Tileset,
};

use super::{
    GameAssets,
    Enemy,
};
use super::super::editors::{
    RoomSize,
    MapLayer,
    DrawMapLayerData,
};

pub struct GameTimer {
    pub set_effect_id: u16,
    pub frames_left: u16,
}

pub enum GameAction {
    DamagePlayer {
        damage: u16,
    },
    ActivateEffect {
        effect_id: u16,
    },
    ActivateEffectForCutscene {
        effect_id: u16,
        aborting: bool,
    },
    PlayCutscene {
        cutscene_index: u16,
    },
    PlayOneShotAnimation {
        x: i32,
        y: i32,
        anim_id: DataAssetId,
        anim_num: u16,
        direction: RoomEntityDirection,
        layer: RoomTriggerAnimationLayer,
        set_effect_id: u16,
    },
    StartAnimation {
        x: i32,
        y: i32,
        anim_id: DataAssetId,
        anim_num: u16,
        direction: RoomEntityDirection,
        layer: RoomTriggerAnimationLayer,
        loop_index: u8,
        loop_frame: u8,
        pause: bool,
    },
    UpdateAnimation {
        anim_num: u16,
        direction: RoomEntityDirection,
        layer: RoomTriggerAnimationLayer,
        loop_index: u8,
        loop_frame: u8,
        pause: bool,
        hide: bool,
    },
    CancelAnimation {
        anim_num: u16,
    },
    PlayMod {
        mod_data_id: DataAssetId,
        volume: u16,
        play_loop: bool,
        suspend_on_pause: bool,
    },
    UpdateMod {
        volume: u16,
        pause: bool,
        play_loop: bool,
        suspend_on_pause: bool,
    },
    StopMod,
    PlaySfx {
        sfx_id: DataAssetId,
        volume: u16,
        pitch_shift: u16,
    },
    StopSfx,
}

pub struct GameRoomState {
    pub width: u32,
    pub height: u32,
    pub fx: Vec<u8>,
    pub bb: Vec<u8>,
    pub bg: Vec<u8>,
    pub fg: Vec<u8>,
}

impl GameRoomState {
    fn new() -> Self {
        GameRoomState {
            width: 0,
            height: 0,
            fx: Vec::new(),
            bb: Vec::new(),
            bg: Vec::new(),
            fg: Vec::new(),
        }
    }

    pub fn load_state_room(&mut self, game_assets: &GameAssets) {
        let room_size = RoomSize::from_room(game_assets.room, &game_assets.store.assets.maps);
        let layer_len = (room_size.width * room_size.height) as usize;
        self.width = room_size.width;
        self.height = room_size.height;
        self.fx.clear();
        self.bb.clear();
        self.bg.clear();
        self.fg.clear();
        self.fx.resize(layer_len, 0xff);
        self.bb.resize(layer_len, 0xff);
        self.bg.resize(layer_len, 0xff);
        self.fg.resize(layer_len, 0xff);
        for room_map in &game_assets.room.maps {
            if let Some(map) = game_assets.store.assets.maps.get(&room_map.map_id) {
                for y in 0..map.height {
                    let dest_start = ((y + room_map.y as u32) * room_size.width + room_map.x as u32) as usize;
                    let dest_end = dest_start + map.width as usize;
                    let src_start = (y * map.width) as usize;
                    let src_end = src_start + map.width as usize;
                    self.fx[dest_start..dest_end].copy_from_slice(&map.fx_tiles[src_start..src_end]);
                    self.bg[dest_start..dest_end].copy_from_slice(&map.bg_tiles[src_start..src_end]);
                    self.fg[dest_start..dest_end].copy_from_slice(&map.fg_tiles[src_start..src_end]);
                    if map.has_bb {
                        self.bb[dest_start..dest_end].copy_from_slice(&map.bb_tiles[src_start..src_end]);
                    }
                }
            }
        }
    }

    pub fn get_draw_layer_data<'a>(
        &'a self,
        room_map: &RoomMap,
        map_data: &MapData,
        layer: MapLayer,
        store: &'a DataStore
    ) -> Option<DrawMapLayerData<'a>> {
        let tileset = store.assets.tilesets.get(&map_data.tileset_id)?;
        let (tile_anim, anim_tileset) = if
            let Some(tile_anim) = map_data.tile_anim_id.as_ref().and_then(|tile_anim_id| store.assets.tile_anims.get(tile_anim_id)) &&
            let Some(anim_tileset) = store.assets.tilesets.get(&tile_anim.anim_tileset_id) {
                (Some(tile_anim), Some(anim_tileset))
            } else {
                (None, None)
            };

        let start = (room_map.y as u32 * self.width + room_map.x as u32) as usize;
        let (width, height, tiles) = match layer {
            MapLayer::Foreground => {
                (map_data.width, map_data.height, &self.fg[start..])
            }
            MapLayer::Background => {
                (map_data.width, map_data.height, &self.bg[start..])
            }
            MapLayer::Background2 => {
                (map_data.width, map_data.height, &self.bb[start..])
            }
            _ => { return None; }
        };

        Some(DrawMapLayerData {
            tileset,
            anim_tileset,
            tile_anim,
            layer,
            width,
            height,
            stride: self.width,
            tiles,
            fx_width: map_data.width,
            fx_height: map_data.height,
            fx_stride: self.width,
            fx_tiles: &self.fx[start..],
        })
    }
}

pub struct GameState {
    pub room_x: i32,
    pub room_y: i32,
    pub room: GameRoomState,
    pub hud_disabled: bool,
    pub mod_data_id: Option<DataAssetId>,
    pub mod_volume: u16,
    pub mod_suspend_on_pause: bool,
    pub activated_effect_ids: BTreeSet<u16>,
    pub acquired_upgrade_ids: BTreeSet<u16>,
    pub acquired_collectable_ids: BTreeSet<u16>,
    pub acquired_flag_ids: BTreeSet<u16>,
    pub acquired_pickups: BTreeMap<u16,u16>,   // trigger_id -> respawn_delay
    pub actions: Vec<GameAction>,
    pub timers: Vec<GameTimer>,
}

impl GameState {
    pub fn new() -> Self {
        GameState {
            room_x: 0,
            room_y: 0,
            hud_disabled: false,
            mod_data_id: None,
            mod_volume: 0,
            mod_suspend_on_pause: false,
            activated_effect_ids: BTreeSet::new(),
            acquired_upgrade_ids: BTreeSet::new(),
            acquired_collectable_ids: BTreeSet::new(),
            acquired_flag_ids: BTreeSet::new(),
            acquired_pickups: BTreeMap::new(),
            actions: Vec::new(),
            timers: Vec::new(),
            room: GameRoomState::new(),
        }
    }

    pub fn reset(&mut self) {
        self.hud_disabled = false;
        self.mod_data_id = None;
        self.activated_effect_ids.clear();
        self.acquired_upgrade_ids.clear();
        self.acquired_collectable_ids.clear();
        self.acquired_flag_ids.clear();
        self.acquired_pickups.clear();
        self.actions.clear();
        self.timers.clear();
    }

    pub fn clear(&mut self) {
        self.hud_disabled = false;
        self.activated_effect_ids.clear();
        self.acquired_pickups.clear();
        self.actions.clear();
        self.timers.clear();
    }

    pub fn is_upgrade_set(&self, upgrade_id: u16) -> bool {
        self.acquired_upgrade_ids.contains(&upgrade_id)
    }

    pub fn is_collectable_set(&self, collectable_id: u16) -> bool {
        self.acquired_collectable_ids.contains(&collectable_id)
    }

    pub fn is_effect_activated(&self, effect_id: u16) -> bool {
        self.activated_effect_ids.contains(&effect_id)
    }

    pub fn meets_flag_reqs(&self, req_flag_id: u16, deny_flag_id: u16) -> bool {
        (req_flag_id == u16::MAX || self.acquired_flag_ids.contains(&req_flag_id)) &&
        (deny_flag_id == u16::MAX || ! self.acquired_flag_ids.contains(&deny_flag_id))
    }

    pub fn meets_effect_req(&self, req_effect_id: u16) -> bool {
        req_effect_id == u16::MAX || self.activated_effect_ids.contains(&req_effect_id)
    }

    pub fn meets_upgrade_req(&self, req_upgrade_id: u16) -> bool {
        req_upgrade_id == u16::MAX || self.acquired_upgrade_ids.contains(&req_upgrade_id)
    }

    pub fn meets_collectable_req(&self, req_collectable_id: u16) -> bool {
        req_collectable_id == u16::MAX || self.acquired_collectable_ids.contains(&req_collectable_id)
    }

    pub fn spawn_pickups(&mut self, game_assets: &GameAssets) {
        for trigger in &game_assets.room.triggers {
            if let RoomTriggerType::GetPickup { .. } = trigger.trigger_type {
                self.acquired_pickups.insert(trigger.trigger_id, 0);
            }
        }
    }

    pub fn get_upgrade(&mut self, upgrade_id: u16, _game_assets: &GameAssets) {
        self.acquired_upgrade_ids.insert(upgrade_id);
    }

    pub fn get_collectable(&mut self, collectable_id: u16, _game_assets: &GameAssets) {
        self.acquired_collectable_ids.insert(collectable_id);
    }

    pub fn is_pickup_available(&self, trigger_id: u16) -> bool {
        self.acquired_pickups.get(&trigger_id).copied().unwrap_or(u16::MAX) == 0
    }

    pub fn get_pickup(&mut self, trigger_id: u16, respawn: u16, _game_assets: &GameAssets) {
        self.acquired_pickups.insert(trigger_id, if respawn == 0 { u16::MAX } else { respawn });
    }

    pub fn set_flag(&mut self, flag_id: u16, _game_assets: &GameAssets) {
        self.acquired_flag_ids.insert(flag_id);
    }

    pub fn activate_effect(
        &mut self,
        effect_id: u16,
        game_assets: &GameAssets,
        enemies: &mut Vec<Enemy>,
        aborting_cutscene: bool,
    ) {
        if effect_id == u16::MAX { return; }

        self.activated_effect_ids.insert(effect_id);

        const TILE_SIZE: i32 = Tileset::TILE_SIZE as i32;
        let room_width = self.room.width as i32;
        let room_height = self.room.height as i32;

        for trigger in &game_assets.room.triggers {
            match trigger.trigger_type {
                RoomTriggerType::UnblockTiles {
                    width,
                    height,
                    on_effect_id,
                } if on_effect_id == effect_id => {
                    let x_start = (trigger.x as i32 / TILE_SIZE).clamp(0, room_width);
                    let x_end = ((trigger.x as i32 + width as i32 - 1) / TILE_SIZE).clamp(0, room_width);
                    let y_start = (trigger.y as i32 / TILE_SIZE).clamp(0, room_height);
                    let y_end = ((trigger.y as i32 + height as i32 - 1) / TILE_SIZE).clamp(0, room_height);

                    for y in y_start ..= y_end {
                        for x in x_start ..= x_end {
                            self.room.fx[(y*room_width + x) as usize] |= 0x0f;
                        }
                    }
                }

                RoomTriggerType::ChangeTiles {
                    map_index,
                    tile_change_index,
                    map_layer,
                    on_effect_id,
                } if on_effect_id == effect_id => {
                    if let Some(change) = game_assets.room.maps.get(map_index as usize)
                        .and_then(|room_map| game_assets.store.assets.maps.get(&room_map.map_id))
                        .and_then(|map_data| map_data.tile_changes.get(tile_change_index as usize)) {
                            let x_start = trigger.x as i32 / TILE_SIZE;
                            let y_start = trigger.y as i32 / TILE_SIZE;
                            for cy in 0..change.height {
                                for cx in 0..change.width {
                                    if let Some(tile) = change.tiles[(cy * change.width + cx) as usize] {
                                        let x = cx as i32 + x_start;
                                        let y = cy as i32 + y_start;
                                        if x >= 0 && y >= 0 && x < room_width && y < room_height {
                                            let index = (y * room_width + x) as usize;
                                            match map_layer {
                                                RoomTriggerMapLayer::Background2 => { self.room.bb[index] = tile; }
                                                RoomTriggerMapLayer::Background => { self.room.bg[index] = tile; }
                                                RoomTriggerMapLayer::Foreground => { self.room.fg[index] = tile; }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                }

                RoomTriggerType::DisableTileAnimation {
                    width,
                    height,
                    on_effect_id,
                } if on_effect_id == effect_id => {
                    let x_start = (trigger.x as i32 / TILE_SIZE).clamp(0, room_width);
                    let x_end = ((trigger.x as i32 + width as i32 - 1) / TILE_SIZE).clamp(0, room_width);
                    let y_start = (trigger.y as i32 / TILE_SIZE).clamp(0, room_height);
                    let y_end = ((trigger.y as i32 + height as i32 - 1) / TILE_SIZE).clamp(0, room_height);

                    for y in y_start ..= y_end {
                        for x in x_start ..= x_end {
                            self.room.fx[(y*room_width + x) as usize] |= 0xf0;
                        }
                    }
                }

                RoomTriggerType::EnemySpawn {
                    enemy_id,
                    enemy_num,
                    direction,
                    effect_id_on_death,
                    on_effect_id,
                    req_flag_id,
                    deny_flag_id,
                } if on_effect_id == effect_id => {
                    if self.meets_flag_reqs(req_flag_id, deny_flag_id) {
                        let pos = (trigger.x, trigger.y);
                        if let Some(enemy) = Enemy::new(
                            enemy_num,
                            pos,
                            enemy_id,
                            direction,
                            effect_id_on_death,
                            game_assets,
                        ) {
                            enemies.push(enemy);
                        }
                    }
                }

                RoomTriggerType::SetEnemyState {
                    enemy_num,
                    direction,
                    state,
                    on_effect_id,
                } if on_effect_id == effect_id => {
                    for enemy in enemies.iter_mut() {
                        if enemy.enemy_num == enemy_num {
                            enemy.set_effect_state(direction, state, self, game_assets);
                        }
                    }
                }

                RoomTriggerType::RemoveEnemy {
                    enemy_num,
                    on_effect_id,
                } if on_effect_id == effect_id => {
                    enemies.retain(|e| e.enemy_num != enemy_num);
                }

                RoomTriggerType::PlayCutscene {
                    cutscene_index,
                    on_effect_id,
                    req_flag_id,
                    deny_flag_id,
                } if on_effect_id == effect_id => {
                    if ! aborting_cutscene && self.meets_flag_reqs(req_flag_id, deny_flag_id) {
                        self.actions.push(GameAction::PlayCutscene { cutscene_index });
                    }
                }

                RoomTriggerType::PlayOneShotAnimation {
                    anim_id,
                    anim_num,
                    direction,
                    layer,
                    on_effect_id,
                    set_effect_id,
                } if on_effect_id == effect_id => {
                    if ! aborting_cutscene {
                        self.actions.push(GameAction::PlayOneShotAnimation {
                            x: trigger.x as i32,
                            y: trigger.y as i32,
                            anim_id,
                            anim_num,
                            direction,
                            layer,
                            set_effect_id,
                        });
                    }
                }

                RoomTriggerType::StartAnimation {
                    anim_id,
                    anim_num,
                    direction,
                    layer,
                    loop_index,
                    loop_frame,
                    pause,
                    on_effect_id,
                } if on_effect_id == effect_id => {
                    self.actions.push(GameAction::StartAnimation {
                        x: trigger.x as i32,
                        y: trigger.y as i32,
                        anim_id,
                        anim_num,
                        direction,
                        layer,
                        loop_index,
                        loop_frame,
                        pause,
                    });
                }

                RoomTriggerType::UpdateAnimation {
                    anim_num,
                    direction,
                    layer,
                    loop_index,
                    loop_frame,
                    pause,
                    hide,
                    on_effect_id,
                } if on_effect_id == effect_id => {
                    self.actions.push(GameAction::UpdateAnimation {
                        anim_num,
                        direction,
                        layer,
                        loop_index,
                        loop_frame,
                        pause,
                        hide,
                    });
                }

                RoomTriggerType::CancelAnimation {
                    anim_num,
                    on_effect_id,
                } if on_effect_id == effect_id => {
                    self.actions.push(GameAction::CancelAnimation {
                        anim_num,
                    });
                }

                RoomTriggerType::PlayMod {
                    mod_data_id,
                    volume,
                    play_loop,
                    suspend_on_pause,
                    on_effect_id,
                } if on_effect_id == effect_id => {
                    self.actions.push(GameAction::PlayMod {
                        mod_data_id,
                        volume,
                        play_loop,
                        suspend_on_pause,
                    });
                }

                RoomTriggerType::UpdateMod {
                    volume,
                    pause,
                    play_loop,
                    suspend_on_pause,
                    on_effect_id,
                } if on_effect_id == effect_id => {
                    self.actions.push(GameAction::UpdateMod {
                        volume,
                        pause,
                        play_loop,
                        suspend_on_pause,
                    });
                }

                RoomTriggerType::StopMod {
                    on_effect_id,
                } if on_effect_id == effect_id => {
                    self.actions.push(GameAction::StopMod);
                }

                RoomTriggerType::PlaySfx {
                    sfx_id,
                    volume,
                    pitch_shift,
                    on_effect_id,
                    ..
                } if on_effect_id == effect_id => {
                    if ! aborting_cutscene {
                        self.actions.push(GameAction::PlaySfx {
                            sfx_id,
                            volume,
                            pitch_shift,
                        });
                    }
                }

                RoomTriggerType::StopSfx {
                    on_effect_id,
                    ..
                } if on_effect_id == effect_id => {
                    self.actions.push(GameAction::StopSfx);
                }

                RoomTriggerType::SetFlag {
                    set_flag_id,
                    on_effect_id,
                } if on_effect_id == effect_id && set_flag_id != u16::MAX => {
                    self.set_flag(set_flag_id, game_assets);
                }

                RoomTriggerType::DelayEffect {
                    set_effect_id,
                    delay_frames,
                    on_effect_id,
                } if on_effect_id == effect_id && set_effect_id != u16::MAX => {
                    self.timers.push(GameTimer { set_effect_id, frames_left: delay_frames });
                }

                RoomTriggerType::SetEffect {
                    set_effect_id,
                    on_effect_id,
                    req_flag_id,
                    deny_flag_id,
                    req_upgrade_id,
                    req_collectable_id,
                } if on_effect_id == effect_id && set_effect_id != u16::MAX => {
                    let flags_ok = self.meets_flag_reqs(req_flag_id, deny_flag_id) &&
                        self.meets_upgrade_req(req_upgrade_id) &&
                        self.meets_collectable_req(req_collectable_id);
                    if flags_ok {
                        self.activate_effect(set_effect_id, game_assets, enemies, aborting_cutscene);
                    }
                }

                _ => {}
            }
        }
    }
}
