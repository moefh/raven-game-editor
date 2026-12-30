use crate::misc::IMAGES;
use crate::data_store::{
    self,
    DataStore,
    DataAssetId,
};

use super::{
    AppWindowBase,
    AppWindowAction,
    WindowContext,
};
use super::super::{
    get_setting_zoom,
    EditorAction,
    GameTest,
    GameTestGamepadType,
};
use super::super::editors::widgets::{
    SoundVolumePopupWidget,
};

pub struct GameTestWindow {
    pub base: AppWindowBase,
    display: GameTestDisplay,
}

impl GameTestWindow {
    pub fn new(base: AppWindowBase) -> Self {
        GameTestWindow {
            base,
            display: GameTestDisplay::new(),
        }
    }

    pub fn clear(&mut self) {
        self.display.clear();
    }

    pub fn open(&mut self, ctx: &egui::Context) {
        self.base.open = true;
        if self.base.open {
            self.base.bring_to_top(ctx);
        }
    }

    pub fn show(&mut self, wc: &mut WindowContext, store: &DataStore, game_test: &mut GameTest) -> AppWindowAction {
        let default_zoom = get_setting_zoom(wc.settings.game_runner_default_zoom);
        let default_size = GameTest::SCREEN_SIZE * default_zoom + egui::Vec2::new(18.0, 80.0);
        let default_rect = self.base.default_rect(wc, default_size.x, default_size.y);
        self.base.show_window(wc, default_rect, [340.0, 320.0], |ui, wc, base| {
            let action = base.show_title_bar(ui, Some(IMAGES.pico), "Game Test");
            self.display.show(ui, wc, Some(base.id), store, game_test);
            action
        })
    }
}

struct GameTestDisplay {
    sfx_volume_popup: SoundVolumePopupWidget,
    mod_volume_popup: SoundVolumePopupWidget,
    sorted_room_ids: Vec<DataAssetId>,
}

impl GameTestDisplay {
    fn new() -> Self {
        GameTestDisplay {
            sfx_volume_popup: SoundVolumePopupWidget::new(egui::Id::unique("game_test_sfx_volume")),
            mod_volume_popup: SoundVolumePopupWidget::new(egui::Id::unique("game_test_mod_volume")),
            sorted_room_ids: Vec::new(),
        }
    }

    fn clear(&mut self) {
        self.sorted_room_ids.clear();
    }

    fn sort_ids(&mut self, store: &DataStore) {
        if self.sorted_room_ids.len() != store.asset_ids.rooms.len() {
            store.asset_ids.rooms.copy_to(&mut self.sorted_room_ids);
            data_store::utils::sort_asset_ids_by_name(&mut self.sorted_room_ids, &store.assets.rooms);
        }
    }

    fn show_room_combo(&mut self, ui: &mut egui::Ui, wc: &mut WindowContext, store: &DataStore, game_test: &mut GameTest) {
        let cur_room_name = if let Some(room) = game_test.room_id.and_then(|room_id| store.assets.rooms.get(&room_id)) {
            &room.asset.name
        } else {
            "--"
        };
        let mut sel_room_id = game_test.room_id;
        egui::ComboBox::from_id_salt("game_runner_toolbar_room_combo")
            .selected_text(cur_room_name)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut sel_room_id, None, "--");
                for room_id in self.sorted_room_ids.iter() {
                    if let Some(room) = store.assets.rooms.get(room_id) {
                        ui.selectable_value(&mut sel_room_id, Some(room.asset.id), &room.asset.name);
                    }
                }
            });
        if game_test.room_id != sel_room_id {
            game_test.set_room(wc, sel_room_id, store);
        }
    }

    fn show_toolbar(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        store: &DataStore,
        game_test: &mut GameTest,
    ) {
        egui::Panel::top("game_runner_toolbar").show(ui, |ui| {
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                ui.label("Room:");
                self.show_room_combo(ui, wc, store, game_test);

                if ui.add_enabled(
                    game_test.room_id.is_some(),
                    egui::Button::image(IMAGES.reload)
                ).on_hover_text("Restart room").clicked() {
                    game_test.set_room(wc, game_test.room_id, store);
                }

                ui.separator();

                if ui.add(
                    egui::Button::image(IMAGES.table)
                ).on_hover_text("Open game state").clicked() {
                    wc.editor_actions.push(EditorAction::OpenGameRunnerState{});
                }

                let sfx_vol_resp = ui.add(
                    egui::Button::image(if game_test.sfx_volume == 0.0 { IMAGES.sfx_disabled } else { IMAGES.sfx })
                ).on_hover_text("Sfx volume");
                self.sfx_volume_popup.show(&sfx_vol_resp, &mut game_test.sfx_volume);

                let mod_vol_resp = ui.add(
                    egui::Button::image(IMAGES.mod_data)
                ).on_hover_text("MOD volume");
                self.mod_volume_popup.show(&mod_vol_resp, &mut game_test.mod_volume);

                ui.separator();

                ui.label("Buttons:");
                egui::ComboBox::from_id_salt("game_runner_gamepad_type_combo")
                    .selected_text(game_test.gamepad_type.text())
                    .show_ui(ui, |ui| {
                        for item in GameTestGamepadType::items() {
                            ui.selectable_value(&mut game_test.gamepad_type, item, item.text());
                        }
                    });
            });
            ui.add_space(0.0);
        });
    }

    fn show(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        window_id: Option<egui::Id>,
        store: &DataStore,
        game_test: &mut GameTest,
    ) {
        self.sort_ids(store);
        self.show_toolbar(ui, wc, store, game_test);

        egui::CentralPanel::default().show(ui, |ui| {
            game_test.show(ui, wc, window_id, store);
        });
    }
}
