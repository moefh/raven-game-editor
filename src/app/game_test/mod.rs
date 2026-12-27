mod state;
mod player;
mod bullet;
mod enemy;
mod animation;
mod effect_display;
mod darkness;
mod cutscene;
mod prompt;
mod hud;
mod util;
mod font;
pub mod controller;
pub mod collision;

use egui::{
    Vec2,
    Rect,
    Pos2,
};

use crate::data_store::{
    DataStore,
    DataAssetId,
    SpriteAnimation,
    SpriteAnimationLoop,
    Sprite,
    Room,
    RoomTrigger,
    RoomTriggerType,
    RoomTriggerAnimationLayer,
    Tileset,
    PlayerChar,
    Font,
};
use crate::image::{
    TextureSlot,
};
use crate::misc::mod_player::{
    ModPlayer,
};

use super::{
    get_font_by_name,
    WindowContext,
};
use super::editors::{
    get_animation_step,
    get_game_runner_step,
    draw_layer,
    draw_room_layer,
    RoomSize,
    MapLayer,
    DrawMapInfo,
    DrawRoomLayerInfo,
    DrawRoomLayerData,
};

use font::{*};
use animation::{*};
use controller::{*};
use collision::{*};
use state::{*};
use player::{
    Player,
    PlayerState,
};
use enemy::{
    Enemy,
};
use bullet::{
    Bullet,
};
use effect_display::{
    EffectDisplay,
};
use darkness::{
    DarknessState,
};
use cutscene::{
    CutsceneState,
};
use prompt::{
    draw_room_trigger_prompts,
};
use hud::{
    Hud,
};
use util::{*};

pub const EMPTY_ANIMATION_LOOP: SpriteAnimationLoop = SpriteAnimationLoop {
    name_id: String::new(),
    frame_indices: Vec::new(),
    dont_loop: false,
    frame_speed: 64,
};

#[derive(Clone, Copy, PartialEq)]
pub enum GameTestGamepadType {
    Nintendo,
    Keyboard,
    Playstation,
    XBox,
}

impl GameTestGamepadType {
    pub fn items() -> impl Iterator<Item=Self> {
        [
            Self::Keyboard,
            Self::Playstation,
            Self::Nintendo,
            Self::XBox,
        ].into_iter()
    }

    pub fn text(self) -> &'static str {
        match self {
            Self::Nintendo => { "nintendo" }
            Self::Keyboard => { "keyboard" }
            Self::Playstation => { "playstation" }
            Self::XBox => { "xbox" }
        }
    }

    fn get_sprite<'a>(self, player_char: &PlayerChar, store: &'a DataStore) -> Option<&'a Sprite> {
        let sprite_id = match self {
            Self::Nintendo => { player_char.msg_nintendo_gamepad_sprite_id }
            Self::Keyboard => { player_char.msg_keyboard_gamepad_sprite_id }
            Self::Playstation => { player_char.msg_psx_gamepad_sprite_id }
            Self::XBox => { player_char.msg_xbox_gamepad_sprite_id }
        };
        store.assets.sprites.get(&sprite_id)
    }
}

pub struct DrawInfo {
    room_pos: (i32, i32),
    pos: Pos2,
    zoom: f32,
}

#[allow(unused)]
pub struct GameAssets<'a> {
    pub store: &'a DataStore,
    pub room: &'a Room,
    pub hud_font: &'a Font,
    pub prompt_font: GameAssetFont<'a>,
    pub gamepad_sprite: &'a Sprite,
    pub player_char: &'a PlayerChar,
    pub char_anim: &'a SpriteAnimation,
    pub char_sprite: &'a Sprite,
}

impl<'a> GameAssets<'a> {
    pub fn load(
        room_id: DataAssetId,
        suit_index: usize,
        gamepad_type: GameTestGamepadType,
        store: &'a DataStore,
    ) -> Option<Self> {
        let room = store.assets.rooms.get(&room_id)?;
        let player_char_id = store.game_info.player_char_id?;
        let player_char = store.assets.player_chars.get(&player_char_id)?;
        let hud_font = get_font_by_name(store, "6x8/normal")?;
        let prompt_font = GameAssetFont::from_font_asset_id(&player_char.msg_font_id, store)?;
        let gamepad_sprite = gamepad_type.get_sprite(player_char, store)?;
        let suit = player_char.suits.get(suit_index)?;
        let char_anim = store.assets.animations.get(&suit.anim_id)?;
        let char_sprite = store.assets.sprites.get(&char_anim.sprite_id)?;
        Some(GameAssets {
            store,
            room,
            hud_font,
            prompt_font,
            gamepad_sprite,
            player_char,
            char_anim,
            char_sprite,
        })
    }
}

struct RoomChangeInfo {
    src_door_index: usize,
}

pub struct GameTest {
    pub room_id: Option<DataAssetId>,
    pub sfx_volume: f32,
    pub mod_volume: f32,
    pub state: GameState,
    pub player: Player,
    pub darkness: DarknessState,
    pub cutscene: CutsceneState,
    pub enemies: Vec<Enemy>,
    pub bullets: Vec<Bullet>,
    pub fx_display: Vec<EffectDisplay>,
    pub controller: Controller,
    pub gamepad_type: GameTestGamepadType,
    mod_player: ModPlayer,
    mod_sound_buffer: Vec<i16>,
    frame_counter: u32,
    hud: Hud,
    map_animation_step: u32,
    last_game_runner_step: u32,
    required_assets_message: Option<String>,
    loaded_this_frame: bool,
}

impl GameTest {
    pub const SOUND_SAMPLE_RATE: f32 = 44100.0;
    pub const WIDTH: i32 = 320;
    pub const HEIGHT: i32 = 240;
    pub const SCREEN_SIZE: Vec2 = Vec2 { x: Self::WIDTH as f32, y: Self::HEIGHT as f32 };
    pub const HUD_HEIGHT: i32 = 32;

    pub fn new() -> Self {
        GameTest {
            room_id: None,
            sfx_volume: 1.0,
            mod_volume: 1.0,
            state: GameState::new(),
            darkness: DarknessState::new(),
            cutscene: CutsceneState::new(),
            player: Player::new(),
            enemies: Vec::new(),
            bullets: Vec::new(),
            fx_display: Vec::new(),
            controller: Controller::new(),
            gamepad_type: GameTestGamepadType::Keyboard,

            mod_player: ModPlayer::new(Self::SOUND_SAMPLE_RATE as u32),
            mod_sound_buffer: vec![0; 2048],
            required_assets_message: None,
            frame_counter: 0,
            hud: Hud::new(),
            map_animation_step: 0,
            last_game_runner_step: 0,
            loaded_this_frame: false,
        }
    }

    fn load_asset_ids(&mut self, room_id: DataAssetId, store: &DataStore) -> Result<(), String> {
        let game_assets = GameAssets::load(
            room_id,
            self.player.suit_index,
            self.gamepad_type,
            store,
        ).ok_or_else(|| {
            String::from("error loading player character assets")
        })?;
        self.hud.load_asset_ids(&game_assets);
        self.load_room(&game_assets);
        self.player.load(&game_assets);
        Ok(())
    }

    pub fn set_room(&mut self, room_id: Option<DataAssetId>, store: &DataStore) {
        self.clear();
        self.room_id = room_id;
        if let Some(room_id) = room_id {
            self.required_assets_message = self.load_asset_ids(room_id, store).err();
        }
    }

    pub fn clear(&mut self) {
        self.required_assets_message = None;
        self.state.room_x = 0;
        self.state.room_y = 0;
        self.frame_counter = 0;
        self.last_game_runner_step = 0;
        self.map_animation_step = 0;
        self.state.reset();
        self.cutscene.clear();
        self.darkness.clear();
        self.player.reset();
        self.enemies.clear();
        self.bullets.clear();
        self.fx_display.clear();
        self.mod_player.reset();
        self.room_id = None;
    }

    pub fn activate_effect(&mut self, effect_id: u16) {
        self.state.actions.push(GameAction::ActivateEffect { effect_id });
    }

    // ================================================
    // === ENGINE
    // ================================================

    fn place_player_at_door_exit(
        &mut self,
        door_exit: &RoomTrigger,
        dx: i32,
        dy: i32,
        player_anim: &SpriteAnimation
    ) {
        const TILE_SIZE: i32 = Tileset::TILE_SIZE as i32;
        let tile_x = door_exit.x as i32 / TILE_SIZE;
        let tile_y = door_exit.y as i32 / TILE_SIZE;
        if get_room_tile_at(&self.state.room, tile_x + 1, tile_y) == 0x0f {
            self.player.x = dx + door_exit.x as i32 + TILE_SIZE + 2;
            if self.player.dx < 0 { self.player.dx = 0; }
        } else {
            self.player.x = dx + door_exit.x as i32 - 2 - player_anim.clip_rect.w;
            if self.player.dx > 0 { self.player.dx = 0; }
        }
        self.player.y = dy + door_exit.y as i32;
    }

    fn advance_frame_counter(&mut self, wc: &WindowContext) -> bool {
        self.map_animation_step = get_animation_step(wc);
        let game_runner_step = get_game_runner_step(wc);
        if self.last_game_runner_step != game_runner_step {
            self.frame_counter += 1;
            self.last_game_runner_step = game_runner_step;
            true
        } else {
            false
        }
    }

    fn process_room_triggers(&mut self, game_assets: &mut GameAssets) -> Option<RoomChangeInfo> {
        for (door_index, door) in game_assets.room.triggers.iter().enumerate() {
            if let RoomTriggerType::Door { req_flag_id, deny_flag_id, .. } = door.trigger_type {
                let player_anim = game_assets.char_anim;
                let reqs_ok = self.state.meets_flag_reqs(req_flag_id, deny_flag_id);
                let rect = CollisionRect::new(door.x as i32, door.y as i32, Tileset::TILE_SIZE as i32, 4*Tileset::TILE_SIZE as i32);
                if reqs_ok && self.player.collides_with_door(player_anim, &rect) {
                    return Some(RoomChangeInfo { src_door_index: door_index });
                }
            }
        }
        None
    }

    fn run_game_action(
        &mut self,
        wc: &mut WindowContext,
        action: &GameAction,
        game_assets: &GameAssets,
    ) {
        match action {
            GameAction::DamagePlayer { damage } => {
                self.player.damage(*damage);
            }
            GameAction::ActivateEffect { effect_id } => {
                self.state.activate_effect(*effect_id, game_assets, &mut self.enemies, false);
            }
            GameAction::ActivateEffectForCutscene { effect_id, aborting } => {
                self.state.activate_effect(*effect_id, game_assets, &mut self.enemies, *aborting);
            }
            GameAction::PlayCutscene { cutscene_index } => {
                self.cutscene.load(*cutscene_index as usize);
            }
            GameAction::PlayOneShotAnimation { anim_id, anim_num, direction, layer, x, y, set_effect_id } => {
                self.fx_display.push(
                    EffectDisplay::new(
                        *x,
                        *y,
                        *anim_num,
                        Direction::from_room_entity(*direction),
                        *layer,
                        *anim_id,
                    ).at_end(*set_effect_id)
                );
            }
            GameAction::StartAnimation {
                anim_id,
                anim_num,
                direction,
                layer,
                loop_index,
                loop_frame,
                x,
                y,
                pause,
            } => {
                self.fx_display.push(
                    EffectDisplay::new(
                        *x,
                        *y,
                        *anim_num,
                        Direction::from_room_entity(*direction),
                        *layer,
                        *anim_id,
                    ).one_shot(false).pause(*pause).at_loop_frame(*loop_index, *loop_frame)
                );
            }
            GameAction::UpdateAnimation {
                anim_num,
                direction,
                layer,
                loop_index,
                loop_frame,
                pause,
                hide,
            } => {
                for fx_display in self.fx_display.iter_mut() {
                    if fx_display.effect_num == *anim_num {
                        fx_display.direction = Direction::from_room_entity(*direction);
                        fx_display.layer = *layer;
                        fx_display.anim.aloop = *loop_index as usize;
                        fx_display.anim.frame = (*loop_frame as u32) << 8;
                        fx_display.pause = *pause;
                        fx_display.hide = *hide;
                    }
                }
            }
            GameAction::CancelAnimation { anim_num } => {
                self.fx_display.retain(|a| a.effect_num != *anim_num);
            }
            GameAction::PlayMod {
                mod_data_id,
                volume,
                play_loop,
                suspend_on_pause,
            } => {
                if let Some(mod_data) = game_assets.store.assets.mods.get(mod_data_id) {
                    self.mod_sound_buffer.fill(0);
                    self.mod_player.start(mod_data, *play_loop);
                    self.state.mod_data_id = Some(*mod_data_id);
                    self.state.mod_volume = *volume;
                    self.state.mod_suspend_on_pause = *suspend_on_pause;
                }
            }
            GameAction::UpdateMod {
                volume,
                pause,
                play_loop,
                suspend_on_pause,
            } => {
                self.state.mod_volume = *volume;
                self.state.mod_suspend_on_pause = *suspend_on_pause;
                self.mod_player.set_state(*play_loop, *pause);
            }
            GameAction::StopMod => {
                self.state.mod_data_id = None;
            }
            GameAction::PlaySfx { sfx_id, volume, pitch_shift, .. } => {
                if let Some(sfx) = game_assets.store.assets.sfxs.get(sfx_id) {
                    wc.sound_player.play_s16(
                        &sfx.samples,
                        Self::SOUND_SAMPLE_RATE * *pitch_shift as f32 / (1<<12) as f32,
                        *volume as f32 * self.sfx_volume / 256.0,
                    );
                }
            }
            GameAction::StopSfx => {
                // not implemented
            }
        }
    }

    fn abort_cutscene(
        &mut self,
        assets: &GameAssets,
    ) {
        self.cutscene.abort(
            assets,
            &mut self.state,
            &mut self.player,
            &mut self.enemies,
            &mut self.darkness,
        );
        self.stop_cutscene(true);
    }

    fn stop_cutscene(&mut self, aborting: bool) {
        self.cutscene.clear();
        self.state.hud_disabled = false;
        if self.darkness.enabled && (aborting || (! self.darkness.control_enabled || self.darkness.delta_radius <= 0)) {
            self.darkness.enabled = false;
        }
    }

    fn tick_engine(
        &mut self,
        wc: &mut WindowContext,
        game_assets: &mut GameAssets,
    ) -> Option<RoomChangeInfo> {
        if let Some(mod_data) = self.state.mod_data_id.and_then(|id| game_assets.store.assets.mods.get(&id)) {
            let volume = self.state.mod_volume as f32 * self.mod_volume / 256.0;
             if wc.sound_player.play_buffer_s16(&self.mod_sound_buffer, volume) {
                 self.mod_player.step(mod_data, &mut self.mod_sound_buffer);
                 for event in self.mod_player.get_callback_events() {
                     if let Some(effect_id) = game_assets.store.game_info.mod_event_effect_ids.get(event.event as usize) &&
                         *effect_id != u16::MAX {
                             self.state.actions.push(GameAction::ActivateEffect { effect_id: *effect_id });
                         }
                 }
            }
        }

        if self.cutscene.is_enabled() &&
            self.cutscene.tick_engine(game_assets, &mut self.state, &mut self.player, &mut self.enemies, &mut self.darkness) {
                self.stop_cutscene(false);
            }
        if self.darkness.enabled {
            self.darkness.tick_engine();
        }

        for delay in self.state.acquired_pickups.values_mut() {
            if *delay != 0 && *delay != u16::MAX { *delay -= 1; }
        }
        self.player.tick_engine(game_assets, &self.controller, &mut self.state, &mut self.enemies, &mut self.bullets);
        for enemy in self.enemies.iter_mut() {
            enemy.tick_engine(&self.player, &mut self.state, game_assets);
        }
        self.bullets.retain_mut(|bullet| {
            let collided = bullet.tick_engine(game_assets, &mut self.enemies, &mut self.state);
            if collided {
                if let Some(bullet_anim) = bullet.anim.get_anim(game_assets.store) &&
                    let Some(effect_anim_id) = bullet.effect_anim_id &&
                    let Some(effect_anim) = game_assets.store.assets.animations.get(&effect_anim_id) {
                        let direction = Direction::from_dx(bullet.dx);
                        let x = (bullet.x>>8) + bullet_anim.clip_rect.w/2 - effect_anim.clip_rect.w/2;
                        let y = (bullet.y>>8) + bullet_anim.clip_rect.h/2 - effect_anim.clip_rect.h/2;
                        self.fx_display.push(EffectDisplay::new(
                            x,
                            y,
                            0xffff,
                            direction,
                            RoomTriggerAnimationLayer::Darkness,
                            effect_anim.asset.id
                        ));
                    }
                if let Some(weapon) = game_assets.player_char.weapons.get(bullet.weapon_index) &&
                    let Some(sfx) = weapon.bullet.hit_sfx_id.and_then(|sfx_id| game_assets.store.assets.sfxs.get(&sfx_id)) {
                        wc.sound_player.play_s16(
                            &sfx.samples,
                            Self::SOUND_SAMPLE_RATE * weapon.bullet.hit_sfx_pitch_shift as f32 / (1<<12) as f32,
                            weapon.bullet.hit_sfx_volume as f32 * self.sfx_volume / 256.0,
                        );
                    }
            }
            ! collided  // retain if not collided
        });
        self.fx_display.retain_mut(|fx_display| {
            ! fx_display.tick_engine(&mut self.state, game_assets)
        });
        let room_change = self.process_room_triggers(game_assets);

        for timer in self.state.timers.iter_mut() {
            timer.frames_left = timer.frames_left.saturating_sub(1);
            if timer.frames_left == 0 {
                self.state.actions.push(GameAction::ActivateEffect { effect_id: timer.set_effect_id });
            }
        }
        self.state.timers.retain(|timer| timer.frames_left > 0);

        while ! self.state.actions.is_empty() {
            let action = self.state.actions.remove(0);
            self.run_game_action(wc, &action, game_assets);
        }

        room_change
    }

    fn load_room(&mut self, game_assets: &GameAssets) {
        self.room_id = Some(game_assets.room.asset.id);
        self.enemies.clear();
        self.bullets.clear();
        self.fx_display.clear();
        self.spawn_enemies(game_assets);
        self.state.clear();
        self.state.spawn_pickups(game_assets);
        self.state.room_x = 0;
        self.state.room_y = 0;
        self.state.room.load_state_room(game_assets);
        if game_assets.store.game_info.load_room_effect_id != u16::MAX {
            self.state.activate_effect(
                game_assets.store.game_info.load_room_effect_id,
                game_assets,
                &mut self.enemies,
                false,
            );
        }
        self.loaded_this_frame = true;
    }

    fn spawn_enemies(&mut self, game_assets: &GameAssets) {
        for trigger in &game_assets.room.triggers {
            if let RoomTriggerType::EnemySpawn {
                enemy_id,
                enemy_num,
                direction,
                effect_id_on_death,
                on_effect_id,
                req_flag_id,
                deny_flag_id,
            } = trigger.trigger_type {
                let reqs_ok = on_effect_id == u16::MAX &&
                    self.state.meets_flag_reqs(req_flag_id, deny_flag_id);
                if reqs_ok {
                    let pos = (trigger.x, trigger.y);
                    if let Some(enemy) = Enemy::new(
                        enemy_num,
                        pos,
                        enemy_id,
                        direction,
                        effect_id_on_death,
                        game_assets,
                    ) {
                        self.enemies.push(enemy);
                    }
                }
            }
        }
    }

    // ================================================
    // === DISPLAY
    // ================================================

    fn follow_action(&mut self, assets: &GameAssets) {
        if ! self.darkness.enabled || self.darkness.enemy_num == u16::MAX {
            let clip = &assets.char_anim.clip_rect;
            self.state.room_x = self.player.x + clip.w/2 - Self::WIDTH / 2;
            self.state.room_y = self.player.y + clip.h - 24 - (Self::HEIGHT - Self::HUD_HEIGHT) / 2;
        } else {
            let (x, y) = self.darkness.get_target_pos(assets, &self.player, &self.enemies);
            self.state.room_x = x - Self::WIDTH / 2;
            self.state.room_y = y - (Self::HEIGHT - Self::HUD_HEIGHT) / 2;
        }
    }

    fn clip_scroll(&mut self, room_size: RoomSize) {
        let height = Self::HEIGHT - Self::HUD_HEIGHT;
        if room_size.width as i32 >= Self::WIDTH {
            self.state.room_x = self.state.room_x.clamp(0, room_size.width as i32 - Self::WIDTH);
        } else {
            self.state.room_x = 0;
        }
        if room_size.height as i32 >= height {
            self.state.room_y = self.state.room_y.clamp(0, room_size.height as i32 - height);
        } else {
            self.state.room_y = 0;
        }
    }

    fn draw_room_triggers(
        &self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        game_assets: &GameAssets,
        draw_info: &DrawInfo,
    ) {
        for trigger in &game_assets.room.triggers {
            match trigger.trigger_type {
                RoomTriggerType::GetUpgrade {
                    get_upgrade_id,
                    req_effect_id,
                    req_flag_id,
                    deny_flag_id,
                    ..
                } => {
                    let reqs_ok = self.state.meets_flag_reqs(req_flag_id, deny_flag_id) &&
                        self.state.meets_effect_req(req_effect_id);
                    if reqs_ok &&
                        ! self.state.is_upgrade_set(get_upgrade_id) &&
                        let Some(item) = game_assets.store.tables.upgrade.items.get(get_upgrade_id as usize) &&
                        let Some(sprite) = game_assets.store.assets.sprites.get(&item.sprite_id) {
                            draw_sprite(ui, wc, sprite, 0, trigger.x, trigger.y, draw_info);
                        }
                }

                RoomTriggerType::GetCollectable {
                    get_collectable_id,
                    req_effect_id,
                    req_flag_id,
                    deny_flag_id,
                    ..
                } => {
                    let reqs_ok = self.state.meets_flag_reqs(req_flag_id, deny_flag_id) &&
                        self.state.meets_effect_req(req_effect_id);
                    if reqs_ok &&
                        ! self.state.is_collectable_set(get_collectable_id) &&
                        let Some(item) = game_assets.store.tables.collectable.items.get(get_collectable_id as usize) &&
                        let Some(sprite) = game_assets.store.assets.sprites.get(&item.sprite_id) {
                            draw_sprite(ui, wc, sprite, 0, trigger.x, trigger.y, draw_info);
                        }
                }

                RoomTriggerType::GetPickup {
                    get_pickup_id,
                    req_effect_id,
                    req_flag_id,
                    deny_flag_id,
                    ..
                } => {
                    let reqs_ok = self.state.meets_flag_reqs(req_flag_id, deny_flag_id) &&
                        self.state.meets_effect_req(req_effect_id);
                    if reqs_ok &&
                        self.state.acquired_pickups.get(&trigger.trigger_id).unwrap_or(&u16::MAX) == &0 &&
                        let Some(item) = game_assets.store.tables.pickup.items.get(get_pickup_id as usize) &&
                        let Some(sprite) = game_assets.store.assets.sprites.get(&item.sprite_id) {
                            draw_sprite(ui, wc, sprite, 0, trigger.x, trigger.y, draw_info);
                        }
                }

                _ => {}
            }
        }
    }

    fn draw_room_bg(
        &self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        game_assets: &GameAssets,
        draw_map_info: &DrawMapInfo,
        draw_room_info: &DrawRoomLayerInfo
    ) {
        if let Some(tileset_id) = game_assets.room.parallax.tileset_id &&
            let Some(tileset) = game_assets.store.assets.tilesets.get(&tileset_id) {
                let draw_room_layer_data = DrawRoomLayerData {
                    tileset,
                    slot: TextureSlot::Opaque,
                    width: game_assets.room.parallax.width,
                    height: game_assets.room.parallax.height,
                    stride: game_assets.room.parallax.width,
                    tiles: &game_assets.room.parallax.tiles,
                };
                draw_room_layer(ui, wc, draw_room_info, &draw_room_layer_data, None);
            }

        for room_map in game_assets.room.maps.iter() {
            if let Some(map_data) = game_assets.store.assets.maps.get(&room_map.map_id) {
                let map_pos = draw_map_info.zoom * TILE_SIZE * Pos2::new(room_map.x as f32, room_map.y as f32);
                let draw_info = draw_map_info.add_pos(map_pos);
                if let Some(draw_data) = self.state.room.get_draw_layer_data(
                    room_map,
                    map_data,
                    MapLayer::Background2,
                    game_assets.store,
                ) {
                    draw_layer(ui, wc, &draw_info, &draw_data, None);
                }
                if let Some(draw_data) = self.state.room.get_draw_layer_data(
                    room_map,
                    map_data,
                    MapLayer::Background,
                    game_assets.store,
                ) {
                    draw_layer(ui, wc, &draw_info, &draw_data, None);
                }
            }
        }
    }

    fn draw_room_fg(
        &self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        game_assets: &GameAssets,
        draw_map_info: &DrawMapInfo
    ) {
        for room_map in game_assets.room.maps.iter() {
            if let Some(map_data) = game_assets.store.assets.maps.get(&room_map.map_id) {
                let map_pos = draw_map_info.zoom * TILE_SIZE * Pos2::new(room_map.x as f32, room_map.y as f32);
                let draw_info = draw_map_info.add_pos(map_pos);
                if let Some(draw_data) = self.state.room.get_draw_layer_data(
                    room_map,
                    map_data,
                    MapLayer::Foreground,
                    game_assets.store,
                ) {
                    draw_layer(ui, wc, &draw_info, &draw_data, None);
                }
            }
        }
    }

    fn calc_parallax_pos(&self, room_x: i32, room_y: i32, room_size: RoomSize, game_assets: &GameAssets) -> egui::Vec2 {
        if game_assets.room.parallax.width == 0 || game_assets.room.parallax.height == 0 {
            return egui::Vec2::ZERO;
        }
        let self_height = Self::HEIGHT - Self::HUD_HEIGHT;
        let room_w = room_size.width as i32 - Self::WIDTH;
        let room_h = room_size.height as i32 - self_height;
        let para_x = if room_w <= 0 { 0 } else {
            room_x * (game_assets.room.parallax.width as i32 * Tileset::TILE_SIZE as i32 - Self::WIDTH) / room_w
        };
        let para_y = if room_h <= 0 { 0 } else {
            room_y * (game_assets.room.parallax.height as i32 * Tileset::TILE_SIZE as i32 - self_height) / room_h
        };
        egui::Vec2::new(para_x as f32, para_y as f32)
    }

    fn draw_screen(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        game_assets: &GameAssets,
    ) {
        let min_size = Self::SCREEN_SIZE.max(ui.available_size());
        let response = ui.allocate_response(min_size, egui::Sense::click());
        let canvas_rect = response.rect;

        let room_size = get_room_size(game_assets.room, game_assets.store);
        let zoom = (canvas_rect.width() / Self::SCREEN_SIZE.x).min(canvas_rect.height() / Self::SCREEN_SIZE.y);
        let screen_size = zoom * Self::SCREEN_SIZE;
        let full_draw_info = DrawInfo {
            room_pos: (self.state.room_x, self.state.room_y),
            pos: canvas_rect.min + 0.5 * (canvas_rect.size() - screen_size),
            zoom,
        };
        let screen_rect = Rect::from_min_size(full_draw_info.pos, screen_size);
        ui.shrink_clip_rect(screen_rect);

        self.follow_action(game_assets);
        self.clip_scroll(room_size);

        // room
        let room_top = zoom * Self::HUD_HEIGHT as f32;
        let room_rect = Rect::from_min_max(
            Pos2::new(screen_rect.min.x, screen_rect.min.y + room_top),
            screen_rect.max
        );
        let room_pos = full_draw_info.pos + Vec2::new(0.0, room_top);
        let draw_map_info = DrawMapInfo {
            zoom,
            pos: room_pos - zoom * Vec2::new(self.state.room_x as f32, self.state.room_y as f32),
            screen_rect: room_rect,
            animation_step: Some(self.map_animation_step),
        };
        let draw_room_info = DrawRoomLayerInfo {
            zoom,
            pos: room_pos - zoom * self.calc_parallax_pos(self.state.room_x, self.state.room_y, room_size, game_assets),
            screen_rect: room_rect,
        };
        let draw_info = DrawInfo {
            zoom,
            pos: draw_map_info.pos,
            room_pos: (self.state.room_x, self.state.room_y),
        };

        self.draw_room_bg(ui, wc, game_assets, &draw_map_info, &draw_room_info);
        self.player.draw(ui, wc, game_assets.store, &draw_info);
        self.draw_room_triggers(ui, wc, game_assets, &draw_info);
        for bullet in self.bullets.iter_mut() {
            bullet.draw(ui, wc, game_assets.store, &draw_info);
        }
        for fx_display in self.fx_display.iter_mut() {
            if fx_display.layer == RoomTriggerAnimationLayer::Background {
                fx_display.draw(ui, wc, game_assets.store, &draw_info);
            }
        }
        self.player.draw_weapon(ui, wc, game_assets, &draw_info);
        for enemy in self.enemies.iter_mut() {
            enemy.draw(ui, wc, game_assets.store, &draw_info);
        }
        self.draw_room_fg(ui, wc, game_assets, &draw_map_info);
        for fx_display in self.fx_display.iter_mut() {
            if fx_display.layer == RoomTriggerAnimationLayer::Foreground {
                fx_display.draw(ui, wc, game_assets.store, &draw_info);
            }
        }
        if self.darkness.enabled {
            self.darkness.draw(ui, wc, game_assets, &self.player, &self.enemies, &draw_info);
        }
        for fx_display in self.fx_display.iter_mut() {
            if fx_display.layer == RoomTriggerAnimationLayer::Darkness {
                fx_display.draw(ui, wc, game_assets.store, &draw_info);
            }
        }

        draw_room_trigger_prompts(ui, wc, &self.state, game_assets, &self.player, &draw_info);

        self.hud.draw(ui, wc, &self.state, game_assets, &self.player, &full_draw_info);
    }

    fn check_room_size(&self, game_assets: &GameAssets) -> bool {
        let room_size = RoomSize::from_room(game_assets.room, &game_assets.store.assets.maps);
        self.state.room.width == room_size.width && self.state.room.height == room_size.height
    }

    pub fn show(&mut self, ui: &mut egui::Ui, wc: &mut WindowContext, window_id: egui::Id, store: &DataStore) {
        let room_id = match self.room_id {
            None => { return; }
            Some(room_id) => { room_id }
        };

        let mut game_assets = match GameAssets::load(
            room_id,
            self.player.suit_index,
            self.gamepad_type,
            store,
        ) {
            Some(assets) => { assets }
            None => {
                let message = self.required_assets_message.as_deref().unwrap_or("Required assets not found");
                ui.label(message);
                return;
            }
        };

        if ! self.check_room_size(&game_assets) {
            self.load_room(&game_assets);
        }

        if self.advance_frame_counter(wc) {
            if wc.is_window_on_top(window_id) {
                self.controller.update(ui, wc);
            }
            if self.cutscene.is_enabled() {
                if self.controller.held(INTERACT_BUTTON) {
                    self.abort_cutscene(&game_assets);
                }
            } else {
                self.player.control(&self.controller, self.frame_counter, &game_assets, &self.state);
            }
            if let Some(room_change) = self.tick_engine(wc, &mut game_assets) &&
               let Some(door) = game_assets.room.triggers.get(room_change.src_door_index) &&
                let RoomTriggerType::Door { dest_room_id, dest_trigger_id, .. } = door.trigger_type &&
                let Some(dest_room) = store.assets.rooms.get(&dest_room_id) &&
                let Some(dest_trigger) = dest_room.triggers.iter().find(|tr| tr.trigger_id == dest_trigger_id) {
                    game_assets.room = dest_room;
                    self.load_room(&game_assets);
                    let dx = self.player.x - door.x as i32;
                    let dy = self.player.y - door.y as i32;
                    self.place_player_at_door_exit(dest_trigger, dx, dy, game_assets.char_anim);
                }
        }
        if self.loaded_this_frame {
            // don't draw on the same frame we loaded the room to avoid
            // showing the screen before the cutscene (if any) can kick in
            self.loaded_this_frame = false;
            wc.sound_player.play_s16(&[0], Self::SOUND_SAMPLE_RATE, 1.0);  // wake up firefox webaudio
        } else {
            self.draw_screen(ui, wc, &game_assets);
        }
        wc.request_game_run_repaint();
    }
}
