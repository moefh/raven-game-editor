pub use crate::platform::gamepad_buttons::{*};

use super::WindowContext;

pub const JUMP_BUTTON: u32 = GAMEPAD_SNES_B;
pub const SHOOT_BUTTON: u32 = GAMEPAD_SNES_A;
pub const INTERACT_BUTTON: u32 = GAMEPAD_SNES_X;

pub const ALT_BUTTON: u32 = GAMEPAD_LB;
pub const ALT_CYCLE_SUIT_BUTTON: u32 = GAMEPAD_SNES_X;
pub const ALT_CYCLE_WEAPON_BUTTON: u32 = GAMEPAD_SNES_A;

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
                if i.key_down(egui::Key::Num1) { GAMEPAD_LB } else { 0 } |
                if i.key_down(egui::Key::Num2) { GAMEPAD_LT } else { 0 } |
                if i.key_down(egui::Key::Num3) { GAMEPAD_RT } else { 0 } |
                if i.key_down(egui::Key::Num4) { GAMEPAD_RB } else { 0 } |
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
                if i.key_down(egui::Key::C) { GAMEPAD_SNES_X } else { 0 };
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
