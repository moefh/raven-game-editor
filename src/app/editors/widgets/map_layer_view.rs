use egui::{
    Vec2,
    Rect,
    Pos2,
};

use crate::data_store::{
    MapData,
};
use crate::image::{
    ImageCollection,
    TextureSlot,
};
use crate::misc::{
    STATIC_IMAGES,
};

use super::{
    FULL_UV,
    TILE_SIZE,
};
use super::super::{
    WindowContext,
    MapLayer,
};

#[derive(Clone, Copy)]
pub struct MapLayerViewWidgetDisplay {
    bits: u32,
}

impl MapLayerViewWidgetDisplay {
    pub const FOREGROUND: u32  = 1 << 0;
    pub const BACKGROUND: u32  = 1 << 1;
    pub const BACKGROUND2: u32 = 1 << 2;
    pub const EFFECTS: u32     = 1 << 3;
    pub const ANIMATION: u32   = 1 << 4;
    pub const GRID: u32        = 1 << 5;
    pub const HIGHLIGHT: u32   = 1 << 6;

    pub const DEFAULT_BITS: u32 = MapLayerViewWidgetDisplay::BACKGROUND2 |
        MapLayerViewWidgetDisplay::BACKGROUND |
        MapLayerViewWidgetDisplay::FOREGROUND |
        MapLayerViewWidgetDisplay::HIGHLIGHT;

    pub fn new() -> Self {
        MapLayerViewWidgetDisplay {
            bits: Self::DEFAULT_BITS,
        }
    }

    pub fn toggle(&mut self, bits: u32) {
        self.bits ^= bits;
    }

    //pub fn set(&mut self, bits: u32) {
    //    self.bits |= bits;
    //}

    pub fn has_bits(&self, bits: u32) -> bool {
        (self.bits & bits) != 0
    }
}

pub struct MapLayerViewWidgetInfo<'a, T: ImageCollection> {
    pub width: u32,
    pub height: u32,
    pub layers_width: u32,
    pub layers_height: u32,
    pub layers: [&'a [u8]; 4],
    pub tiles: &'a T,
    pub highlight_stride: u32,
    pub highlight_bitmap: Option<&'a [u8]>,
}

pub struct MapLayerViewWidget {
    pub zoom: f32,
    pub scroll: Vec2,
    pub display: MapLayerViewWidgetDisplay,
    pub custom_grid_color: Option<egui::Color32>,
    pub custom_bg_color: Option<egui::Color32>,
    last_map_area_size: Vec2,
}

impl MapLayerViewWidget {
    pub fn new() -> Self {
        MapLayerViewWidget {
            zoom: 1.0,
            scroll: Vec2::ZERO,
            display: MapLayerViewWidgetDisplay::new(),
            custom_grid_color: None,
            custom_bg_color: None,
            last_map_area_size: Vec2::ZERO,
        }
    }

    pub fn with_custom_bg_color(mut self, color: egui::Color32) -> Self {
        self.custom_bg_color = Some(color);
        self
    }

    fn get_tile_rect(x: u32, y: u32, zoom: f32, canvas_pos: Pos2) -> Rect {
        let pos = TILE_SIZE * zoom * Vec2::new(x as f32, y as f32);
        Rect::from_min_size(canvas_pos + pos, zoom * Vec2::splat(TILE_SIZE))
    }

    pub fn set_zoom<T: ImageCollection>(
        &mut self,
        zoom: f32,
        canvas_size: Vec2,
        zoom_center: Vec2,
        map_info: &MapLayerViewWidgetInfo<T>,
    ) {
        let zoom = zoom.max(0.25);
        let map_size = Vec2 {
            x: map_info.width as f32 * TILE_SIZE * zoom,
            y: map_info.height as f32 * TILE_SIZE * zoom,
        };
        let zoom_delta = zoom / self.zoom;
        self.zoom = zoom;

        self.scroll = zoom_center - (zoom_center - self.scroll) * zoom_delta;
        self.clip_scroll(canvas_size, map_size);
    }

    pub fn clip_scroll(&mut self, canvas_size: Vec2, map_size: Vec2) {
        self.scroll = self.scroll.max(canvas_size - map_size).min(Vec2::ZERO);
    }

    fn get_map_layer_tile<T: ImageCollection>(
        map_info: &MapLayerViewWidgetInfo<T>,
        layer: MapLayer,
        x: u32,
        y: u32,
    ) -> u8 {
        if x >= map_info.layers_width || y >= map_info.layers_height {
            return MapData::NO_TILE;
        }

        let index = (y * map_info.layers_width + x) as usize;
        let tile = match layer {
            MapLayer::Foreground => { map_info.layers[0].get(index).copied() }
            MapLayer::Background => { map_info.layers[1].get(index).copied() }
            MapLayer::Background2 => { map_info.layers[2].get(index).copied() }
            MapLayer::Effects => { map_info.layers[3].get(index).map(|&t| if t&0xf != 0xf { t&0xf } else { MapData::NO_TILE }) }
            MapLayer::Animation => { map_info.layers[3].get(index).map(|&t| if t>>4 != 0xf { t>>4 } else { MapData::NO_TILE }) }
            _ => { None }
        };
        tile.unwrap_or(MapData::NO_TILE)
    }

    fn draw_layer<T: ImageCollection>(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        map_info: &MapLayerViewWidgetInfo<T>,
        layer: MapLayer,
        tiles: &impl ImageCollection,
        canvas_rect: &Rect,
    ) {
        for y in 0..map_info.height {
            for x in 0..map_info.width {
                let tile = Self::get_map_layer_tile(map_info, layer, x, y);
                if tile == MapData::NO_TILE { continue; }
                let (uv, texture) = if tile as u32 >= tiles.num_items() {
                    (FULL_UV, STATIC_IMAGES.bad_tile().texture(wc.tex_man, wc.egui.ctx, TextureSlot::Transparent))
                } else {
                    (tiles.get_item_uv(tile as u32), tiles.texture(wc.tex_man, wc.egui.ctx, TextureSlot::Transparent))
                };
                let tile_rect = Self::get_tile_rect(x, y, self.zoom, canvas_rect.min + self.scroll);
                egui::Image::from_texture((texture.id(), Vec2::splat(TILE_SIZE))).uv(uv).paint_at(ui, tile_rect);
            }
        }
    }

    fn draw_tile_highlights<T: ImageCollection>(
        &self,
        painter: &egui::Painter,
        map_info: &MapLayerViewWidgetInfo<T>,
        canvas_rect: &Rect,
    ) {
        if let Some(bitmap) = map_info.highlight_bitmap {
            let color = egui::Color32::from_rgba_unmultiplied_const(255, 0, 255, 128);
            for y in 0..map_info.height {
                for x in 0..map_info.width {
                    let bit_index = (y*map_info.highlight_stride + x) as usize;
                    if bitmap.get(bit_index / 8).is_some_and(|b| (b & (1 << (bit_index % 8))) != 0) {
                        let tile_rect = Self::get_tile_rect(x, y, self.zoom, canvas_rect.min + self.scroll);
                        painter.rect_filled(tile_rect, egui::CornerRadius::ZERO, color);
                    }
                }
            }
        }
    }

    pub fn show<T: ImageCollection>(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        map_info: &MapLayerViewWidgetInfo<T>,
    ) {
        let min_size = (self.zoom * Vec2::splat(TILE_SIZE)).max(ui.available_size());
        let (response, painter) = ui.allocate_painter(min_size, egui::Sense::drag());
        let response_rect = response.rect;

        let canvas_rect = response_rect.expand2(Vec2::splat(-1.0));
        let zoomed_tile_size = self.zoom * TILE_SIZE;
        let map_size = Vec2 {
            x: map_info.width as f32 * zoomed_tile_size,
            y: map_info.height as f32 * zoomed_tile_size,
        };
        let map_area_rect = if map_size.x >= canvas_rect.width() && map_size.y >= canvas_rect.height() {
            canvas_rect
        } else {
            Rect::from_min_size(canvas_rect.min, map_size.min(canvas_rect.size()))
        };

        self.last_map_area_size = map_area_rect.size();

        // limit scroll in case we've been resized
        self.clip_scroll(canvas_rect.size(), map_size);

        // ensure we don't draw outside the map area
        ui.shrink_clip_rect(canvas_rect);

        // draw background color
        let bg_color = self.custom_bg_color.unwrap_or(wc.settings.map_bg_color);
        painter.rect_filled(map_area_rect, egui::CornerRadius::ZERO, bg_color);

        // foreground, background, 2nd background
        for layer_info in [
            (MapLayer::Background2, MapLayerViewWidgetDisplay::BACKGROUND2),
            (MapLayer::Background, MapLayerViewWidgetDisplay::BACKGROUND),
            (MapLayer::Foreground, MapLayerViewWidgetDisplay::FOREGROUND),
        ] {
            if ! self.display.has_bits(layer_info.1) { continue; }
            self.draw_layer(ui, wc, map_info, layer_info.0, map_info.tiles, &canvas_rect);
        }

        // effects
        if self.display.has_bits(MapLayerViewWidgetDisplay::EFFECTS) {
            self.draw_layer(ui, wc, map_info, MapLayer::Effects, STATIC_IMAGES.fx_tiles(), &canvas_rect);
        }

        // animations
        if self.display.has_bits(MapLayerViewWidgetDisplay::ANIMATION) {
            self.draw_layer(ui, wc, map_info, MapLayer::Animation, STATIC_IMAGES.anim_tiles(), &canvas_rect);
        }

        // tile highlights
        if self.display.has_bits(MapLayerViewWidgetDisplay::HIGHLIGHT) {
            self.draw_tile_highlights(&painter, map_info, &canvas_rect);
        }

        // grid and border
        let stroke = egui::Stroke::new(1.0, self.custom_grid_color.unwrap_or(wc.settings.map_grid_color));
        if self.display.has_bits(MapLayerViewWidgetDisplay::GRID) {
            for y in 0..map_info.height+1 {
                let cy = canvas_rect.min.y + y as f32 * zoomed_tile_size + self.scroll.y%zoomed_tile_size;
                painter.hline(map_area_rect.x_range(), cy, stroke);
            }
            for x in 0..map_info.width+1 {
                let cx = canvas_rect.min.x + x as f32 * zoomed_tile_size + self.scroll.x % zoomed_tile_size;
                painter.vline(cx, map_area_rect.y_range(), stroke);
            }
        }
        let border_rect = map_area_rect.expand2(Vec2::splat(-ui.pixels_per_point()));
        painter.rect_stroke(border_rect, egui::CornerRadius::ZERO, stroke, egui::StrokeKind::Outside);

        // ====================================================
        // == handle input

        let keys_pressed = ui.ctx().input(|i| i.modifiers);

        // set cursor
        if response.contains_pointer() && response.hovered() {
            if keys_pressed.alt {
                response.ctx.set_cursor_icon(egui::CursorIcon::AllScroll);
            } else if keys_pressed.command {
                response.ctx.set_cursor_icon(egui::CursorIcon::ZoomIn);
            }
        }

        // check zoom
        if response.contains_pointer() && let Some(hover_pos) = ui.input(|i| i.pointer.hover_pos()) {
            let zoom_delta = ui.input(|i| i.zoom_delta());
            if zoom_delta != 1.0 {
                self.set_zoom(self.zoom * zoom_delta, canvas_rect.size(), hover_pos - canvas_rect.min, map_info);
            }
        }

        // check pan
        let middle_dragging = response.dragged_by(egui::PointerButton::Middle);
        if middle_dragging || response.dragged() {
            self.scroll += response.drag_delta();
            self.clip_scroll(canvas_rect.size(), map_size);
        }
    }
}
