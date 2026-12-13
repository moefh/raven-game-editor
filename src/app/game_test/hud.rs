use crate::data_store::{
    DataAssetId,
};
use crate::image::{
    colors,
};

use super::{
    draw_sprite,
    GameTest,
    GameState,
    GameAssets,
    DrawInfo,
    Player,
};
use super::super::{
    WindowContext,
};
use super::super::editors::{
    FontPainter,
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

    /*
    fn find_sprite(name: &str, store: &DataStore) -> Option<DataAssetId> {
        store.assets.sprites
            .iter()
            .find(|s| s.asset.name == name)
            .map(|spr| spr.asset.id)
    }
    */

    pub fn load_asset_ids(&mut self, game_assets: &GameAssets) {
        self.health_meter_sprite_id = Some(game_assets.player_char.hud_health_meter_sprite_id);
        self.health_tanks_sprite_id = Some(game_assets.player_char.hud_health_tanks_sprite_id);
    }

    fn draw_rect(
        ui: &mut egui::Ui,
        x: i16,
        y: i16,
        width: i16,
        height: i16,
        color: u8,
        draw_info: &DrawInfo,
    ) {
        let rect = egui::Rect::from_min_size(
            draw_info.pos + draw_info.zoom * egui::Vec2::new(x as f32, y as f32),
            draw_info.zoom * egui::Vec2::new(width as f32, height as f32),
        );
        ui.painter().rect_filled(rect, egui::CornerRadius::ZERO, colors::color_to_rgb(color));
    }

    fn draw_health(
        &self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        _game_state: &GameState,
        game_assets: &GameAssets,
        player: &Player,
        draw_info: &DrawInfo,
    ) {
        let health_x = 2;
        let health_y = 0;
        let cup_amount = (player.health & 0x7f) as i16;
        let num_cups = (player.health >> 7) as i16;
        let max_cups = (player.max_health >> 7) as i16 - 1;
        let (cup_amount, num_cups) = if cup_amount != 0 || num_cups == 0 { (cup_amount, num_cups) } else {
            (0x7f, num_cups-1)
        };
        if cup_amount != 0 {
            let health_bar_h = ((cup_amount + 1) >> 3).clamp(1, 16);
            let health_bar_y = (16 - health_bar_h).clamp(0, 16) + 8;
            Self::draw_rect(ui, health_x, health_y + health_bar_y, 32, health_bar_h, 0x07, draw_info);
        }
        if let Some(sprite) = self.health_meter_sprite_id.and_then(|id| game_assets.store.assets.sprites.get(&id)) {
            draw_sprite(ui, wc, sprite, 0, health_x, health_y, draw_info);
        }
        if let Some(sprite) = self.health_tanks_sprite_id.and_then(|id| game_assets.store.assets.sprites.get(&id)) {
            for tank in 0..max_cups {
                let tank_x = 32 + 16 * (tank / 2) + health_x + 2;
                let tank_y = 16 - 10 * (tank % 2) + health_y;
                let frame = if tank < num_cups { 1 } else { 0 };
                draw_sprite(ui, wc, sprite, frame, tank_x, tank_y, draw_info);
            }
        }
    }

    fn draw_weapon(
        &self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        _game_state: &GameState,
        game_assets: &GameAssets,
        player: &Player,
        draw_info: &DrawInfo,
    ) {
        let weapon_x = GameTest::WIDTH as i16 - 64 - 4;
        let weapon_y = 0;
        if let Some(sprite) = game_assets.store.assets.sprites.get(&game_assets.player_char.hud_weapons_sprite_id) {
            if let Some(suit) = game_assets.player_char.suits.get(player.suit_index) &&
                let Some(weapon_index) = suit.weapon_indices.get(player.suit_weapon_index) &&
                *weapon_index != 0xff &&
                let Some(weapon) = game_assets.player_char.weapons.get(*weapon_index as usize) {
                    draw_sprite(ui, wc, sprite, *weapon_index as u32 + 1, weapon_x, weapon_y, draw_info);
                    if weapon.bullet.ammo_pickup_id != u16::MAX && let Some(ammo) = player.ammo.get(*weapon_index as usize) {
                        let ammo = format!("{}", ammo);
                        let font = game_assets.hud_font;
                        let pos = draw_info.pos + draw_info.zoom * egui::Vec2::new(
                            weapon_x as f32 + 28.0 - (font.width as usize * ammo.len()) as f32,
                            weapon_y as f32 + 28.0 - font.height as f32,
                        );
                        let font_h = draw_info.zoom * game_assets.hud_font.height as f32;
                        font.paint_string(ui, wc, &ammo, pos, font_h, egui::Color32::WHITE);
                    }
                } else {
                    draw_sprite(ui, wc, sprite, 0, weapon_x, weapon_y, draw_info);
                }
        }
    }

    fn draw_suit(
        &self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        _game_state: &GameState,
        game_assets: &GameAssets,
        player: &Player,
        draw_info: &DrawInfo,
    ) {
        let suit_x = GameTest::WIDTH as i16 - 32 - 2;
        let suit_y = 0;
        if let Some(sprite) = game_assets.store.assets.sprites.get(&game_assets.player_char.hud_suits_sprite_id) {
            draw_sprite(ui, wc, sprite, player.suit_index as u32, suit_x, suit_y, draw_info);
        }
    }

    pub fn draw(
        &self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        game_state: &GameState,
        game_assets: &GameAssets,
        player: &Player,
        draw_info: &DrawInfo,
    ) {
        let header_rect = egui::Rect::from_min_size(
            draw_info.pos,
            draw_info.zoom * egui::Vec2::new(GameTest::WIDTH as f32, GameTest::HUD_HEIGHT as f32),
        );
        ui.painter().rect_filled(header_rect, egui::CornerRadius::ZERO, egui::Color32::from_rgb(0, 0, 0));
        if ! game_state.hud_disabled {
            self.draw_health(ui, wc, game_state, game_assets, player, draw_info);
            self.draw_weapon(ui, wc, game_state, game_assets, player, draw_info);
            self.draw_suit(ui, wc, game_state, game_assets, player, draw_info);
        }
    }
}
