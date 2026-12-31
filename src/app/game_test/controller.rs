use crate::data_store::{
    DataStore,
    PlayerChar,
    Sprite,
};
pub use crate::platform::gamepad_buttons::{*};

use super::WindowContext;

pub const START_BUTTON: u32 = GAMEPAD_START;
pub const JUMP_BUTTON: u32 = GAMEPAD_SNES_B;
pub const SHOOT_BUTTON: u32 = GAMEPAD_SNES_A;
pub const INTERACT_BUTTON: u32 = GAMEPAD_SNES_X;

pub const ALT_BUTTON: u32 = GAMEPAD_LB;
pub const ALT_CYCLE_SUIT_BUTTON: u32 = GAMEPAD_SNES_X;
pub const ALT_CYCLE_WEAPON_BUTTON: u32 = GAMEPAD_SNES_A;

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

    pub fn get_sprite<'a>(self, player_char: &PlayerChar, store: &'a DataStore) -> Option<&'a Sprite> {
        let sprite_id = match self {
            Self::Nintendo => { player_char.msg_nintendo_gamepad_sprite_id }
            Self::Keyboard => { player_char.msg_keyboard_gamepad_sprite_id }
            Self::Playstation => { player_char.msg_psx_gamepad_sprite_id }
            Self::XBox => { player_char.msg_xbox_gamepad_sprite_id }
        };
        store.assets.sprites.get(&sprite_id)
    }
}

pub struct Controller {
    cur: u32,
    old: u32,
}

impl Controller {
    pub fn new() -> Self {
        Controller {
            cur: 0,
            old: 0,
        }
    }

    fn read_keyboard(&mut self, ui: &mut egui::Ui) {
        ui.input(|i| {
            self.cur = GAMEPAD_NONE |
                if i.key_down(egui::Key::ShiftLeft) { GAMEPAD_LB } else { 0 } |
                if i.key_down(egui::Key::ShiftRight) { GAMEPAD_LB } else { 0 } |
                if i.key_down(egui::Key::W) { GAMEPAD_UP } else { 0 } |
                if i.key_down(egui::Key::S) { GAMEPAD_DOWN } else { 0 } |
                if i.key_down(egui::Key::A) { GAMEPAD_LEFT } else { 0 } |
                if i.key_down(egui::Key::D) { GAMEPAD_RIGHT } else { 0 } |
                if i.key_down(egui::Key::ArrowUp) { GAMEPAD_UP } else { 0 } |
                if i.key_down(egui::Key::ArrowDown) { GAMEPAD_DOWN } else { 0 } |
                if i.key_down(egui::Key::ArrowLeft) { GAMEPAD_LEFT } else { 0 } |
                if i.key_down(egui::Key::ArrowRight) { GAMEPAD_RIGHT } else { 0 } |
                if i.key_down(egui::Key::Space) { GAMEPAD_SNES_B } else { 0 } |
                if i.key_down(egui::Key::Z) { GAMEPAD_SNES_A } else { 0 } |
                if i.key_down(egui::Key::X) { GAMEPAD_SNES_Y } else { 0 } |
                if i.key_down(egui::Key::C) { GAMEPAD_SNES_X } else { 0 } |
                if i.key_down(egui::Key::Escape) { GAMEPAD_START } else { 0 } |
                if i.key_down(egui::Key::Tab) { GAMEPAD_LT } else { 0 };
        });
    }

    fn read_gamepads(&mut self, wc: &mut WindowContext) {
        wc.gamepad_manager.update(&wc.settings.gamepad_mappings);
        for gp in wc.gamepad_manager.gamepads() {
            self.cur |= gp.cur;
        }
    }

    pub fn update(&mut self, ui: &mut egui::Ui, wc: &mut WindowContext) {
        self.old = self.cur;
        self.read_keyboard(ui);
        self.read_gamepads(wc);
    }

    pub fn held(&self, buttons: u32) -> bool {
        (self.cur & buttons) != 0
    }

    pub fn pressed(&self, buttons: u32) -> bool {
        (self.old & buttons) == 0 && (self.cur & buttons) != 0
    }
}
