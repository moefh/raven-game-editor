use crate::misc::{
    IMAGES,
};
use crate::data_store::{
    DataAssetId,
};
use crate::image::{
    ImageCollection,
    DynamicImage,
    ColorHistogram,
};
use crate::image::colors::{
    color_to_rgb,
};

use super::super::{
    IMAGE_ZOOM_OPTIONS,
    AssetEditorBase,
    WindowContext,
    DialogResult,
    ImageZoomOption,
};
use super::super::widgets::{
    ImageViewWidget,
    ImageViewDisplay,
    ColorPickerPopupWidget,
    WidgetZoom,
};

#[derive(Clone, Copy, PartialEq)]
enum ColorSwapSelection {
    None,
    From,
    To,
}

pub struct ColorSwap {
    pub from: u8,
    pub to: u8,
    sel: ColorSwapSelection,
}

impl ColorSwap {
    fn new(from: u8, to: u8) -> Self {
        ColorSwap {
            from,
            to,
            sel: ColorSwapSelection::None,
        }
    }

    fn get_color(&self, sel: ColorSwapSelection) -> Option<u8> {
        match sel {
            ColorSwapSelection::None => { None }
            ColorSwapSelection::From => { Some(self.from) }
            ColorSwapSelection::To => { Some(self.to) }
        }
    }

    fn get_color_mut(&mut self, sel: ColorSwapSelection) -> Option<&mut u8> {
        match sel {
            ColorSwapSelection::None => { None }
            ColorSwapSelection::From => { Some(&mut self.from) }
            ColorSwapSelection::To => { Some(&mut self.to) }
        }
    }
}

pub struct SwapColorsDialog {
    id: egui::Id,
    id_zoom_combo: egui::Id,
    color_picker_popup: ColorPickerPopupWidget,
    preview: ImageViewWidget,
    preview_image: DynamicImage,
    pub open: bool,
    pub image_item: Option<u32>,
    pub histogram: ColorHistogram,
    pub swaps: Vec<ColorSwap>,
    pub swap_map: [u8; 256],
}

impl SwapColorsDialog {
    pub fn new(asset_id: DataAssetId) -> Self {
        SwapColorsDialog {
            id: egui::Id::unique(format!("editor_{}_dlg_swap_colors", asset_id)),
            id_zoom_combo: egui::Id::unique(format!("sprite_{}_dlg_swap_colors_zoom_combo", asset_id)),
            preview: ImageViewWidget::new(),
            preview_image: DynamicImage::new(1, 1, 1),
            color_picker_popup: ColorPickerPopupWidget::new(
                egui::Id::unique(format!("editor_{}_dlg_swap_colors_popup", asset_id)),
                true,
            ),
            open: false,
            histogram: ColorHistogram::new(),
            swaps: Vec::new(),
            image_item: None,
            swap_map: [0; 256],
        }
    }

    pub fn set_open(
        &mut self,
        wc: &mut WindowContext,
        image: &impl ImageCollection,
        edit_image_item: Option<u32>,
        show_image_item: u32,
    ) {
        self.image_item = edit_image_item;
        self.preview.zoom = WidgetZoom::FitToWindow;
        self.preview.set_selected_image(show_image_item);
        self.preview_image.resize(image.width(), image.height(), image.num_items(), 0);
        for swap in &mut self.swaps { swap.sel = ColorSwapSelection::None; }
        self.histogram.clear();
        if let Some(image_item) = self.image_item {
            self.histogram.add_image_item(image, image_item);
        } else {
            self.histogram.add_image(image);
        }
        self.histogram.get_colors();
        self.add_all_image_colors();
        self.keep_only_image_colors();
        self.update_preview_image(image);
        self.open = true;
        wc.set_dialog_open(self.id, self.open);
    }

    fn add_all_image_colors(&mut self) {
        for &color in &self.histogram.colors {
            if self.swaps.iter().find(|s| s.from == color).is_none() {
                self.swaps.push(ColorSwap::new(color, color));
            }
        }
    }

    fn keep_only_image_colors(&mut self) {
        self.swaps.retain(|s| {
            self.histogram.colors.iter().find(|&c| *c == s.from).is_some()
        });
    }

    fn show_color_slot(
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        swap: &mut ColorSwap,
        sel: ColorSwapSelection,
        color_picker_popup: &mut ColorPickerPopupWidget,
    ) -> bool {
        let mut changed = false;
        if let Some(color) = swap.get_color(sel) {
            let size = egui::Vec2::new(30.0, 20.0);
            let (resp, painter) = ui.allocate_painter(size, egui::Sense::click());
            let rect = egui::Rect::from_min_size(resp.rect.min, size);
            let rgb = color_to_rgb(color);
            let stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(128, 128, 128));
            painter.rect_stroke(rect, egui::CornerRadius::same(6), stroke, egui::StrokeKind::Inside);
            painter.rect_filled(rect.shrink(2.0), egui::CornerRadius::same(4), rgb);
            if resp.clicked() {
                swap.sel = sel;
            }
            if resp.secondary_clicked() && sel == ColorSwapSelection::To {
                swap.to = swap.from;
                changed = true;
            }
            if swap.sel == sel && let Some(color) = swap.get_color_mut(sel) {
                color_picker_popup.show(&resp, wc.settings, color);
                if color_picker_popup.close || ! color_picker_popup.is_open(ui.ctx()) {
                    swap.sel = ColorSwapSelection::None;
                    if color_picker_popup.close {
                        changed = true;
                    }
                }
            }
        }
        changed
    }

    fn show_color_swaps(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
    ) -> bool {
        ui.set_min_size(egui::Vec2::new(180.0, 300.0));
        ui.horizontal(|ui| {
            ui.label("Color Swaps");
        });
        ui.add_space(14.0);

        let mut changed = false;
        ui.horizontal(|ui| {
            if ui.button("Add").on_hover_text("Add color swap").clicked() {
                self.swaps.push(ColorSwap::new(0, 0));
                changed = true;
            }
            if ui.button("Clear").on_hover_text("Remove all color swaps").clicked() {
                self.swaps.clear();
                changed = true;
            }
            if ui.button("Add all").on_hover_text("Add color swaps for all image colors").clicked() {
                self.add_all_image_colors();
                changed = true;
            }
        });

        ui.add_space(10.0);
        egui::ScrollArea::both().auto_shrink([true, false]).show(ui, |ui| {
            let mut remove_swap = None;
            for (swap_index, swap) in self.swaps.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    if ui.add(
                        egui::Button::image(IMAGES.trash)
                    ).on_hover_text("Remove").clicked() {
                        remove_swap = Some(swap_index);
                    }
                    ui.add_space(4.0);
                    if Self::show_color_slot(
                        ui,
                        wc,
                        swap,
                        ColorSwapSelection::From,
                        &mut self.color_picker_popup,
                    ) {
                        changed = true;
                    }
                    ui.label("->");
                    if Self::show_color_slot(
                        ui,
                        wc,
                        swap,
                        ColorSwapSelection::To,
                        &mut self.color_picker_popup,
                    ) {
                        changed = true;
                    }
                    ui.add_space(30.0);
                });
            }
            if let Some(remove_swap) = remove_swap {
                self.swaps.remove(remove_swap);
                changed = true;
            }
        });
        changed
    }

    fn update_preview_image(&mut self, image: &impl ImageCollection) {
        for (index, color) in self.swap_map.iter_mut().enumerate() {
            *color = (index & 0xff) as u8;
        }
        for swap in &self.swaps {
            self.swap_map[swap.from as usize] = swap.to;
        }
        self.preview_image.data_mut().copy_from_slice(image.data());
        if let Some(image_item) = self.image_item {
            self.preview_image.swap_colors(image_item, &self.swap_map);
        } else {
            self.preview_image.swap_colors_in_all_items(&self.swap_map);
        }
        self.preview.set_image_changed();
    }

    fn show_preview_toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let spacing = ui.spacing().item_spacing;
            ui.spacing_mut().item_spacing = egui::Vec2::new(1.0, 0.0);

            if self.image_item.is_some() {
                ui.label("Preview:");
            } else {
                ui.label("Preview image:");
                ui.add_space(2.0);
                let mut show_image_item = self.preview.get_selected_image();
                if ui.button("\u{2796}").clicked() && show_image_item > 0 {
                    show_image_item -= 1;
                }
                ui.label(format!("{}", show_image_item));
                if ui.button("\u{2795}").clicked() && show_image_item+1 < self.preview_image.num_items() {
                    show_image_item += 1;
                }
                self.preview.set_selected_image(show_image_item);
            }

            ui.with_layout(egui::Layout::default().with_cross_align(egui::Align::RIGHT), |ui| {
                ui.horizontal(|ui| {
                    if ui.add(egui::Button::image(IMAGES.grid)
                        .selected(self.preview.display.has_bits(ImageViewDisplay::GRID))
                        .frame_when_inactive(self.preview.display.has_bits(ImageViewDisplay::GRID)))
                        .on_hover_text("Toggle Grid display").clicked() {
                            self.preview.toggle_display(ImageViewDisplay::GRID);
                        }
                    if ui.add(egui::Button::image(IMAGES.transparency)
                        .selected(self.preview.display.is_transparent())
                        .frame_when_inactive(self.preview.display.is_transparent()))
                        .on_hover_text("Toggle Transparency display").clicked() {
                            self.preview.toggle_display(ImageViewDisplay::TRANSPARENT);
                        }

                    ui.add_space(5.0);
                    ui.separator();
                    ui.add_space(5.0);

                    let mut cur_zoom_option = ImageZoomOption::from_image_editor_zoom(self.preview.zoom);
                    egui::ComboBox::from_id_salt(self.id_zoom_combo)
                        .selected_text(cur_zoom_option.name())
                        .width(60.0)
                        .show_ui(ui, |ui| {
                            for option in IMAGE_ZOOM_OPTIONS {
                                if option.is_custom() && ! cur_zoom_option.is_custom() { continue; }
                                ui.selectable_value(&mut cur_zoom_option, option, option.name());
                            }
                        });
                    self.preview.zoom = cur_zoom_option.image_editor_zoom(self.preview.zoom);
                    ui.add_space(1.0);
                    ui.label("Zoom:");
                });
            });

            ui.spacing_mut().item_spacing = spacing;
        });
    }

    fn show_preview(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
    ) {
        ui.set_min_width(350.0);
        self.show_preview_toolbar(ui);
        ui.add_space(14.0);
        self.preview.show(ui, wc, &self.preview_image);
    }

    pub fn show(&mut self, wc: &mut WindowContext, image: &impl ImageCollection) -> DialogResult {
        if ! self.open { return DialogResult::None; }

        let resp = AssetEditorBase::show_dialog_window(wc, self.id, 600.0, "Swap Image Colors", |ui, wc| {
            egui::Frame::NONE.outer_margin(16.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        if self.show_color_swaps(ui, wc) {
                            self.update_preview_image(image);
                        }
                    });
                    ui.separator();
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        self.show_preview(ui, wc);
                    });
                });
            });

            let mut result = DialogResult::None;
            ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                if ui.button("Ok").clicked() { result = DialogResult::Yes; ui.close(); }
                if ui.button("Cancel").clicked() { result = DialogResult::Cancel; ui.close(); }
            });
            result
        });
        if resp.should_close() {
            self.open = false;
            wc.set_dialog_open(self.id, self.open);
            if resp.inner == DialogResult::None {
                // closing because the user clicked outside the window
                return DialogResult::Cancel;
            }
        }
        resp.inner
    }
}
