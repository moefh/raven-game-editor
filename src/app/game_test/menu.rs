use super::controller::{*};

pub struct GameMenu<'a> {
    pub top: i32,
    pub width: i32,
    pub height: i32,
    pub items: &'a [&'a str],
}

pub const MENU_TITLE: GameMenu = GameMenu {
    top: 90,
    width: 100,
    height: 10+3*12,
    items: &[
        "New Game",
        "Load Game",
        "Test Room",
    ],
};

pub const MENU_PAUSE: GameMenu = GameMenu {
    top: 32,
    width: 110,
    height: 10+4*12,
    items: &[
        "Continue",
        "Load Game",
        "Save Game",
        "Quit to Title",
    ],
};

pub fn control_menu_arrows(controller: &Controller, cur_option: &mut u8, num_options: usize) -> bool {
    if controller.pressed(GAMEPAD_UP) {
        *cur_option = if *cur_option == 0 {
            (num_options as u8).saturating_sub(1)
        } else {
            *cur_option - 1
        };
        false
    } else if controller.pressed(GAMEPAD_DOWN) {
        *cur_option = if (*cur_option + 1) as usize == num_options {
            0
        } else {
            cur_option.saturating_add(1)
        };
        false
    } else {
        controller.pressed(JUMP_BUTTON) ||
            controller.pressed(SHOOT_BUTTON) ||
            controller.pressed(INTERACT_BUTTON)
    }
}
