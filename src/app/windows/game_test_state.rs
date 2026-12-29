use crate::misc::IMAGES;

use super::{
    AppWindowBase,
    AppWindowAction,
};
use super::super::{
    get_setting_zoom,
    DataStore,
    WindowContext,
    GameTest,
};

pub struct GameTestStateWindow {
    pub base: AppWindowBase,
    display: GameTestStateDisplay,
}

impl GameTestStateWindow {
    pub fn new(base: AppWindowBase) -> Self {
        GameTestStateWindow {
            base,
            display: GameTestStateDisplay::new(),
        }
    }

    pub fn clear(&mut self) {
    }

    pub fn open(&mut self, ctx: &egui::Context) {
        self.base.open = true;
        if self.base.open {
            self.base.bring_to_top(ctx);
        }
    }

    pub fn show(&mut self, wc: &mut WindowContext, store: &mut DataStore, game_test: &mut GameTest) -> AppWindowAction {
        let default_zoom = get_setting_zoom(wc.settings.game_runner_default_zoom);
        let default_size = egui::Vec2::new(
            390.0,
            GameTest::SCREEN_SIZE.y * default_zoom + 80.0,
        );
        let default_rect = egui::Rect::from_min_size(
            egui::Pos2::new(wc.window_space.max.x - default_size.x - 10.0, wc.window_space.min.y + 10.0),
            default_size
        );
        self.base.show_window(wc, default_rect, default_size, |ui, wc, base| {
            let action = base.show_title_bar(ui, Some(IMAGES.pico), "Game Test State");
            self.display.show(ui, wc, store, game_test);
            action
        })
    }
}

#[derive(Clone, Copy, PartialEq)]
enum StateTab {
    Info,
    Effects,
    Collectables,
    Upgrades,
    ModEvents,
}

impl StateTab {
    fn name(self) -> &'static str {
        match self {
            StateTab::Info => { "Info" }
            StateTab::Effects => { "Effects" }
            StateTab::Collectables => { "Collectables" }
            StateTab::Upgrades => { "Upgrades" }
            StateTab::ModEvents => { "MOD" }
        }
    }
}

struct GameTestStateDisplay {
    id_grid_info: String,
    id_grid_mod_events: String,
    selected_tab: StateTab,
}

impl GameTestStateDisplay {
    pub fn new() -> Self {
        GameTestStateDisplay {
            id_grid_info: String::from("game_test_state_grid_panel_info"),
            id_grid_mod_events: String::from("game_test_state_grid_panel_mod_events"),
            selected_tab: StateTab::Info,
        }
    }

    fn show_info(&mut self, ui: &mut egui::Ui, _wc: &mut WindowContext, _store: &mut DataStore, _game_test: &mut GameTest) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_space(8.0);
            ui.heading("Game Controls");
            ui.add_space(12.0);
            egui::Grid::new(&self.id_grid_info)
                .num_columns(3)
                .spacing([16.0, 1.0])
                .show(ui, |ui| {
                    ui.label("Action");
                    ui.label("Keyboard");
                    ui.label("Controller");
                    ui.end_row();

                    ui.separator();
                    ui.separator();
                    ui.separator();
                    ui.end_row();

                    ui.label("Jump");
                    ui.label("Space");
                    ui.label("X");
                    ui.end_row();

                    ui.label("Interact/Skip cutscene");
                    ui.label("C");
                    ui.label("Triangle");
                    ui.end_row();

                    ui.label("Shoot");
                    ui.label("Z");
                    ui.label("Circle");
                    ui.end_row();

                    ui.label("Switch suit");
                    ui.label("Shift+C");
                    ui.label("L1+Triangle");
                    ui.end_row();

                    ui.label("Switch weapon");
                    ui.label("Shift+Z");
                    ui.label("L1+Circle");
                    ui.end_row();

                    ui.separator();
                    ui.separator();
                    ui.separator();
                    ui.end_row();
                });
        });
    }

    fn show_effects(&mut self, ui: &mut egui::Ui, _wc: &mut WindowContext, store: &mut DataStore, game_test: &mut GameTest) {
        egui::CentralPanel::default().show(ui, |ui| {
            for &effect_id in &game_test.state.run.activated_effect_ids {
                if let Some(effect_name) = store.tables.effect.names.get(effect_id as usize) {
                    ui.label(format!("{}: {}", effect_id, effect_name));
                }
            }
        });
    }

    fn show_collectables(&mut self, ui: &mut egui::Ui, _wc: &mut WindowContext, store: &mut DataStore, game_test: &mut GameTest) {
        egui::CentralPanel::default().show(ui, |ui| {
            for &item_id in &game_test.state.run.acquired_collectable_ids {
                if let Some(item) = store.tables.collectable.items.get(item_id as usize) {
                    ui.label(format!("{}: {}", item_id, item.name));
                }
            }
        });
    }

    fn show_upgrades(&mut self, ui: &mut egui::Ui, _wc: &mut WindowContext, store: &mut DataStore, game_test: &mut GameTest) {
        egui::CentralPanel::default().show(ui, |ui| {
            for &item_id in &game_test.state.run.acquired_upgrade_ids {
                if let Some(item) = store.tables.upgrade.items.get(item_id as usize) {
                    ui.label(format!("{}: {}", item_id, item.name));
                }
            }
        });
    }

    fn show_mod_events(&mut self, ui: &mut egui::Ui, _wc: &mut WindowContext, store: &mut DataStore, game_test: &mut GameTest) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.label("Activate effect for MOD event:");
            egui::Grid::new(&self.id_grid_mod_events)
                .num_columns(4)
                .spacing([1.0, 1.0])
                .show(ui, |ui| {
                    for (index, &effect_id) in store.game_info.mod_event_effect_ids.iter().enumerate() {
                        if ui.add_enabled(
                            effect_id != 0xffff,
                            egui::Button::new(format!("{:02x}", index))
                        ).clicked() {
                            game_test.activate_effect(effect_id);
                        }
                        if index % 4 == 3 {
                            ui.end_row();
                        }
                    }
                });
        });
    }

    pub fn show(&mut self, ui: &mut egui::Ui, wc: &mut WindowContext, store: &mut DataStore, game_test: &mut GameTest) {
        egui::Panel::top("game_state_toolbar").show(ui, |ui| {
            ui.add_space(2.0);
            ui.horizontal_wrapped(|ui| {
                for tab in [
                    StateTab::Info,
                    StateTab::Effects,
                    StateTab::Collectables,
                    StateTab::Upgrades,
                    StateTab::ModEvents,
                ] {
                    if ui.selectable_label(self.selected_tab == tab, tab.name()).clicked() {
                        self.selected_tab = tab;
                    }
                }
            });
        });

        match self.selected_tab {
            StateTab::Info => { self.show_info(ui, wc, store, game_test); }
            StateTab::Effects => { self.show_effects(ui, wc, store, game_test); }
            StateTab::Collectables => { self.show_collectables(ui, wc, store, game_test); }
            StateTab::Upgrades => { self.show_upgrades(ui, wc, store, game_test); }
            StateTab::ModEvents => { self.show_mod_events(ui, wc, store, game_test); }
        }
    }
}
