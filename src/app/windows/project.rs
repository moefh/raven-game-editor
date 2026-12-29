use crate::misc::IMAGES;
use crate::data_store::{
    self,
    DataStore,
    DataAssetId,
    DataAssetList,
    GenericAsset,
};

use super::{
    AppWindowBase,
    AppWindowAction,
};
use super::super::{
    WindowContext,
};
use super::super::editors::{
    DataTableItemEditor,
};

pub struct ProjectWindow {
    pub base: AppWindowBase,
    editor: Editor,
}

impl ProjectWindow {
    pub fn new(base: AppWindowBase) -> Self {
        ProjectWindow {
            base,
            editor: Editor::new(),
        }
    }

    pub fn clear(&mut self) {
        self.editor.clear();
    }

    pub fn open(&mut self, ctx: &egui::Context) {
        self.base.open = true;
        if self.base.open {
            self.base.bring_to_top(ctx);
        }
    }

    pub fn show(&mut self, wc: &mut WindowContext, store: &mut DataStore) -> AppWindowAction {
        let default_rect = self.base.default_rect(wc, 500.0, 300.0);
        self.base.show_window(wc, default_rect, [400.0, 150.0], |ui, wc, base| {
            let action = base.show_title_bar(ui, Some(IMAGES.properties), "Project Properties");
            self.editor.show(ui, wc, store);
            action
        })
    }
}

#[derive(Clone, Copy, PartialEq)]
enum EditorTab {
    Data,
    Assets,
    Effects,
    Misc,
}

impl EditorTab {
    fn name(self) -> &'static str {
        match self {
            EditorTab::Data => { "Data" }
            EditorTab::Assets => { "Assets" }
            EditorTab::Effects => { "Effects" }
            EditorTab::Misc => { "Misc" }
        }
    }
}

struct Editor {
    mod_effect_combo_ids: [String; 16],
    selected_tab: EditorTab,
    data_table_item_editor: DataTableItemEditor,
    sorted_pal_sprite_ids: Vec<DataAssetId>,
    sorted_mod_data_ids: Vec<DataAssetId>,
    sorted_player_char_ids: Vec<DataAssetId>,
    sorted_world_ids: Vec<DataAssetId>,
    sorted_room_ids: Vec<DataAssetId>,
    sorted_font_ids: Vec<DataAssetId>,
}

impl Editor {
    const VGA_SYNC_BITS_OPTIONS: &[&str] = &[
        "0x00 (00)",
        "0x40 (01)",
        "0x80 (10)",
        "0xc0 (11)",
    ];

    pub fn new() -> Self {
        Editor {
            mod_effect_combo_ids: std::array::from_fn(|i| format!("project_prop_mod_event_effect_id_{}", i)),
            selected_tab: EditorTab::Data,
            data_table_item_editor: DataTableItemEditor::new(),
            sorted_pal_sprite_ids: Vec::new(),
            sorted_mod_data_ids: Vec::new(),
            sorted_player_char_ids: Vec::new(),
            sorted_world_ids: Vec::new(),
            sorted_room_ids: Vec::new(),
            sorted_font_ids: Vec::new(),
        }
    }

    fn clear(&mut self) {
        self.clear_sorted_ids();
    }

    fn clear_sorted_ids(&mut self) {
        self.sorted_pal_sprite_ids.clear();
        self.sorted_mod_data_ids.clear();
        self.sorted_player_char_ids.clear();
        self.sorted_world_ids.clear();
        self.sorted_room_ids.clear();
        self.sorted_font_ids.clear();
    }

    fn sort_ids(&mut self, store: &DataStore) {
        self.data_table_item_editor.sort_indices(&store.tables);

        if self.sorted_pal_sprite_ids.len() != store.asset_ids.pal_sprites.len() ||
            self.sorted_mod_data_ids.len() != store.asset_ids.mods.len() ||
            self.sorted_player_char_ids.len() != store.asset_ids.player_chars.len() ||
            self.sorted_world_ids.len() != store.asset_ids.worlds.len() ||
            self.sorted_room_ids.len() != store.asset_ids.rooms.len() ||
            self.sorted_font_ids.len() != store.asset_ids.fonts.len() {
                self.clear_sorted_ids();
            }

        if self.sorted_pal_sprite_ids.is_empty() {
            store.asset_ids.pal_sprites.copy_to(&mut self.sorted_pal_sprite_ids);
            data_store::utils::sort_asset_ids_by_name(&mut self.sorted_pal_sprite_ids, &store.assets.pal_sprites);
        }
        if self.sorted_mod_data_ids.is_empty() {
            store.asset_ids.mods.copy_to(&mut self.sorted_mod_data_ids);
            data_store::utils::sort_asset_ids_by_name(&mut self.sorted_mod_data_ids, &store.assets.mods);
        }
        if self.sorted_player_char_ids.is_empty() {
            store.asset_ids.player_chars.copy_to(&mut self.sorted_player_char_ids);
            data_store::utils::sort_asset_ids_by_name(&mut self.sorted_player_char_ids, &store.assets.player_chars);
        }
        if self.sorted_world_ids.is_empty() {
            store.asset_ids.worlds.copy_to(&mut self.sorted_world_ids);
            data_store::utils::sort_asset_ids_by_name(&mut self.sorted_world_ids, &store.assets.worlds);
        }
        if self.sorted_room_ids.is_empty() {
            store.asset_ids.rooms.copy_to(&mut self.sorted_room_ids);
            data_store::utils::sort_asset_ids_by_name(&mut self.sorted_room_ids, &store.assets.rooms);
        }
        if self.sorted_font_ids.is_empty() {
            store.asset_ids.fonts.copy_to(&mut self.sorted_font_ids);
            data_store::utils::sort_asset_ids_by_name(&mut self.sorted_font_ids, &store.assets.fonts);
        }
    }

    fn show_optional_asset_id_editor<A: GenericAsset>(
        ui: &mut egui::Ui,
        combo_id: &str,
        assets: &DataAssetList<A>,
        sorted_ids: &[DataAssetId],
        asset_id: &mut Option<DataAssetId>
    ) {
        let cur_name = match asset_id.and_then(|asset_id| assets.get(&asset_id)) {
            Some(asset) => { &asset.asset().name }
            None => { "<none>" }
        };
        egui::ComboBox::from_id_salt(combo_id)
            .selected_text(cur_name)
            .show_ui(ui, |ui| {
                ui.selectable_value(asset_id, None, "<none>");
                for id in sorted_ids {
                    if let Some(asset) = assets.get(id) {
                        ui.selectable_value(asset_id, Some(*id), &asset.asset().name);
                    }
                }
            });
    }

    fn show_data_tab(&self, ui: &mut egui::Ui, wc: &mut WindowContext, store: &mut DataStore) {
        egui::Grid::new("project_properties_data_grid")
            .num_columns(2)
            .spacing([8.0, 2.0])
            .show(ui, |ui| {
                // prefix
                ui.label("Prefix:");
                ui.add_sized([150.0, ui.available_height()], egui::TextEdit::singleline(&mut store.project_prefix));
                ui.end_row();

                // colors (bits per pixel, sync bits)
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.label("Colors:");
                });
                ui.vertical(|ui| {
                    let old_bits_per_pixel = store.vga_bits_per_pixel;
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut store.vga_bits_per_pixel, 8, "256 (8 bits)");
                    });
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut store.vga_bits_per_pixel, 6, "64 (6 bits) with sync bits:");
                        ui.add_enabled_ui(store.vga_bits_per_pixel == 6, |ui| {
                            egui::ComboBox::from_id_salt("project_properties_vga_sync_bits_combo")
                                .selected_text(Self::VGA_SYNC_BITS_OPTIONS[((store.vga_sync_bits >> 6) & 0x3) as usize])
                                .width(50.0)
                                .show_ui(ui, |ui| {
                                    for i in 0..4 {
                                        ui.selectable_value(
                                            &mut store.vga_sync_bits,
                                            i<<6,
                                            Self::VGA_SYNC_BITS_OPTIONS[i as usize],
                                        );
                                    }
                                });
                        });
                    });
                    if old_bits_per_pixel != store.vga_bits_per_pixel {
                        wc.tex_man.set_bits_per_pixel(store.vga_bits_per_pixel);
                    }
                });
                ui.end_row();
            });
    }

    fn show_assets_tab(&self, ui: &mut egui::Ui, _wc: &mut WindowContext, store: &mut DataStore) {
        egui::Grid::new("project_properties_assets_grid")
            .num_columns(2)
            .spacing([8.0, 2.0])
            .show(ui, |ui| {
                ui.label("Menu Font:");
                Self::show_optional_asset_id_editor(
                    ui,
                    "project_prop_menu_font_id",
                    &store.assets.fonts,
                    &self.sorted_font_ids,
                    &mut store.game_info.menu_font_id,
                );
                ui.end_row();

                ui.label("Title Pal Sprite:");
                Self::show_optional_asset_id_editor(
                    ui,
                    "project_prop_title_pal_sprite_id",
                    &store.assets.pal_sprites,
                    &self.sorted_pal_sprite_ids,
                    &mut store.game_info.title_pal_sprite_id,
                );
                ui.end_row();

                ui.label("Title MOD:");
                Self::show_optional_asset_id_editor(
                    ui,
                    "project_prop_title_mod_data_id",
                    &store.assets.mods,
                    &self.sorted_mod_data_ids,
                    &mut store.game_info.title_mod_data_id,
                );
                ui.end_row();

                ui.label("Player Character:");
                Self::show_optional_asset_id_editor(
                    ui,
                    "project_prop_player_char_id",
                    &store.assets.player_chars,
                    &self.sorted_player_char_ids,
                    &mut store.game_info.player_char_id,
                );
                ui.end_row();

                ui.label("Starting World:");
                Self::show_optional_asset_id_editor(
                    ui,
                    "project_prop_start_world_id",
                    &store.assets.worlds,
                    &self.sorted_world_ids,
                    &mut store.game_info.start_world_id,
                );
                ui.end_row();

                ui.label("Starting Room:");
                Self::show_optional_asset_id_editor(
                    ui,
                    "project_prop_start_room_id",
                    &store.assets.rooms,
                    &self.sorted_room_ids,
                    &mut store.game_info.start_room_id,
                );
                ui.end_row();
            });
    }

    fn show_effects_tab(&self, ui: &mut egui::Ui, _wc: &mut WindowContext, store: &mut DataStore) {
        egui::Grid::new("project_properties_effects_grid")
            .num_columns(2)
            .spacing([8.0, 2.0])
            .show(ui, |ui| {
                // save game effect
                ui.label("Load Room:");
                self.data_table_item_editor.show_effect_id_editor(
                    ui,
                    "project_prop_load_room_effect_id",
                    &mut store.game_info.load_room_effect_id,
                    &store.tables,
                );
                ui.end_row();

                // MOD event effect
                for num in 0..16 {
                    ui.label(format!("MOD Event 0x0{:X}:", num));
                    self.data_table_item_editor.show_effect_id_editor(
                        ui,
                        &self.mod_effect_combo_ids[num],
                        &mut store.game_info.mod_event_effect_ids[num],
                        &store.tables,
                    );
                    ui.end_row();
                }
            });
    }

    fn show_misc_tab(&self, ui: &mut egui::Ui, _wc: &mut WindowContext, store: &mut DataStore) {
        egui::Grid::new("project_properties_misc_grid")
            .num_columns(2)
            .spacing([8.0, 2.0])
            .show(ui, |ui| {
                // tiles per world block
                ui.label("World Tiles/Block:");
                ui.add(egui::DragValue::new(&mut store.game_info.world_tiles_per_block).speed(1.0).range(8..=32));
                ui.end_row();
            });
    }

    fn show_toolbar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("project_prop_panel_toolbar").resizable(false).show(ui, |ui| {
            ui.add_space(2.0);
            ui.horizontal_wrapped(|ui| {
                for tab in [
                    EditorTab::Data,
                    EditorTab::Assets,
                    EditorTab::Effects,
                    EditorTab::Misc,
                ] {
                    if ui.selectable_label(self.selected_tab == tab, tab.name()).clicked() {
                        self.selected_tab = tab;
                    }
                }
            });
        });
    }

    pub fn show(&mut self, ui: &mut egui::Ui, wc: &mut WindowContext, store: &mut DataStore) {
        self.sort_ids(store);

        self.show_toolbar(ui);

        egui::CentralPanel::default().show(ui, |ui| {
            match self.selected_tab {
                EditorTab::Data => {
                    egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                        self.show_data_tab(ui, wc, store);
                    });
                }
                EditorTab::Assets => {
                    egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                        self.show_assets_tab(ui, wc, store);
                    });
                }
                EditorTab::Effects => {
                    egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                        self.show_effects_tab(ui, wc, store);
                    });
                }
                EditorTab::Misc => {
                    egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                        self.show_misc_tab(ui, wc, store);
                    });
                }
            }
        });
    }
}
