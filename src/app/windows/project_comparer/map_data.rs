use crate::data_store::{
    DataStore,
};
use crate::image::{
    TextureNameId,
    DynamicImageId,
    ImageCollectionAltId,
};
use crate::misc::{
    IMAGES,
};

use super::{
    WindowContext,
    ProjectComparer,
    ProjectComparerAssetDiffRef,
    DiffState,
};
use super::super::super::editors::widgets::{
    MapLayerViewWidget,
    MapLayerViewWidgetInfo,
    MapLayerViewWidgetDisplay,
};

pub fn show_maps(
    ui: &mut egui::Ui,
    _wc: &mut WindowContext,
    comparer: &ProjectComparer,
    asset_ref: Option<ProjectComparerAssetDiffRef>,
    cur_store: &DataStore,
    other_store: &DataStore
) -> DiffState {
    if comparer.maps.cur_only.is_empty() && comparer.maps.other_only.is_empty() && comparer.maps.diffs.is_empty() {
        return DiffState::EMPTY;
    }

    let mut diff_state = DiffState::CHANGED;

    if ! comparer.maps.diffs.is_empty() {
        ui.label("changed:");
        for (index, diff) in comparer.maps.diffs.iter().enumerate() {
            if let Some(cur) = cur_store.assets.maps.get(&diff.cur_id) {
                let selected = asset_ref.is_some_and(|r| r.is_changed(index));
                ui.horizontal(|ui| {
                    let button = egui::Button::new(&cur.asset.name)
                        .selected(selected)
                        .frame_when_inactive(true);
                    if ui.add(button).clicked() {
                        diff_state.merge_display_asset(ProjectComparerAssetDiffRef::Changed(index));
                    }
                });
            }
        }
    }

    if ! comparer.maps.cur_only.is_empty() {
        ui.label("only in current:");
        for (index, id) in comparer.maps.cur_only.iter().enumerate() {
            if let Some(cur) = cur_store.assets.maps.get(id) {
                let selected = asset_ref.is_some_and(|r| r.is_changed(index));
                ui.horizontal(|ui| {
                    if ui.add(egui::Button::new(&cur.asset.name).selected(selected).frame_when_inactive(true)).clicked() {
                        diff_state.merge_display_asset(ProjectComparerAssetDiffRef::Changed(index));
                    }
                });
            }
        }
    }

    if ! comparer.maps.other_only.is_empty() {
        ui.label("only in other:");
        for (index, id) in comparer.maps.other_only.iter().enumerate() {
            if let Some(other) = other_store.assets.maps.get(id) {
                let selected = asset_ref.is_some_and(|r| r.is_other_only(index));
                if ui.add(egui::Button::new(&other.asset.name).selected(selected).frame_when_inactive(true)).clicked() {
                    diff_state.merge_display_asset(ProjectComparerAssetDiffRef::OtherOnly(index));
                }
            }
        }
    }

    diff_state
}

pub struct MapDiffWidget {
    other_texture_name_id: TextureNameId,
    image_changed: bool,
    show_cur_map: bool,
    map_view: MapLayerViewWidget,
}

impl MapDiffWidget {
    pub fn new() -> Self {
        MapDiffWidget {
            other_texture_name_id: TextureNameId::Dynamic(DynamicImageId::gen_id()),
            image_changed: false,
            show_cur_map: true,
            map_view: MapLayerViewWidget::new().with_custom_bg_color(egui::Color32::BLACK),
        }
    }

    pub fn reset(&mut self) {
        self.image_changed = true;
        self.show_cur_map = true;
    }

    fn show_map_view_toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let spacing = ui.spacing().item_spacing;
            ui.spacing_mut().item_spacing = egui::Vec2::new(1.0, 0.0);

            if ui.add(
                egui::Button::new(if self.show_cur_map { "Current" } else { "Other" })
                    .min_size(egui::Vec2::new(75.0, 1.0))
                    .selected(self.show_cur_map)
                    .frame_when_inactive(true)
            ).on_hover_text("Toggle display between current/other map").clicked() {
                self.show_cur_map = ! self.show_cur_map;
            }

            ui.add_space(1.0);
            ui.separator();
            ui.add_space(1.0);

            if ui.add(
                egui::Button::image(IMAGES.log)
                    .selected(self.map_view.display.has_bits(MapLayerViewWidgetDisplay::HIGHLIGHT))
                    .frame_when_inactive(true)
            ).on_hover_text("highlight different tiles").clicked() {
                self.map_view.display.toggle(MapLayerViewWidgetDisplay::HIGHLIGHT);
            }

            ui.add_space(1.0);
            ui.separator();
            ui.add_space(1.0);

            if ui.add(
                egui::Button::image(IMAGES.layer_fg)
                    .selected(self.map_view.display.has_bits(MapLayerViewWidgetDisplay::FOREGROUND))
                    .frame_when_inactive(true)
            ).on_hover_text("foreground").clicked() {
                self.map_view.display.toggle(MapLayerViewWidgetDisplay::FOREGROUND);
            }
            if ui.add(
                egui::Button::image(IMAGES.layer_bg)
                    .selected(self.map_view.display.has_bits(MapLayerViewWidgetDisplay::BACKGROUND))
                    .frame_when_inactive(true)
            ).on_hover_text("background").clicked() {
                self.map_view.display.toggle(MapLayerViewWidgetDisplay::BACKGROUND);
            }
            if ui.add(
                egui::Button::image(IMAGES.layer_bb)
                    .selected(self.map_view.display.has_bits(MapLayerViewWidgetDisplay::BACKGROUND2))
                    .frame_when_inactive(true)
            ).on_hover_text("2nd background").clicked() {
                self.map_view.display.toggle(MapLayerViewWidgetDisplay::BACKGROUND2);
            }
            if ui.add(
                egui::Button::image(IMAGES.layer_fx)
                    .selected(self.map_view.display.has_bits(MapLayerViewWidgetDisplay::EFFECTS))
                    .frame_when_inactive(true)
            ).on_hover_text("collision").clicked() {
                self.map_view.display.toggle(MapLayerViewWidgetDisplay::EFFECTS);
            }
            if ui.add(
                egui::Button::image(IMAGES.layer_anim)
                    .selected(self.map_view.display.has_bits(MapLayerViewWidgetDisplay::ANIMATION))
                    .frame_when_inactive(true)
            ).on_hover_text("animation layer").clicked() {
                self.map_view.display.toggle(MapLayerViewWidgetDisplay::ANIMATION);
            }

            ui.add_space(1.0);
            ui.separator();
            ui.add_space(1.0);

            if ui.add(egui::Button::image(IMAGES.grid)
                .selected(self.map_view.display.has_bits(MapLayerViewWidgetDisplay::GRID))
                .frame_when_inactive(true))
                .on_hover_text("grid").clicked() {
                    self.map_view.display.toggle(MapLayerViewWidgetDisplay::GRID);
                }

            ui.spacing_mut().item_spacing = spacing;
        });
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        comparer: &ProjectComparer,
        asset_ref: ProjectComparerAssetDiffRef,
        cur_store: &DataStore,
        other_store: &DataStore
    ) -> DiffState {
        let mut diff_state = DiffState::EMPTY;
        ui.add_space(4.0);
        match asset_ref {
            ProjectComparerAssetDiffRef::Changed(index) => {
                if let Some(diff) = comparer.maps.diffs.get(index) &&
                    let Some(cur_map) = cur_store.assets.maps.get(&diff.cur_id) &&
                    let Some(other_map) = other_store.assets.maps.get(&diff.other_id) {
                        ui.horizontal(|ui| {
                            ui.label(format!(
                                "Current: {}x{}",
                                cur_map.width,
                                cur_map.height,
                            ));
                            if ui.button("Edit").clicked() {
                                diff_state.open_editor = Some(cur_map.asset.id);
                            }
                        });
                        ui.label(format!(
                            "Other:   {}x{}",
                            other_map.width,
                            other_map.height,
                        ));
                        ui.add_space(5.0);
                        ui.separator();
                        ui.add_space(4.0);
                        self.show_map_view_toolbar(ui);
                        ui.add_space(4.0);
                        if self.show_cur_map {
                            if let Some(cur_tileset) = cur_store.assets.tilesets.get(&cur_map.tileset_id) {
                                let map = &cur_map;
                                let map_info = MapLayerViewWidgetInfo {
                                    width: diff.tiles.width,
                                    height: diff.tiles.height,
                                    layers_width: map.width,
                                    layers_height: map.height,
                                    layers: [&map.fg_tiles, &map.bg_tiles, &map.bb_tiles, &map.fx_tiles],
                                    tiles: cur_tileset,
                                    highlight_stride: diff.tiles.width,
                                    highlight_bitmap: Some(&diff.tiles.bitmap),
                                };
                                self.map_view.show(ui, wc, &map_info);
                            }
                        } else {
                            if let Some(other_tileset) = other_store.assets.tilesets.get(&other_map.tileset_id) {
                                let map = &other_map;
                                let tiles = ImageCollectionAltId::new(self.other_texture_name_id, other_tileset);
                                let map_info = MapLayerViewWidgetInfo {
                                    width: diff.tiles.width,
                                    height: diff.tiles.height,
                                    layers_width: map.width,
                                    layers_height: map.height,
                                    layers: [&map.fg_tiles, &map.bg_tiles, &map.bb_tiles, &map.fx_tiles],
                                    tiles: &tiles,
                                    highlight_stride: diff.tiles.width,
                                    highlight_bitmap: Some(&diff.tiles.bitmap),
                                };
                                self.map_view.show(ui, wc, &map_info);
                            }
                        }
                    }
            }
            ProjectComparerAssetDiffRef::CurOnly(index) => {
                if let Some(cur_id) = comparer.maps.cur_only.get(index) &&
                let Some(map) = cur_store.assets.maps.get(cur_id) {
                    ui.label(format!("{}x{}", map.width, map.height));
                }
            }
            ProjectComparerAssetDiffRef::OtherOnly(index) => {
                if let Some(other_id) = comparer.maps.other_only.get(index) &&
                let Some(map) = other_store.assets.maps.get(other_id) {
                    ui.label(format!("{}x{}", map.width, map.height));
                }
            }
        }
        self.image_changed = false;
        diff_state
    }
}
