use crate::data_store::{
    DataAssetId,
};

use super::{
    GameRunState,
};

pub struct TitleStateData {
    pub menu_item: u8,
    pub init: bool,
}

pub struct PauseStateData {
    pub init: bool,
    pub frames: u8,
    pub menu_item: u8,
}

pub struct FadeStateData {
    pub frame: u8,
    pub next_state: GameTestState,
}

pub struct RoomTransitionData {
    pub loaded: bool,
    pub dest_room_id: Option<DataAssetId>,
    pub dest_trigger_id: u16,
    pub player_dx: i32,
    pub player_dy: i32,
}

impl RoomTransitionData {
    fn new() -> Self {
        RoomTransitionData {
            loaded: false,
            dest_room_id: None,
            dest_trigger_id: u16::MAX,
            player_dx: 0,
            player_dy: 0,
        }
    }
}

pub struct LoadGameData {
    pub game_slot: Option<u8>,
}

#[derive(Clone, Copy, Debug)]
pub enum GameTestFade {
    None,
    FadeIn,
    FadeOut { from_state: Option<GameTestState> },
}

#[derive(Clone, Copy, Debug)]
pub enum GameTestState {
    Title,
    RunGame,
    Pause,
    RoomTransition,
    LoadGame,
    FadeOut,
    FadeIn,
}

#[derive(Clone, Copy, Debug)]
pub enum GameTestAfterRenderAction {
    None,
    SaveToScratch { clear: bool },
}

impl GameTestAfterRenderAction {
    pub fn take(&mut self) -> Self {
        let v = *self;
        *self = GameTestAfterRenderAction::None;
        v
    }
}

pub struct GameTestStateData {
    pub run: GameRunState,
    pub title: TitleStateData,
    pub pause: PauseStateData,
    pub fade: FadeStateData,
    pub room_transition: RoomTransitionData,
    pub load_game: LoadGameData,
    pub update_state: GameTestState,
    pub render_state: Option<GameTestState>,
    pub next_state: Option<GameTestState>,
    pub after_render_action: GameTestAfterRenderAction,
    pub room_changed: bool,
}

impl GameTestStateData {
    pub fn new() -> Self {
        GameTestStateData {
            update_state: GameTestState::Title,
            render_state: None,
            next_state: None,
            room_changed: false,
            after_render_action: GameTestAfterRenderAction::None,
            run: GameRunState::new(),
            title: TitleStateData { menu_item: 0, init: false },
            pause: PauseStateData { menu_item: 0, init: false, frames: 0 },
            room_transition: RoomTransitionData::new(),
            load_game: LoadGameData { game_slot: None },
            fade: FadeStateData { frame: 0, next_state: GameTestState::Title },
        }
    }

    fn set_next_state(&mut self, state: GameTestState, fade: GameTestFade) {
        match fade {
            GameTestFade::None => { self.next_state = Some(state); }
            GameTestFade::FadeIn => { self.enter_fade_in(state); }
            GameTestFade::FadeOut { from_state } => { self.enter_fade_out(state, from_state); }
        }
    }

    pub fn enter_title(&mut self, fade: GameTestFade) {
        self.set_next_state(GameTestState::Title, fade);
        self.title.init = false;
        self.title.menu_item = 0;
    }

    pub fn enter_pause(&mut self) {
        self.next_state = Some(GameTestState::Pause);
        self.after_render_action = GameTestAfterRenderAction::SaveToScratch { clear: false };
        self.pause.init = false;
        self.pause.menu_item = 0;
    }

    pub fn enter_run_game(&mut self, fade: GameTestFade) {
        self.set_next_state(GameTestState::RunGame, fade);
    }

    pub fn enter_room_transition(&mut self, room_transition: RoomTransitionData) {
        self.enter_fade_out(GameTestState::RoomTransition, None);
        self.room_transition = room_transition;
    }

    pub fn enter_load_game(&mut self, game_slot: Option<u8>, fade: GameTestFade) {
        self.set_next_state(GameTestState::LoadGame, fade);
        self.load_game.game_slot = game_slot;
    }

    pub fn enter_fade_in(&mut self, next_state: GameTestState) {
        self.next_state = Some(GameTestState::FadeIn);
        self.fade.next_state = next_state;
        self.render_state = Some(next_state);
        self.after_render_action = GameTestAfterRenderAction::SaveToScratch { clear: true };
        self.fade.frame = 0;
    }

    pub fn enter_fade_out(&mut self, next_state: GameTestState, from_state: Option<GameTestState>) {
        self.next_state = Some(GameTestState::FadeOut);
        self.render_state = from_state;
        self.after_render_action = GameTestAfterRenderAction::SaveToScratch { clear: false };
        self.fade.next_state = next_state;
        self.fade.frame = 0;
    }
}
