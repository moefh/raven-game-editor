use egui::{
    Vec2,
    Sense,
    Image,
    Rect,
};

use crate::image::{
    ImageCollection,
};

use super::{
    WidgetZoom,
};
use super::super::{
    WindowContext,
};

#[derive(Clone, Copy)]
pub struct ImageViewDisplay {
    pub bits: u8,
}

impl ImageViewDisplay {
    pub const GRID: u8        = 1 << 0;
    pub const TRANSPARENT: u8 = 1 << 1;

    pub fn new(bits: u8) -> Self {
        ImageViewDisplay {
            bits,
        }
    }

    pub fn toggle(&mut self, bits: u8) {
        self.bits ^= bits;
    }

    pub fn has_bits(&self, bits: u8) -> bool {
        (self.bits & bits) != 0
    }

    pub fn is_transparent(&self) -> bool {
        self.has_bits(Self::TRANSPARENT)
    }
}

pub struct ImageViewWidget {
    pub display: ImageViewDisplay,
    pub hover_pos: Vec2,
    pub zoom: WidgetZoom,
    pub custom_grid_color: Option<egui::Color32>,
    pub custom_bg_color: Option<egui::Color32>,
    pub draw_tint: Option<egui::Color32>,
    pub image_changed: bool,
    last_zoom_level: f32,
    scroll: Vec2,
    selected_image: u32,
}

impl ImageViewWidget {
    pub fn new() -> Self {
        ImageViewWidget {
            zoom: WidgetZoom::FitToWindow,
            scroll: Vec2::ZERO,
            selected_image: 0,
            image_changed: false,
            display: ImageViewDisplay::new(ImageViewDisplay::TRANSPARENT | ImageViewDisplay::GRID),
            hover_pos: Vec2::ZERO,
            last_zoom_level: 0.0,
            custom_grid_color: None,
            custom_bg_color: None,
            draw_tint: None,
        }
    }

    pub fn toggle_display(&mut self, bits: u8) {
        self.display.toggle(bits);
        if (bits & ImageViewDisplay::TRANSPARENT) != 0 {
            self.image_changed = true;
        }
    }

    pub fn set_image_changed(&mut self) {
        self.image_changed = true;
    }

    pub fn get_selected_image(&self) -> u32 {
        self.selected_image
    }

    pub fn set_selected_image(&mut self, sel_image: u32) -> bool {
        if self.selected_image != sel_image {
            self.selected_image = sel_image;
            true
        } else {
            false
        }
    }

    pub fn update_texture(wc: &mut WindowContext, image: &impl ImageCollection) {
        image.load_texture(wc.tex_man, wc.egui.ctx, image.texture_slot(false, false), true);
        image.load_texture(wc.tex_man, wc.egui.ctx, image.texture_slot(true, false), true);
    }

    fn draw_background(&self, ui: &mut egui::Ui, wc: &WindowContext, bg_rect: Rect, image: &impl ImageCollection, zoom: f32) {
        let painter = ui.painter_at(bg_rect);
        painter.rect_filled(bg_rect, egui::CornerRadius::ZERO, self.custom_bg_color.unwrap_or(wc.settings.image_bg_color));

        let comp = self.custom_grid_color.unwrap_or(wc.settings.image_grid_color).to_srgba_unmultiplied();
        let stroke = egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(comp[0], comp[1], comp[2], 96));
        let width = image.width();
        let height = image.height();
        let (x_min, y_min) = if width > height {
            for x in 0..width-height {
                let p1 = Vec2::new(x as f32, 0.0);
                let p2 = Vec2::new((x + height) as f32, height as f32);
                painter.line_segment([bg_rect.min + zoom * p1, bg_rect.min + zoom * p2], stroke);
            }
            (width-height, 1)
        } else if height > width {
            for y in 0..height-width {
                let p1 = Vec2::new(0.0, y as f32);
                let p2 = Vec2::new(width as f32, (y + width) as f32);
                painter.line_segment([bg_rect.min + zoom * p1, bg_rect.min + zoom * p2], stroke);
            }
            (1, height-width)
        } else {
            (1, 0)
        };
        for x in x_min..width {
            let p1 = Vec2::new(x as f32, 0.0);
            let p2 = Vec2::new(width as f32, (width - x) as f32);
            painter.line_segment([bg_rect.min + zoom * p1, bg_rect.min + zoom * p2], stroke);
        }
        for y in y_min..height {
            let p1 = Vec2::new(0.0, y as f32);
            let p2 = Vec2::new((height - y) as f32, height as f32);
            painter.line_segment([bg_rect.min + zoom * p1, bg_rect.min + zoom * p2], stroke);
        }
    }

    pub fn set_zoom(&mut self, zoom: f32, old_zoom: f32, canvas_size: Vec2, zoom_center: Vec2, image: &impl ImageCollection) {
        let zoom = zoom.max(1.0);
        let zoomed_image_size = image.get_item_size() * zoom;
        let zoom_delta = zoom / old_zoom;
        self.zoom = WidgetZoom::Custom(zoom);

        self.scroll = zoom_center - (zoom_center - self.scroll) * zoom_delta;
        self.clip_scroll(canvas_size, zoomed_image_size);
    }

    pub fn clip_scroll(&mut self, canvas_size: Vec2, zoomed_image_size: Vec2) {
        self.scroll = self.scroll.max(canvas_size - zoomed_image_size).min(Vec2::ZERO);
    }

    pub fn show(&mut self, ui: &mut egui::Ui, wc: &mut WindowContext, image: &impl ImageCollection) {
        if self.image_changed {
            Self::update_texture(wc, image);
            self.image_changed = false;
        }
        let min_size = Vec2::splat(100.0).max(ui.available_size());
        let (resp, painter) = ui.allocate_painter(min_size, Sense::drag());
        let canvas_rect = resp.rect.expand(-2.0);
        let image_size = image.get_item_size();
        let zoom = match self.zoom {
            WidgetZoom::Custom(zoom) => { zoom }
            WidgetZoom::FitToWindow => {
                let size = canvas_rect.expand(-1.0).size();
                let (zoomx, zoomy) = (size.x / image_size.x, size.y / image_size.y);
                f32::max(f32::min(zoomx, zoomy), 1.0)
            }
        };
        self.last_zoom_level = zoom;
        let zoomed_image_size = image_size * zoom;
        let image_area_rect = if zoomed_image_size.x >= canvas_rect.width() && zoomed_image_size.y >= canvas_rect.height() {
            canvas_rect
        } else {
            let size = zoomed_image_size.min(canvas_rect.size());
            Rect::from_min_size(canvas_rect.min + 0.5 * (canvas_rect.size() - size).max(Vec2::ZERO), size)
        };
        let grid_stroke = egui::Stroke::new(1.0, wc.settings.image_grid_color);
        painter.rect_stroke(image_area_rect.expand(1.0), egui::CornerRadius::ZERO, grid_stroke, egui::StrokeKind::Middle);
        ui.shrink_clip_rect(image_area_rect);

        self.clip_scroll(canvas_rect.size(), zoomed_image_size); // in case we've been resized
        let paint_image_rect = Rect::from_min_size(image_area_rect.min + self.scroll, zoomed_image_size);

        // draw background
        self.draw_background(ui, wc, paint_image_rect, image, zoom);

        // draw image
        let slot = image.texture_slot(self.display.is_transparent(), false);
        let texture = image.texture(wc.tex_man, ui.ctx(), slot);
        let item_uv = image.get_item_uv(self.selected_image);
        if let Some(tint) = self.draw_tint {
            Image::from_texture((texture.id(), image_size)).uv(item_uv).tint(tint).paint_at(ui, paint_image_rect);
        } else {
            Image::from_texture((texture.id(), image_size)).uv(item_uv).paint_at(ui, paint_image_rect);
        };

        // draw grid and border
        let display_grid = self.display.has_bits(ImageViewDisplay::GRID) && zoom >= 5.0;
        if display_grid {
            let stroke = egui::Stroke::new(1.0, wc.settings.image_grid_color);
            for y in 0..image.height()+1 {
                let py = image_area_rect.min.y + y as f32 * zoom + self.scroll.y % zoom;
                painter.hline(image_area_rect.x_range(), py, stroke);
            }
            for x in 0..image.width()+1 {
                let px = image_area_rect.min.x + x as f32 * zoom + self.scroll.x % zoom;
                painter.vline(px, image_area_rect.y_range(), stroke);
            }
        }

        // ====================================================
        // == handle input

        let keys_pressed = resp.ctx.input(|i| i.modifiers);

        // set cursor
        if resp.contains_pointer() && resp.hovered() {
            if keys_pressed.alt {
                resp.ctx.set_cursor_icon(egui::CursorIcon::AllScroll);
            } else if keys_pressed.command {
                resp.ctx.set_cursor_icon(egui::CursorIcon::ZoomIn);
            }
        }

        // check zoom
        if resp.contains_pointer() && let Some(hover_pos) = ui.input(|i| i.pointer.hover_pos()) {
            let zoom_delta = ui.input(|i| i.zoom_delta());
            if zoom_delta != 1.0 {
                self.set_zoom(zoom * zoom_delta, zoom, canvas_rect.size(), hover_pos - image_area_rect.min, image);
            }
            self.hover_pos = ((hover_pos - image_area_rect.min - self.scroll) / zoom).floor().max(Vec2::ZERO);
        }

        // check pan
        if resp.dragged_by(egui::PointerButton::Middle) || (resp.dragged() && keys_pressed.alt) {
            self.scroll += resp.drag_delta();
            self.clip_scroll(canvas_rect.size(), zoomed_image_size);
        }
    }
}
