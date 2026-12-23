use crate::misc::{
    STATIC_IMAGES,
};
use crate::data_store::{
    DataAssetList,
    DataAssetIdCollection,
    Tileset,
    MapData,
    Room,
    RoomParallax,
    RoomTrigger,
    RoomTriggerType,
    RoomEntityDirection,
    RoomTriggerMapLayer,
    RoomTriggerAnimationLayer,
    RoomCutsceneActionType,
};
use crate::image::{
    TextureSlot,
    ImageCollection,
};

use super::{
    WindowContext,
    MapTileFixer,
};
use super::super::widgets::{
    TILE_SIZE,
    FULL_UV,
};
use super::super::super::widgets::{
    TreeViewItemTrait,
};

impl MapTileFixer for Room {
    fn get_tile_planes_mut(&mut self) -> Vec<&mut [u8]> {
        vec![ &mut self.parallax.tiles ]
    }
}

#[derive(Clone, Copy)]
pub struct RoomSize {
    pub width: u32,
    pub height: u32,
}

impl RoomSize {
    pub const ZERO: Self = RoomSize { width: 0, height: 0 };

    pub fn new(width: u32, height: u32) -> Self {
        RoomSize {
            width,
            height,
        }
    }

    pub fn from_room(room: &Room, maps: &DataAssetList<MapData>) -> Self {
        room.maps.iter().fold(Self::ZERO, |max, room_map| {
            match maps.get(&room_map.map_id) {
                Some(map) => {
                    RoomSize::new(
                        max.width.max(room_map.x as u32 + map.width),
                        max.height.max(room_map.y as u32 + map.height),
                    )
                }
                None => { max }
            }
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RoomTriggerTypeSel {
    Unknown,
    WallButton,
    DetectorButton,
    SaveGame,
    SetFlag,
    SetEffect,
    DelayEffect,
    UnblockTiles,
    DisableTileAnimation,
    ChangeTiles,
    PlayOneShotAnimation,
    StartAnimation,
    UpdateAnimation,
    CancelAnimation,
    PlaySfx,
    StopSfx,
    PlayMod,
    UpdateMod,
    StopMod,
    GetUpgrade,
    GetCollectable,
    GetPickup,
    Door,
    PlayerSpawn,
    EnemySpawn,
    SetEnemyState,
    RemoveEnemy,
    PlayCutscene,
}

impl RoomTriggerTypeSel {
    pub fn items() -> impl Iterator<Item=Self> {
        [
            RoomTriggerTypeSel::Unknown,
            RoomTriggerTypeSel::Door,
            RoomTriggerTypeSel::SetEffect,
            RoomTriggerTypeSel::DelayEffect,
            RoomTriggerTypeSel::SetFlag,
            RoomTriggerTypeSel::PlayerSpawn,
            RoomTriggerTypeSel::EnemySpawn,
            RoomTriggerTypeSel::SetEnemyState,
            RoomTriggerTypeSel::RemoveEnemy,
            RoomTriggerTypeSel::WallButton,
            RoomTriggerTypeSel::DetectorButton,
            RoomTriggerTypeSel::UnblockTiles,
            RoomTriggerTypeSel::DisableTileAnimation,
            RoomTriggerTypeSel::ChangeTiles,
            RoomTriggerTypeSel::PlayOneShotAnimation,
            RoomTriggerTypeSel::StartAnimation,
            RoomTriggerTypeSel::UpdateAnimation,
            RoomTriggerTypeSel::CancelAnimation,
            RoomTriggerTypeSel::PlayCutscene,
            RoomTriggerTypeSel::PlaySfx,
            RoomTriggerTypeSel::StopSfx,
            RoomTriggerTypeSel::PlayMod,
            RoomTriggerTypeSel::UpdateMod,
            RoomTriggerTypeSel::StopMod,
            RoomTriggerTypeSel::GetUpgrade,
            RoomTriggerTypeSel::GetCollectable,
            RoomTriggerTypeSel::GetPickup,
            RoomTriggerTypeSel::SaveGame,
        ].into_iter()
    }

    pub fn from_trigger_type(trigger_type: &RoomTriggerType) -> Self {
        match trigger_type {
            RoomTriggerType::Unknown { .. } => { RoomTriggerTypeSel::Unknown }
            RoomTriggerType::Door { .. } => { RoomTriggerTypeSel::Door }
            RoomTriggerType::PlayerSpawn { .. } => { RoomTriggerTypeSel::PlayerSpawn }
            RoomTriggerType::EnemySpawn { .. } => { RoomTriggerTypeSel::EnemySpawn }
            RoomTriggerType::SetEnemyState {..} => { RoomTriggerTypeSel::SetEnemyState }
            RoomTriggerType::RemoveEnemy {..} => { RoomTriggerTypeSel::RemoveEnemy }
            RoomTriggerType::WallButton {..} => { RoomTriggerTypeSel::WallButton }
            RoomTriggerType::DetectorButton {..} => { RoomTriggerTypeSel::DetectorButton }
            RoomTriggerType::UnblockTiles {..} => { RoomTriggerTypeSel::UnblockTiles }
            RoomTriggerType::DisableTileAnimation {..} => { RoomTriggerTypeSel::DisableTileAnimation }
            RoomTriggerType::ChangeTiles {..} => { RoomTriggerTypeSel::ChangeTiles }
            RoomTriggerType::PlayOneShotAnimation {..} => { RoomTriggerTypeSel::PlayOneShotAnimation }
            RoomTriggerType::StartAnimation {..} => { RoomTriggerTypeSel::StartAnimation }
            RoomTriggerType::UpdateAnimation {..} => { RoomTriggerTypeSel::UpdateAnimation }
            RoomTriggerType::CancelAnimation {..} => { RoomTriggerTypeSel::CancelAnimation }
            RoomTriggerType::PlayCutscene {..} => { RoomTriggerTypeSel::PlayCutscene }
            RoomTriggerType::PlaySfx {..} => { RoomTriggerTypeSel::PlaySfx }
            RoomTriggerType::StopSfx {..} => { RoomTriggerTypeSel::StopSfx }
            RoomTriggerType::PlayMod {..} => { RoomTriggerTypeSel::PlayMod }
            RoomTriggerType::UpdateMod {..} => { RoomTriggerTypeSel::UpdateMod }
            RoomTriggerType::StopMod {..} => { RoomTriggerTypeSel::StopMod }
            RoomTriggerType::GetUpgrade {..} => { RoomTriggerTypeSel::GetUpgrade }
            RoomTriggerType::GetCollectable {..} => { RoomTriggerTypeSel::GetCollectable }
            RoomTriggerType::GetPickup {..} => { RoomTriggerTypeSel::GetPickup }
            RoomTriggerType::DelayEffect {..} => { RoomTriggerTypeSel::DelayEffect }
            RoomTriggerType::SetEffect {..} => { RoomTriggerTypeSel::SetEffect }
            RoomTriggerType::SetFlag {..} => { RoomTriggerTypeSel::SetFlag }
            RoomTriggerType::SaveGame {..} => { RoomTriggerTypeSel::SaveGame }
        }
    }

    pub fn convert_trigger_type(&self, trigger_type: &mut RoomTriggerType, asset_ids: &DataAssetIdCollection) -> bool {
        match self {
            RoomTriggerTypeSel::Unknown if ! matches!(
                trigger_type,
                RoomTriggerType::Unknown {..},
            ) => {
                *trigger_type = RoomTriggerType::Unknown {
                    data0: 0,
                    data1: 0,
                    data2: 0,
                    data3: 0,
                    data4: 0,
                    data5: 0,
                    data6: 0,
                    data7: 0,
                };
                true
            }
            RoomTriggerTypeSel::PlayerSpawn if ! matches!(
                trigger_type,
                RoomTriggerType::PlayerSpawn {..},
            ) => {
                *trigger_type = RoomTriggerType::PlayerSpawn {
                    direction: RoomEntityDirection::Right,
                };
                true
            }
            RoomTriggerTypeSel::EnemySpawn if ! matches!(
                trigger_type,
                RoomTriggerType::EnemySpawn {..},
            ) => {
                if let Some(enemy_id) = asset_ids.enemies.get_first() {
                    *trigger_type = RoomTriggerType::EnemySpawn {
                        enemy_num: 0,
                        enemy_id,
                        direction: RoomEntityDirection::Right,
                        effect_id_on_death: u16::MAX,
                        on_effect_id: u16::MAX,
                        req_flag_id: u16::MAX,
                        deny_flag_id: u16::MAX,
                    };
                    true
                } else {
                    false
                }
            }
            RoomTriggerTypeSel::SetEnemyState if ! matches!(
                trigger_type,
                RoomTriggerType::SetEnemyState {..},
            ) => {
                *trigger_type = RoomTriggerType::SetEnemyState {
                    enemy_num: 0,
                    direction: RoomEntityDirection::Right,
                    state: 0,
                    on_effect_id: u16::MAX,
                };
                true
            }
            RoomTriggerTypeSel::RemoveEnemy if ! matches!(
                trigger_type,
                RoomTriggerType::RemoveEnemy {..},
            ) => {
                *trigger_type = RoomTriggerType::RemoveEnemy {
                    enemy_num: 0,
                    on_effect_id: u16::MAX,
                };
                true
            }
            RoomTriggerTypeSel::Door if ! matches!(
                trigger_type,
                RoomTriggerType::Door {..},
            ) => {
                if let Some(room_id) = asset_ids.rooms.get_first() {
                    *trigger_type = RoomTriggerType::Door {
                        dest_room_id: room_id,
                        dest_trigger_id: 0,
                        req_flag_id: u16::MAX,
                        deny_flag_id: u16::MAX,
                    };
                    true
                } else {
                    false
                }
            }
            RoomTriggerTypeSel::WallButton if ! matches!(
                trigger_type,
                RoomTriggerType::WallButton {..},
            ) => {
                *trigger_type = RoomTriggerType::WallButton {
                    width: 16,
                    height: 16,
                    interact_prompt_id: u16::MAX,
                    deny_prompt_id: u16::MAX,
                    set_effect_id: u16::MAX,
                    req_effect_id: u16::MAX,
                    req_flag_id: u16::MAX,
                    deny_flag_id: u16::MAX,
                };
                true
            }
            RoomTriggerTypeSel::DetectorButton if ! matches!(
                trigger_type,
                RoomTriggerType::DetectorButton {..},
            ) => {
                *trigger_type = RoomTriggerType::DetectorButton {
                    width: 16,
                    height: 16,
                    set_effect_id: u16::MAX,
                    req_effect_id: u16::MAX,
                    req_flag_id: u16::MAX,
                    deny_flag_id: u16::MAX,
                };
                true
            }
            RoomTriggerTypeSel::UnblockTiles if ! matches!(
                trigger_type,
                RoomTriggerType::UnblockTiles {..},
            ) => {
                *trigger_type = RoomTriggerType::UnblockTiles {
                    width: 64,
                    height: 64,
                    on_effect_id: u16::MAX,
                };
                true
            }
            RoomTriggerTypeSel::DisableTileAnimation if ! matches!(
                trigger_type,
                RoomTriggerType::DisableTileAnimation {..},
            ) => {
                *trigger_type = RoomTriggerType::DisableTileAnimation {
                    width: 64,
                    height: 64,
                    on_effect_id: u16::MAX,
                };
                true
            }
            RoomTriggerTypeSel::ChangeTiles if ! matches!(
                trigger_type,
                RoomTriggerType::ChangeTiles {..},
            ) => {
                *trigger_type = RoomTriggerType::ChangeTiles {
                    map_index: 0,
                    tile_change_index: 0,
                    map_layer: RoomTriggerMapLayer::Background2,
                    on_effect_id: u16::MAX,
                };
                true
            }
            RoomTriggerTypeSel::PlayOneShotAnimation if ! matches!(
                trigger_type,
                RoomTriggerType::PlayOneShotAnimation {..},
            ) => {
                if let Some(anim_id) = asset_ids.animations.get_first() {
                    *trigger_type = RoomTriggerType::PlayOneShotAnimation {
                        anim_id,
                        anim_num: 0,
                        direction: RoomEntityDirection::Right,
                        layer: RoomTriggerAnimationLayer::Foreground,
                        on_effect_id: u16::MAX,
                        set_effect_id: u16::MAX,
                    };
                    true
                } else {
                    false
                }
            }
            RoomTriggerTypeSel::StartAnimation if ! matches!(
                trigger_type,
                RoomTriggerType::StartAnimation {..},
            ) => {
                if let Some(anim_id) = asset_ids.animations.get_first() {
                    *trigger_type = RoomTriggerType::StartAnimation {
                        anim_id,
                        anim_num: 0,
                        direction: RoomEntityDirection::Right,
                        layer: RoomTriggerAnimationLayer::Foreground,
                        loop_index: 0,
                        loop_frame: 0,
                        pause: false,
                        on_effect_id: u16::MAX,
                    };
                    true
                } else {
                    false
                }
            }
            RoomTriggerTypeSel::UpdateAnimation if ! matches!(
                trigger_type,
                RoomTriggerType::UpdateAnimation {..},
            ) => {
                *trigger_type = RoomTriggerType::UpdateAnimation {
                    anim_num: 0,
                    direction: RoomEntityDirection::Right,
                    layer: RoomTriggerAnimationLayer::Foreground,
                    loop_index: 0,
                    loop_frame: 0,
                    pause: false,
                    hide: false,
                    on_effect_id: u16::MAX,
                };
                true
            }
            RoomTriggerTypeSel::CancelAnimation if ! matches!(
                trigger_type,
                RoomTriggerType::CancelAnimation {..},
            ) => {
                *trigger_type = RoomTriggerType::CancelAnimation {
                    anim_num: 0,
                    on_effect_id: u16::MAX,
                };
                true
            }
            RoomTriggerTypeSel::PlayCutscene if ! matches!(
                trigger_type,
                RoomTriggerType::PlayCutscene {..},
            ) => {
                *trigger_type = RoomTriggerType::PlayCutscene {
                    cutscene_index: 0,
                    on_effect_id: u16::MAX,
                    req_flag_id: u16::MAX,
                    deny_flag_id: u16::MAX,
                };
                true
            }
            RoomTriggerTypeSel::PlaySfx if ! matches!(
                trigger_type,
                RoomTriggerType::PlaySfx {..},
            ) => {
                if let Some(sfx_id) = asset_ids.sfxs.get_first() {
                    *trigger_type = RoomTriggerType::PlaySfx {
                        sfx_id,
                        sound_id: 0,
                        volume: 0x100,
                        pitch_shift: 1<<12,
                        play_loop: false,
                        on_effect_id: u16::MAX,
                    };
                    true
                } else {
                    false
                }
            }
            RoomTriggerTypeSel::StopSfx if ! matches!(
                trigger_type,
                RoomTriggerType::StopSfx {..},
            ) => {
                *trigger_type = RoomTriggerType::StopSfx {
                    sound_id: 0,
                    on_effect_id: u16::MAX,
                };
                true
            }
            RoomTriggerTypeSel::PlayMod if ! matches!(
                trigger_type,
                RoomTriggerType::PlayMod {..},
            ) => {
                if let Some(mod_data_id) = asset_ids.mods.get_first() {
                    *trigger_type = RoomTriggerType::PlayMod {
                        mod_data_id,
                        volume: 0x100,
                        play_loop: true,
                        suspend_on_pause: false,
                        on_effect_id: u16::MAX,
                    };
                    true
                } else {
                    false
                }
            }
            RoomTriggerTypeSel::UpdateMod if ! matches!(
                trigger_type,
                RoomTriggerType::UpdateMod {..},
            ) => {
                *trigger_type = RoomTriggerType::UpdateMod {
                    volume: 1<<8,
                    pause: true,
                    play_loop: true,
                    suspend_on_pause: false,
                    on_effect_id: u16::MAX,
                };
                true
            }
            RoomTriggerTypeSel::StopMod if ! matches!(
                trigger_type,
                RoomTriggerType::StopMod {..},
            ) => {
                *trigger_type = RoomTriggerType::StopMod {
                    on_effect_id: u16::MAX,
                };
                true
            }
            RoomTriggerTypeSel::GetUpgrade if ! matches!(
                trigger_type,
                RoomTriggerType::GetUpgrade {..},
            ) => {
                *trigger_type = RoomTriggerType::GetUpgrade {
                    get_upgrade_id: u16::MAX,
                    set_effect_id: u16::MAX,
                    req_effect_id: u16::MAX,
                    req_flag_id: u16::MAX,
                    deny_flag_id: u16::MAX,
                };
                true
            }
            RoomTriggerTypeSel::GetCollectable if ! matches!(
                trigger_type,
                RoomTriggerType::GetCollectable {..},
            ) => {
                *trigger_type = RoomTriggerType::GetCollectable {
                    get_collectable_id: u16::MAX,
                    interact_prompt_id: u16::MAX,
                    set_effect_id: u16::MAX,
                    req_effect_id: u16::MAX,
                    req_flag_id: u16::MAX,
                    deny_flag_id: u16::MAX,
                };
                true
            }
            RoomTriggerTypeSel::GetPickup if ! matches!(
                trigger_type,
                RoomTriggerType::GetPickup {..},
            ) => {
                *trigger_type = RoomTriggerType::GetPickup {
                    get_pickup_id: u16::MAX,
                    respawn_delay: 0,
                    value: 0,
                    set_effect_id: u16::MAX,
                    req_effect_id: u16::MAX,
                    req_flag_id: u16::MAX,
                    deny_flag_id: u16::MAX,
                };
                true
            }
            RoomTriggerTypeSel::DelayEffect if ! matches!(
                trigger_type,
                RoomTriggerType::DelayEffect {..},
            ) => {
                *trigger_type = RoomTriggerType::DelayEffect {
                    set_effect_id: u16::MAX,
                    delay_frames: 60,
                    on_effect_id: u16::MAX,
                };
                true
            }
            RoomTriggerTypeSel::SetEffect if ! matches!(
                trigger_type,
                RoomTriggerType::SetEffect {..},
            ) => {
                *trigger_type = RoomTriggerType::SetEffect {
                    set_effect_id: u16::MAX,
                    on_effect_id: u16::MAX,
                    req_flag_id: u16::MAX,
                    deny_flag_id: u16::MAX,
                    req_upgrade_id: u16::MAX,
                    req_collectable_id: u16::MAX,
                };
                true
            }
            RoomTriggerTypeSel::SetFlag if ! matches!(
                trigger_type,
                RoomTriggerType::SetFlag {..},
            ) => {
                *trigger_type = RoomTriggerType::SetFlag {
                    set_flag_id: u16::MAX,
                    on_effect_id: u16::MAX,
                };
                true
            }
            RoomTriggerTypeSel::SaveGame if ! matches!(
                trigger_type,
                RoomTriggerType::SaveGame {..},
            ) => {
                *trigger_type = RoomTriggerType::SaveGame {
                    on_effect_id: u16::MAX,
                };
                true
            }
            _ => { false }
        }
    }

    pub fn text(&self) -> &'static str {
        match self {
            RoomTriggerTypeSel::Unknown => { "any" }
            RoomTriggerTypeSel::Door => { "door" }
            RoomTriggerTypeSel::DelayEffect => { "delay effect" }
            RoomTriggerTypeSel::SetEffect => { "set effect" }
            RoomTriggerTypeSel::SetFlag => { "set flag" }
            RoomTriggerTypeSel::PlayerSpawn => { "player spawn" }
            RoomTriggerTypeSel::EnemySpawn => { "enemy spawn" }
            RoomTriggerTypeSel::SetEnemyState => { "set enemy state" }
            RoomTriggerTypeSel::RemoveEnemy => { "remove enemy" }
            RoomTriggerTypeSel::WallButton => { "wall button" }
            RoomTriggerTypeSel::DetectorButton => { "detector button" }
            RoomTriggerTypeSel::UnblockTiles => { "unblock tiles" }
            RoomTriggerTypeSel::DisableTileAnimation => { "disable tile animation" }
            RoomTriggerTypeSel::ChangeTiles => { "change tiles" }
            RoomTriggerTypeSel::PlayOneShotAnimation => { "play one-shot animation" }
            RoomTriggerTypeSel::StartAnimation => { "start animation" }
            RoomTriggerTypeSel::UpdateAnimation => { "update animation" }
            RoomTriggerTypeSel::CancelAnimation => { "cancel animation" }
            RoomTriggerTypeSel::PlayCutscene => { "play cutscene" }
            RoomTriggerTypeSel::PlaySfx => { "play sfx" }
            RoomTriggerTypeSel::StopSfx => { "stop sfx" }
            RoomTriggerTypeSel::PlayMod => { "play mod" }
            RoomTriggerTypeSel::UpdateMod => { "update mod" }
            RoomTriggerTypeSel::StopMod => { "stop mod" }
            RoomTriggerTypeSel::GetUpgrade => { "upgrade" }
            RoomTriggerTypeSel::GetCollectable => { "collectable" }
            RoomTriggerTypeSel::GetPickup => { "pickup" }
            RoomTriggerTypeSel::SaveGame => { "save game" }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RoomCutsceneActionTypeSel {
    Unknown,
    WaitFrames,
    WaitPlayerAnimationEnd,
    SetDarkness,
    MoveDarkness,
    ResizeDarkness,
    SetPlayerState,
    ActivateEffect,
    SetHudEnabled,
}

impl RoomCutsceneActionTypeSel {
    pub fn items() -> impl Iterator<Item=Self> {
        [
            RoomCutsceneActionTypeSel::Unknown,
            RoomCutsceneActionTypeSel::WaitFrames,
            RoomCutsceneActionTypeSel::WaitPlayerAnimationEnd,
            RoomCutsceneActionTypeSel::SetDarkness,
            RoomCutsceneActionTypeSel::MoveDarkness,
            RoomCutsceneActionTypeSel::ResizeDarkness,
            RoomCutsceneActionTypeSel::SetPlayerState,
            RoomCutsceneActionTypeSel::ActivateEffect,
            RoomCutsceneActionTypeSel::SetHudEnabled,
        ].into_iter()
    }

    pub fn from_action_type(action_type: &RoomCutsceneActionType) -> Self {
        match action_type {
            RoomCutsceneActionType::Unknown { .. } => { RoomCutsceneActionTypeSel::Unknown }
            RoomCutsceneActionType::WaitFrames { .. } => { RoomCutsceneActionTypeSel::WaitFrames }
            RoomCutsceneActionType::WaitPlayerAnimationEnd { .. } => { RoomCutsceneActionTypeSel::WaitPlayerAnimationEnd }
            RoomCutsceneActionType::SetDarkness { .. } => { RoomCutsceneActionTypeSel::SetDarkness }
            RoomCutsceneActionType::MoveDarkness { .. } => { RoomCutsceneActionTypeSel::MoveDarkness }
            RoomCutsceneActionType::ResizeDarkness { .. } => { RoomCutsceneActionTypeSel::ResizeDarkness }
            RoomCutsceneActionType::SetPlayerState { .. } => { RoomCutsceneActionTypeSel::SetPlayerState }
            RoomCutsceneActionType::ActivateEffect { .. } => { RoomCutsceneActionTypeSel::ActivateEffect }
            RoomCutsceneActionType::SetHudEnabled { .. } => { RoomCutsceneActionTypeSel::SetHudEnabled }
        }
    }

    pub fn convert_action_type(
        &self,
        action_type: &mut RoomCutsceneActionType,
        _asset_ids: &DataAssetIdCollection
    ) -> bool {
        match self {
            RoomCutsceneActionTypeSel::Unknown if ! matches!(
                action_type,
                RoomCutsceneActionType::Unknown {..}
            ) => {
                *action_type = RoomCutsceneActionType::Unknown {
                    data0: 0,
                    data1: 0,
                    data2: 0,
                    data3: 0,
                    data4: 0,
                    data5: 0,
                };
                true
            }
            RoomCutsceneActionTypeSel::WaitFrames if ! matches!(
                action_type,
                RoomCutsceneActionType::WaitFrames {..}
            ) => {
                *action_type = RoomCutsceneActionType::WaitFrames {
                    num_frames: 1,
                };
                true
            }
            RoomCutsceneActionTypeSel::WaitPlayerAnimationEnd if ! matches!(
                action_type,
                RoomCutsceneActionType::WaitPlayerAnimationEnd {..}
            ) => {
                *action_type = RoomCutsceneActionType::WaitPlayerAnimationEnd {};
                true
            }
            RoomCutsceneActionTypeSel::SetDarkness if ! matches!(
                action_type,
                RoomCutsceneActionType::SetDarkness {..}
            ) => {
                *action_type = RoomCutsceneActionType::SetDarkness {
                    enemy_num: u16::MAX,
                    radius: 30,
                    fall_off: 0,
                    off_x: 0,
                    off_y: 0,
                };
                true
            }
            RoomCutsceneActionTypeSel::MoveDarkness if ! matches!(
                action_type,
                RoomCutsceneActionType::MoveDarkness {..}
            ) => {
                *action_type = RoomCutsceneActionType::MoveDarkness {
                    off_x: 0,
                    off_y: 0,
                    speed: 256,
                };
                true
            }
            RoomCutsceneActionTypeSel::ResizeDarkness if ! matches!(
                action_type,
                RoomCutsceneActionType::ResizeDarkness {..}
            ) => {
                *action_type = RoomCutsceneActionType::ResizeDarkness {
                    radius: 30,
                    speed: 256,
                };
                true
            }
            RoomCutsceneActionTypeSel::SetPlayerState if ! matches!(
                action_type,
                RoomCutsceneActionType::SetPlayerState {..}
            ) => {
                *action_type = RoomCutsceneActionType::SetPlayerState {
                    state: 0,
                    stop_movement: true,
                };
                true
            }
            RoomCutsceneActionTypeSel::ActivateEffect if ! matches!(
                action_type,
                RoomCutsceneActionType::ActivateEffect {..}
            ) => {
                *action_type = RoomCutsceneActionType::ActivateEffect {
                    set_effect_id: u16::MAX,
                };
                true
            }
            RoomCutsceneActionTypeSel::SetHudEnabled if ! matches!(
                action_type,
                RoomCutsceneActionType::SetHudEnabled {..}
            ) => {
                *action_type = RoomCutsceneActionType::SetHudEnabled {
                    enabled: 0,
                };
                true
            }
            _ => { false }
        }
    }

    pub fn text(&self) -> &'static str {
        match self {
            RoomCutsceneActionTypeSel::Unknown => { "any" }
            RoomCutsceneActionTypeSel::WaitFrames => { "wait" }
            RoomCutsceneActionTypeSel::WaitPlayerAnimationEnd => { "wait player anim" }
            RoomCutsceneActionTypeSel::SetDarkness => { "set darkness" }
            RoomCutsceneActionTypeSel::MoveDarkness => { "move darkness" }
            RoomCutsceneActionTypeSel::ResizeDarkness => { "resize darkness" }
            RoomCutsceneActionTypeSel::SetPlayerState => { "set player state" }
            RoomCutsceneActionTypeSel::ActivateEffect => { "activate effect" }
            RoomCutsceneActionTypeSel::SetHudEnabled => { "hud visibility" }
        }
    }
}

impl TreeViewItemTrait for RoomTrigger {
    fn name(&self) -> &str {
        &self.name_id
    }

    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let self_trigger_type = RoomTriggerTypeSel::from_trigger_type(&self.trigger_type);
        let other_trigger_type = RoomTriggerTypeSel::from_trigger_type(&other.trigger_type);
        let cmp = self_trigger_type.cmp(&other_trigger_type);
        if cmp == std::cmp::Ordering::Equal {
            Some(self.name_id.cmp(&other.name_id))
        } else {
            Some(cmp)
        }
    }
}

pub struct RoomParallaxUndoData {
    pub width: u32,
    pub height: u32,
    pub tiles: Vec<u8>,
}

impl RoomParallaxUndoData {
    pub fn from_parallax(para: &RoomParallax) -> Self {
        let num_tiles = (para.width * para.height) as usize;
        let mut tiles = Vec::with_capacity(num_tiles);
        for y in 0..para.height {
            for x in 0..para.width {
                let tile_index = (para.width * y + x) as usize;
                tiles.push(para.tiles[tile_index]);
            }
        }
        RoomParallaxUndoData {
            width: para.width,
            height: para.height,
            tiles,
        }
    }

    pub fn to_parallax(&self, para: &mut RoomParallax) -> bool {
        if self.width != para.width || self.height != para.height  {
            return false;
        }
        let width = para.width as usize;
        for y in 0..para.height as usize {
            let tile_index = width * y;
            para.tiles[tile_index..tile_index+width].copy_from_slice(&self.tiles[tile_index..tile_index+width]);
        }
        true
    }
}

#[derive(Clone)]
pub struct DrawRoomLayerInfo {
    pub zoom: f32,
    pub pos: egui::Pos2,
    pub screen_rect: egui::Rect,
}

pub struct DrawRoomLayerData<'a> {
    pub tileset: &'a Tileset,
    pub slot: TextureSlot,
    pub width: u32,
    pub height: u32,
    pub stride: u32,
    pub tiles: &'a [u8],
}

pub fn draw_room_layer<'a>(
    ui: &mut egui::Ui,
    wc: &mut WindowContext,
    info: &DrawRoomLayerInfo,
    layer: &DrawRoomLayerData<'a>,
    layer_tint: Option<egui::Color32>
) {
    for y in 0..layer.height {
        for x in 0..layer.width {
            let tile = layer.tiles[(y * layer.stride + x) as usize];
            if tile == MapData::NO_TILE { continue; }
            let (uv, texture) = if tile as u32 >= layer.tileset.num_tiles {
                (FULL_UV, STATIC_IMAGES.bad_tile().texture(wc.tex_man, wc.egui.ctx, TextureSlot::Transparent))
            } else {
                (layer.tileset.get_item_uv(tile as u32), layer.tileset.texture(wc.tex_man, wc.egui.ctx, layer.slot))
            };
            let tile_rect = egui::Rect::from_min_max(
                info.pos + info.zoom * TILE_SIZE * egui::Vec2::new(x as f32, y as f32),
                info.pos + info.zoom * TILE_SIZE * egui::Vec2::new((x+1) as f32, (y+1) as f32)
            );
            if tile_rect.intersects(info.screen_rect) {
                let image = egui::Image::from_texture((texture.id(), egui::Vec2::splat(TILE_SIZE))).uv(uv);
                match layer_tint {
                    Some(tint) => { image.tint(tint).paint_at(ui, tile_rect) }
                    None => { image.paint_at(ui, tile_rect) }
                }
            }
        }
    }
}
