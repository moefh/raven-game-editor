mod run_state;
mod player;
mod bullet;
mod enemy;
mod animation;
mod effect_display;
mod darkness;
mod cutscene;
mod hud;
mod util;
mod font;
mod screen;
mod menu;
pub mod state_machine;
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
    ImageCollection,
};
use crate::misc::mod_player::{
    ModPlayer,
};

use super::{
    WindowContext,
};
use super::editors::{
    get_animation_step,
    get_game_runner_step,
    RoomSize,
    MapLayer,
};

use util::{*};
use menu::{*};
use font::{*};
use animation::{*};
use controller::{*};
use collision::{*};
use run_state::{*};
use state_machine::{
    GameTestFade,
    GameTestState,
    GameTestStateData,
    GameTestAfterRenderAction,
};
use screen::{
    RenderGameRunInfo,
    RenderInfo,
    GameScreen,
};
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
    DarknessShape,
};
use cutscene::{
    CutsceneState,
};
use hud::{
    Hud,
};

pub use controller::{
    GameTestGamepadType,
};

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
        let hud_font = store.game_info.menu_font_id.and_then(|id| store.assets.fonts.get(&id))?;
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

struct ModState {
    mod_data_id: Option<DataAssetId>,
    volume: u16,
    pause: bool,
    play_loop: bool,
    suspend_on_pause: bool,
    player: ModPlayer,
    sound_buffer: Vec<i16>,
}

impl ModState {
    fn new(sample_rate: u32) -> Self {
        ModState {
            mod_data_id: None,
            volume: 0,
            pause: false,
            play_loop: false,
            suspend_on_pause: false,
            player: ModPlayer::new(sample_rate),
            sound_buffer: vec![0; 2048],
        }
    }

    fn reset(&mut self) {
        self.mod_data_id = None;
        self.volume = 0;
        self.suspend_on_pause = false;
        self.player.reset();
    }
}

struct RoomChangeInfo {
    src_door_index: usize,
}

pub struct GameTest {
    pub room_id: Option<DataAssetId>,
    pub sfx_volume: f32,
    pub mod_volume: f32,
    pub state: GameTestStateData,
    pub player: Player,
    pub darkness: DarknessState,
    pub cutscene: CutsceneState,
    pub enemies: Vec<Enemy>,
    pub bullets: Vec<Bullet>,
    pub fx_display: Vec<EffectDisplay>,
    pub controller: Controller,
    pub gamepad_type: GameTestGamepadType,
    mod_state: ModState,
    screen: GameScreen,
    frame_counter: u32,
    hud: Hud,
    map_animation_step: u32,
    last_game_runner_step: u32,
    required_assets_message: Option<String>,
    window_has_focus: bool,
    show_game_only_toggle_frames: u32,
}

impl GameTest {
    pub const SOUND_SAMPLE_RATE: f32 = 44100.0;
    pub const WIDTH: i32 = 320;
    pub const HEIGHT: i32 = 240;
    pub const SCREEN_SIZE: Vec2 = Vec2 { x: Self::WIDTH as f32, y: Self::HEIGHT as f32 };
    pub const HUD_HEIGHT: i32 = 32;

    const FADE_OUT_FRAMES_PER_SHADE: u8 = 6;
    const SAVEGAME_SLOT_TEST_ROOM: u8 = 0;
    const TEST_ROOM_NAME: &str = "test/hub";

    pub fn new() -> Self {
        GameTest {
            room_id: None,
            sfx_volume: 1.0,
            mod_volume: 1.0,
            state: GameTestStateData::new(),
            mod_state: ModState::new(Self::SOUND_SAMPLE_RATE as u32),
            darkness: DarknessState::new(),
            cutscene: CutsceneState::new(),
            player: Player::new(),
            enemies: Vec::new(),
            bullets: Vec::new(),
            fx_display: Vec::new(),
            controller: Controller::new(),
            gamepad_type: GameTestGamepadType::Keyboard,

            screen: GameScreen::new(Self::WIDTH as u32, Self::HEIGHT as u32),
            required_assets_message: None,
            frame_counter: 0,
            hud: Hud::new(),
            map_animation_step: 0,
            last_game_runner_step: 0,
            window_has_focus: false,
            show_game_only_toggle_frames: 0,
        }
    }

    fn load_asset_ids(
        &mut self,
        wc: &mut WindowContext,
        room_id: DataAssetId,
        store: &DataStore,
    ) -> Result<(), String> {
        let mut game_assets = GameAssets::load(
            room_id,
            self.player.suit_index,
            self.gamepad_type,
            store,
        ).ok_or_else(|| {
            String::from("error loading player character assets")
        })?;
        self.hud.load_asset_ids(&game_assets);
        self.player.load(&game_assets);
        self.load_room(wc, &mut game_assets);
        Ok(())
    }

    pub fn set_room(&mut self, wc: &mut WindowContext, room_id: Option<DataAssetId>, store: &DataStore) {
        self.clear();
        self.room_id = room_id;
        if let Some(room_id) = room_id {
            self.state.enter_run_game(GameTestFade::FadeIn);
            self.required_assets_message = self.load_asset_ids(wc, room_id, store).err();
        } else {
            self.state.enter_title(GameTestFade::FadeIn);
        }
    }

    pub fn clear(&mut self) {
        self.required_assets_message = None;
        self.state.run.room_x = 0;
        self.state.run.room_y = 0;
        self.frame_counter = 0;
        self.last_game_runner_step = 0;
        self.map_animation_step = 0;
        self.state.run.reset();
        self.mod_state.reset();
        self.cutscene.clear();
        self.darkness.clear();
        self.player.reset();
        self.enemies.clear();
        self.bullets.clear();
        self.fx_display.clear();
        self.screen.clear(0x00);
        self.room_id = None;
    }

    pub fn activate_effect(&mut self, effect_id: u16) {
        self.state.run.actions.push(GameAction::ActivateEffect { effect_id });
    }

    // ================================================
    // === ENGINE
    // ================================================

    fn wake_up_audio(&self, wc: &mut WindowContext) {
        // wake up firefox webaudio
        wc.sound_player.play_s16(&[0], Self::SOUND_SAMPLE_RATE, 1.0);
    }

    fn start_mod(&mut self, mod_data_id: DataAssetId, play_loop: bool, volume: u16, store: &DataStore) -> bool {
        if let Some(mod_data) = store.assets.mods.get(&mod_data_id) {
            self.mod_state.sound_buffer.fill(0);
            self.mod_state.player.start(mod_data, play_loop);
            self.mod_state.mod_data_id = Some(mod_data_id);
            self.mod_state.volume = volume;
            true
        } else {
            false
        }
    }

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
        if get_room_tile_at(&self.state.run.room, tile_x + 1, tile_y) == 0x0f {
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
                let reqs_ok = self.state.run.meets_flag_reqs(req_flag_id, deny_flag_id);
                let rect = CollisionRect::new(door.x as i32, door.y as i32, Tileset::TILE_SIZE as i32, 4*Tileset::TILE_SIZE as i32);
                if reqs_ok && self.player.collides_with_door(player_anim, &rect) {
                    return Some(RoomChangeInfo { src_door_index: door_index });
                }
            }
        }
        None
    }

    fn run_game_actions(&mut self, wc: &mut WindowContext, game_assets: &mut GameAssets) {
        while ! self.state.run.actions.is_empty() {
            let action = self.state.run.actions.remove(0);
            self.run_game_action(wc, &action, game_assets);
        }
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
                self.state.run.activate_effect(*effect_id, game_assets, &mut self.enemies, false);
            }
            GameAction::ActivateEffectForCutscene { effect_id, aborting } => {
                self.state.run.activate_effect(*effect_id, game_assets, &mut self.enemies, *aborting);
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
                if self.start_mod(*mod_data_id, *play_loop, *volume, game_assets.store) {
                    self.mod_state.suspend_on_pause = *suspend_on_pause;
                }
            }
            GameAction::UpdateMod {
                volume,
                pause,
                play_loop,
                suspend_on_pause,
            } => {
                self.mod_state.volume = *volume;
                self.mod_state.suspend_on_pause = *suspend_on_pause;
                self.mod_state.play_loop = *play_loop;
                self.mod_state.pause = *pause;
                self.mod_state.player.set_state(*play_loop, *pause);
            }
            GameAction::StopMod => {
                self.mod_state.mod_data_id = None;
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
            &mut self.state.run,
            &mut self.player,
            &mut self.enemies,
            &mut self.darkness,
        );
        self.stop_cutscene(true);
    }

    fn stop_cutscene(&mut self, aborting: bool) {
        self.cutscene.clear();
        self.state.run.hud_disabled = false;
        if self.darkness.enabled && (aborting || (! self.darkness.control_enabled || self.darkness.delta_radius <= 0)) {
            self.darkness.enabled = false;
        }
    }

    fn tick_engine(
        &mut self,
        wc: &mut WindowContext,
        game_assets: &mut GameAssets,
    ) -> Option<RoomChangeInfo> {
        if self.cutscene.is_enabled() && self.cutscene.tick_engine(
            game_assets,
            &mut self.state.run,
            &mut self.player,
            &mut self.enemies,
            &mut self.darkness,
        ) {
            self.stop_cutscene(false);
        }
        if self.darkness.enabled {
            self.darkness.tick_engine();
        }

        for delay in self.state.run.acquired_pickups.values_mut() {
            if *delay != 0 && *delay != u16::MAX { *delay -= 1; }
        }
        self.player.tick_engine(game_assets, &self.controller, &mut self.state.run, &mut self.enemies, &mut self.bullets);
        for enemy in self.enemies.iter_mut() {
            enemy.tick_engine(&self.player, &mut self.state.run, game_assets);
        }
        self.bullets.retain_mut(|bullet| {
            let collided = bullet.tick_engine(game_assets, &mut self.enemies, &mut self.state.run);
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
            ! fx_display.tick_engine(&mut self.state.run, game_assets)
        });
        let room_change = self.process_room_triggers(game_assets);

        for timer in self.state.run.timers.iter_mut() {
            timer.frames_left = timer.frames_left.saturating_sub(1);
            if timer.frames_left == 0 {
                self.state.run.actions.push(GameAction::ActivateEffect { effect_id: timer.set_effect_id });
            }
        }
        self.state.run.timers.retain(|timer| timer.frames_left > 0);

        self.run_game_actions(wc, game_assets);

        room_change
    }

    fn load_room(&mut self, wc: &mut WindowContext, game_assets: &mut GameAssets) {
        self.room_id = Some(game_assets.room.asset.id);
        self.wake_up_audio(wc);
        self.enemies.clear();
        self.bullets.clear();
        self.fx_display.clear();
        self.spawn_enemies(game_assets);
        self.state.run.clear();
        self.state.run.spawn_pickups(game_assets);
        self.state.run.room_x = 0;
        self.state.run.room_y = 0;
        self.state.run.room.load_state_room(game_assets);

        if game_assets.store.game_info.load_room_effect_id != u16::MAX {
            self.state.run.activate_effect(
                game_assets.store.game_info.load_room_effect_id,
                game_assets,
                &mut self.enemies,
                false,
            );
            self.run_game_actions(wc, game_assets);
        }

        // allow the cutscene to run for one frame to avoid rendering
        // the screen before the cutscene can affect any change:
        if self.cutscene.is_enabled() && self.cutscene.tick_engine(
            game_assets,
            &mut self.state.run,
            &mut self.player,
            &mut self.enemies,
            &mut self.darkness,
        ) {
            self.stop_cutscene(false);
        }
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
                    self.state.run.meets_flag_reqs(req_flag_id, deny_flag_id);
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

    fn update_game(
        &mut self,
        wc: &mut WindowContext,
        game_assets: &mut Option<GameAssets>,
    ) -> Option<()> {
        let game_assets = game_assets.as_mut()?;

        if self.controller.pressed(START_BUTTON) {
            self.state.enter_pause();
        }

        if self.cutscene.is_enabled() {
            if self.controller.pressed(INTERACT_BUTTON) {
                self.abort_cutscene(game_assets);
            }
        } else {
            self.player.control(&self.controller, self.frame_counter, game_assets, &self.state.run);
        }
        if let Some(room_change) = self.tick_engine(wc, game_assets) &&
            let Some(door) = game_assets.room.triggers.get(room_change.src_door_index) &&
            let RoomTriggerType::Door { dest_room_id, dest_trigger_id, .. } = door.trigger_type {
                self.state.enter_room_transition(state_machine::RoomTransitionData {
                    loaded: false,
                    dest_room_id: Some(dest_room_id),
                    dest_trigger_id,
                    player_dx: self.player.x - door.x as i32,
                    player_dy: self.player.y - door.y as i32,
                });
            }

        None
    }

    fn update_title(&mut self, wc: &mut WindowContext, store: &DataStore) {
        if ! self.state.title.init {
            self.state.title.init = true;
            self.state.title.menu_item = 0;
            if let Some(mod_data_id) = store.game_info.title_mod_data_id {
                self.wake_up_audio(wc);
                self.start_mod(mod_data_id, true, 0x100, store);
            } else {
                self.mod_state.mod_data_id = None;
            }
        }
        if self.window_has_focus && control_menu_arrows(
            &self.controller,
            &mut self.state.title.menu_item,
            MENU_TITLE.items.len(),
        ) {
            match self.state.title.menu_item {
                0 => { // new game
                    self.state.enter_load_game(None, GameTestFade::FadeOut { from_state: None });
                    self.mod_state.mod_data_id = None;
                }
                2 => { // test room
                    self.state.enter_load_game(
                        Some(Self::SAVEGAME_SLOT_TEST_ROOM),
                        GameTestFade::FadeOut { from_state: None },
                    );
                    self.mod_state.mod_data_id = None;
                }
                _ => {}
            }
        }
    }

    fn update_pause(&mut self, _wc: &mut WindowContext, _store: &DataStore) {
        if ! self.state.pause.init {
            self.state.pause.init = true;
            self.state.pause.frames = 10;
            if self.mod_state.suspend_on_pause {
                self.mod_state.player.set_state(self.mod_state.play_loop, true);
            }
        }

        if self.state.pause.frames != 0 {
            self.state.pause.frames -= 1;
        }

        if self.window_has_focus {
            if self.controller.pressed(START_BUTTON) && self.state.pause.frames == 0 {
                self.state.enter_run_game(GameTestFade::None);
                self.mod_state.player.set_state(self.mod_state.play_loop, self.mod_state.pause);
            } else if control_menu_arrows(
                &self.controller,
                &mut self.state.pause.menu_item,
                MENU_PAUSE.items.len(),
            ) {
                match self.state.pause.menu_item {
                    0 => { // continue
                        self.state.enter_run_game(GameTestFade::None);
                        self.mod_state.player.set_state(self.mod_state.play_loop, self.mod_state.pause);
                    }
                    3 => { // quit to title
                        self.state.enter_title(GameTestFade::FadeOut { from_state: None });
                        self.mod_state.player.set_state(self.mod_state.play_loop, self.mod_state.pause);
                    }
                    _ => {}
                }
            }
        }
    }

    fn update_room_transition(&mut self, wc: &mut WindowContext, store: &DataStore) -> Option<()> {
        if self.state.room_transition.loaded {
            self.state.enter_run_game(GameTestFade::FadeIn);
            return None;
        }

        let state_machine::RoomTransitionData {
            dest_room_id,
            dest_trigger_id,
            player_dx,
            player_dy,
            ..
        } = self.state.room_transition;
        let mut game_assets = GameAssets::load(
            dest_room_id?,
            self.player.suit_index,
            self.gamepad_type,
            store,
        )?;
        let dest_trigger = game_assets.room.triggers.iter().find(|tr| tr.trigger_id == dest_trigger_id)?;

        self.load_room(wc, &mut game_assets);
        self.place_player_at_door_exit(dest_trigger, player_dx, player_dy, game_assets.char_anim);
        self.state.room_transition.loaded = true;
        None
    }

    fn update_load_game(&mut self, wc: &mut WindowContext, store: &DataStore) {
        self.clear();
        self.room_id = match self.state.load_game.game_slot {
            None => {
                store.game_info.start_room_id
            }
            Some(Self::SAVEGAME_SLOT_TEST_ROOM) => {
                super::get_room_by_name(store, Self::TEST_ROOM_NAME).map(|room| room.asset.id)
            }
            Some(_) => {
                None
            }
        };
        if let Some(room_id) = self.room_id {
            self.required_assets_message = self.load_asset_ids(wc, room_id, store).err();
            self.state.enter_run_game(GameTestFade::FadeIn);
            self.state.room_changed = true;
        } else {
            self.state.enter_title(GameTestFade::FadeOut { from_state: None });
        }
    }

    fn update_fade_in(&mut self, _wc: &mut WindowContext, _store: &DataStore) {
        self.state.fade.frame += 1;
        if (self.state.fade.frame + 1) / Self::FADE_OUT_FRAMES_PER_SHADE >= 2 {
            self.state.next_state = Some(self.state.fade.next_state);
        }
    }

    fn update_fade_out(&mut self, _wc: &mut WindowContext, _store: &DataStore) {
        self.state.fade.frame += 1;
        if (self.state.fade.frame + 1) / Self::FADE_OUT_FRAMES_PER_SHADE >= 3 {
            self.state.next_state = Some(self.state.fade.next_state);
        }
    }

    fn run_after_render_action(&mut self) {
        match self.state.after_render_action.take() {
            GameTestAfterRenderAction::None => {}
            GameTestAfterRenderAction::SaveToScratch { clear } => {
                self.screen.save_to_scratch();
                if clear { self.screen.clear(0x00); }
            }
        }
    }

    // ================================================
    // === RENDER
    // ================================================

    fn follow_action(&mut self, assets: &GameAssets) {
        if ! self.darkness.enabled || self.darkness.enemy_num == u16::MAX {
            let clip = &assets.char_anim.clip_rect;
            self.state.run.room_x = self.player.x + clip.w/2 - Self::WIDTH / 2;
            self.state.run.room_y = self.player.y + clip.h - 24 - (Self::HEIGHT - Self::HUD_HEIGHT) / 2;
        } else {
            let (x, y) = self.darkness.get_target_pos(assets, &self.player, &self.enemies);
            self.state.run.room_x = x - Self::WIDTH / 2;
            self.state.run.room_y = y - (Self::HEIGHT - Self::HUD_HEIGHT) / 2;
        }
    }

    fn clip_scroll(&mut self, room_size: RoomSize) {
        let height = Self::HEIGHT - Self::HUD_HEIGHT;
        if room_size.width as i32 >= Self::WIDTH {
            self.state.run.room_x = self.state.run.room_x.clamp(0, room_size.width as i32 - Self::WIDTH);
        } else {
            self.state.run.room_x = 0;
        }
        if room_size.height as i32 >= height {
            self.state.run.room_y = self.state.run.room_y.clamp(0, room_size.height as i32 - height);
        } else {
            self.state.run.room_y = 0;
        }
    }

    fn draw_screen(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
    ) {
        let min_size = Self::SCREEN_SIZE.max(ui.available_size());
        let response = ui.allocate_response(min_size, egui::Sense::click());
        let canvas_rect = response.rect;

        let zoom = (canvas_rect.width() / Self::SCREEN_SIZE.x).min(canvas_rect.height() / Self::SCREEN_SIZE.y);
        let screen_size = zoom * Self::SCREEN_SIZE;
        let screen_pos = canvas_rect.min + 0.5 * (canvas_rect.size() - screen_size);
        let screen_rect = Rect::from_min_size(screen_pos, screen_size);
        let screen_uv = Rect::from_min_size(Pos2::ZERO, Vec2::splat(1.0));

        let texture = self.screen.framebuffer.load_texture(wc.tex_man, wc.egui.ctx, TextureSlot::Opaque, true);
        egui::Image::from_texture((texture.id(), screen_size)).uv(screen_uv).paint_at(ui, screen_rect);
    }

    fn check_room_size(&self, game_assets: &GameAssets) -> bool {
        let room_size = RoomSize::from_room(game_assets.room, &game_assets.store.assets.maps);
        self.state.run.room.width == room_size.width && self.state.run.room.height == room_size.height
    }

    fn show_game(&mut self, game_assets: &mut Option<GameAssets>) -> Option<()> {
        let game_assets = game_assets.as_mut()?;

        self.player.update_draw_info(game_assets);
        for enemy in self.enemies.iter_mut() { enemy.update_draw_info(game_assets.store); }
        for bullet in self.bullets.iter_mut() { bullet.update_draw_info(game_assets.store); }
        for fx_display in self.fx_display.iter_mut() { fx_display.update_draw_info(game_assets.store); }

        let room_size = get_room_size(game_assets.room, game_assets.store);
        self.follow_action(game_assets);
        self.clip_scroll(room_size);

        let info = RenderGameRunInfo {
            room_size,
            hud_height: Self::HUD_HEIGHT,
            map_animation_step: self.map_animation_step,
            assets: game_assets,
            state: &self.state,
            player: &self.player,
            darkness: &self.darkness,
            enemies: &self.enemies,
            bullets: &self.bullets,
            fx_display: &self.fx_display,
            hud: &self.hud,
        };
        self.screen.render_game(&info);

        None
    }

    fn show_title(&mut self, store: &DataStore) {
        if let Some(info) = RenderInfo::load(&self.state, store) {
            self.screen.render_title(&info);
        } else {
            self.screen.clear(0x40);
        }
    }

    fn show_pause(&mut self, store: &DataStore) {
        if let Some(info) = RenderInfo::load(&self.state, store) {
            self.screen.render_pause(&info);
        } else {
            self.screen.clear(0x40);
        }
    }

    fn show_room_transition(&mut self, _store: &DataStore) {
        self.screen.clear(0x00);
    }

    fn show_load_game(&mut self, _store: &DataStore) {
        self.screen.clear(0x40);
    }

    fn show_fade_in(&mut self, _store: &DataStore) {
        self.screen.render_fade(self.state.fade.frame / Self::FADE_OUT_FRAMES_PER_SHADE);
    }

    fn show_fade_out(&mut self, _store: &DataStore) {
        self.screen.render_fade(2 - self.state.fade.frame / Self::FADE_OUT_FRAMES_PER_SHADE);
    }

    // ================================================
    // === SHOW
    // ================================================

    fn tick_music(&mut self, wc: &mut WindowContext, store: &DataStore) {
        if let Some(mod_data) = self.mod_state.mod_data_id.and_then(|id| store.assets.mods.get(&id)) {
            let volume = self.mod_volume * self.mod_state.volume as f32 / 256.0;
            if wc.sound_player.play_buffer_s16(&self.mod_state.sound_buffer, volume) {
                self.mod_state.player.step(mod_data, &mut self.mod_state.sound_buffer);
                for event in self.mod_state.player.get_callback_events() {
                    if let Some(effect_id) = store.game_info.mod_event_effect_ids.get(event.event as usize) &&
                         *effect_id != u16::MAX {
                             self.state.run.actions.push(GameAction::ActivateEffect { effect_id: *effect_id });
                         }
                }
            }
        }
    }

    fn load_game_assets<'a>(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        store: &'a DataStore,
    ) -> Option<GameAssets<'a>> {
        let room_id = self.room_id?;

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
                return None;
            }
        };

        if ! self.check_room_size(&game_assets) {
            self.load_room(wc, &mut game_assets);
        }
        Some(game_assets)
    }

    pub fn show(&mut self, ui: &mut egui::Ui, wc: &mut WindowContext, window_id: Option<egui::Id>, store: &DataStore) {
        self.window_has_focus = window_id.is_none_or(|window_id| wc.is_window_on_top(window_id));
        self.tick_music(wc, store);
        if let Some(next_state) = self.state.next_state {
            self.state.update_state = next_state;
        }
        let mut game_assets = self.load_game_assets(ui, wc, store);
        self.state.room_changed = false;
        if self.advance_frame_counter(wc) {
            self.controller.update(ui, wc);
            match self.state.update_state {
                GameTestState::Title => { self.update_title(wc, store); }
                GameTestState::RunGame => { self.update_game(wc, &mut game_assets); }
                GameTestState::Pause => { self.update_pause(wc, store); }
                GameTestState::RoomTransition => { self.update_room_transition(wc, store); }
                GameTestState::LoadGame => { self.update_load_game(wc, store); }
                GameTestState::FadeIn => { self.update_fade_in(wc, store); }
                GameTestState::FadeOut => { self.update_fade_out(wc, store); }
            }
        }
        match self.state.render_state.take().unwrap_or(self.state.update_state) {
            GameTestState::Title => { self.show_title(store); }
            GameTestState::RunGame => {
                if game_assets.is_some() && ! self.state.room_changed {
                    self.show_game(&mut game_assets);
                } else {
                    let mut game_assets = self.load_game_assets(ui, wc, store);
                    self.show_game(&mut game_assets);
                }
            }
            GameTestState::RoomTransition => { self.show_room_transition(store); }
            GameTestState::LoadGame => { self.show_load_game(store); }
            GameTestState::FadeIn => { self.show_fade_in(store); }
            GameTestState::FadeOut => { self.show_fade_out(store); }
            GameTestState::Pause => { self.show_pause(store); }
        }
        self.run_after_render_action();
        self.draw_screen(ui, wc);
        if self.window_has_focus {
            if self.show_game_only_toggle_frames != 0 {
                self.show_game_only_toggle_frames -= 1;
            } else if self.controller.pressed(GAMEPAD_LT) {
                *wc.show_game_only = ! *wc.show_game_only;
                self.show_game_only_toggle_frames = 10;
            }
            wc.request_game_run_repaint();
        }
    }
}
