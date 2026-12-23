use egui::{
    Vec2,
    Sense,
    Rect,
    Pos2,
    Image,
    Color32,
};
use egui::emath::RectTransform;

use crate::data_store::{
    Room,
    RoomMap,
    RoomTrigger,
    RoomTriggerType,
    RoomEntityDirection,
    Enemy,
    EnemyType,
    MapData,
    Tileset,
    Sprite,
    SpriteAnimation,
};
use crate::image::{
    ImageCollection,
    TextureSlot,
    StaticImageData,
};
use crate::misc::STATIC_IMAGES;

use super::{
    TILE_SIZE,
    SCREEN_SIZE,
};
use super::super::{
    draw_room_layer,
    draw_bb_layer,
    draw_bg_layer,
    draw_fg_layer,
    get_animation_step,
    get_map_layer_tile,
    WindowContext,
    MapLayer,
    RoomSize,
    RectBorder,
    DrawMapInfo,
    DrawRoomLayerInfo,
    DrawRoomLayerData,
};
use super::super::room::{
    RoomEditorAssetLists,
    RoomItemRef,
};

const BORDER_SIZE: Vec2 = Vec2::splat(5.0);
const DRAG_BORDER_FUDGE_SIZE: f32 = 8.0;

enum SelectionRectType {
    Screen,
    Map,
    Trigger,
}

#[derive(Clone, Copy)]
pub struct RoomDisplay {
    bits: u32,
}

#[allow(unused)]
impl RoomDisplay {
    pub const FOREGROUND: u32      = 1 << 0;
    pub const BACKGROUND: u32      = 1 << 1;
    pub const BACK_BACKGROUND: u32 = 1 << 2;
    pub const EFFECTS: u32         = 1 << 3;
    pub const PARALLAX: u32        = 1 << 4;
    pub const GRID: u32            = 1 << 5;
    pub const TRIGGER_IMAGES: u32  = 1 << 6;
    pub const TRIGGER_BOXES: u32   = 1 << 7;
    pub const SCREEN: u32          = 1 << 8;
    pub const ANIMATE_TILES: u32   = 1 << 9;

    pub fn new(bits: u32) -> Self {
        RoomDisplay {
            bits,
        }
    }

    pub fn toggle(&mut self, bits: u32) {
        self.bits ^= bits;
    }

    pub fn has_bits(&self, bits: u32) -> bool {
        (self.bits & bits) != 0
    }
}

struct GridAlign {
    pub size: u16,
    pub align: bool,
}

impl GridAlign {
    fn new(size: u16) -> Self {
        GridAlign {
            size,
            align: false,
        }
    }

    fn align_i16(&self, val: i16) -> i16 {
        if self.align {
            let size = self.size as i16;
            (val + size/2) / size * size
        } else {
            val
        }
    }

    fn align_i32(&self, val: i32) -> i32 {
        if self.align {
            let size = self.size as i32;
            (val + size/2) / size * size
        } else {
            val
        }
    }
}

struct ScreenPos {
    x: u16,
    y: u16,
}

impl ScreenPos {
    fn get_rect(&self) -> Rect {
        egui::Rect::from_min_size(egui::Pos2::new(self.x as f32, self.y as f32), SCREEN_SIZE)
    }
}

struct TriggerPos {
    x: i32,
    y: i32,
}

impl TriggerPos {
    fn from_pos2(pos: Pos2) -> Self {
        TriggerPos {
            x: pos.x.clamp(i32::MIN as f32, i32::MAX as f32) as i32,
            y: pos.y.clamp(i32::MIN as f32, i32::MAX as f32) as i32,
        }
    }
}

struct TriggerRect {
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    resizable: bool,
}

impl TriggerRect {
    fn new(x: i16, y: i16, width: u16, height: u16, resizable: bool) -> Self {
        TriggerRect {
            x1: x as i32,
            y1: y as i32,
            x2: x as i32 + width as i32,
            y2: y as i32 + height as i32,
            resizable,
        }
    }

    fn resizable(x: i16, y: i16, width: u16, height: u16) -> Self {
        Self::new(x, y, width, height, true)
    }

    fn rigid(x: i16, y: i16, width: u16, height: u16) -> Self {
        Self::new(x, y, width, height, false)
    }

    fn from_trigger(trigger: &RoomTrigger, room: &Room, assets: &RoomEditorAssetLists) -> Option<Self> {
        match trigger.trigger_type {
            RoomTriggerType::WallButton { width, height, .. } |
            RoomTriggerType::DetectorButton { width, height, .. } |
            RoomTriggerType::UnblockTiles { width, height, .. } |
            RoomTriggerType::DisableTileAnimation { width, height, .. } => {
                Some(TriggerRect::resizable(trigger.x, trigger.y, width, height))
            }

            RoomTriggerType::EnemySpawn { enemy_id, .. } => {
                assets.enemies.get(&enemy_id)
                    .and_then(|enemy| assets.animations.get(&enemy.anim_id))
                    .map(|animation| {
                        TriggerRect::rigid(
                            trigger.x,
                            trigger.y,
                            animation.clip_rect.w.clamp(4, u16::MAX as i32) as u16,
                            animation.clip_rect.h.clamp(4, u16::MAX as i32) as u16
                        )
                    })
            }

            RoomTriggerType::PlayOneShotAnimation { anim_id, .. } => {
                assets.animations.get(&anim_id).map(|animation| {
                    TriggerRect::rigid(
                        trigger.x,
                        trigger.y,
                        animation.clip_rect.w.clamp(4, u16::MAX as i32) as u16,
                        animation.clip_rect.h.clamp(4, u16::MAX as i32) as u16
                    )
                })
            }

            RoomTriggerType::StartAnimation { anim_id, .. } => {
                assets.animations.get(&anim_id).map(|animation| {
                    TriggerRect::rigid(
                        trigger.x,
                        trigger.y,
                        animation.clip_rect.w.clamp(4, u16::MAX as i32) as u16,
                        animation.clip_rect.h.clamp(4, u16::MAX as i32) as u16
                    )
                })
            }

            RoomTriggerType::ChangeTiles { map_index, tile_change_index, .. } => {
                room.maps.get(map_index as usize)
                    .and_then(|room_map| assets.maps.get(&room_map.map_id))
                    .and_then(|map_data| map_data.tile_changes.get(tile_change_index as usize))
                    .map(|change| {
                        let width = change.width * Tileset::TILE_SIZE;
                        let height = change.height * Tileset::TILE_SIZE;
                        TriggerRect::rigid(trigger.x, trigger.y, width as u16, height as u16)
                    })
            }

            RoomTriggerType::Door {..} => {
                Some(TriggerRect::rigid(trigger.x, trigger.y, 16, 64))
            }

            RoomTriggerType::GetUpgrade {..} |
            RoomTriggerType::GetCollectable {..} |
            RoomTriggerType::GetPickup {..} => {
                Some(TriggerRect::rigid(trigger.x, trigger.y, 16, 16))
            }

            RoomTriggerType::PlayerSpawn {..} |
            RoomTriggerType::Unknown {..} => {
                Some(TriggerRect::rigid(trigger.x, trigger.y, 64, 64))
            }

            RoomTriggerType::PlayCutscene {..} |
            RoomTriggerType::SetEnemyState {..} |
            RoomTriggerType::RemoveEnemy {..} |
            RoomTriggerType::PlaySfx {..} |
            RoomTriggerType::StopSfx {..} |
            RoomTriggerType::PlayMod {..} |
            RoomTriggerType::UpdateMod {..} |
            RoomTriggerType::StopMod {..} |
            RoomTriggerType::UpdateAnimation {..} |
            RoomTriggerType::CancelAnimation {..} |
            RoomTriggerType::DelayEffect {..} |
            RoomTriggerType::SetEffect {..} |
            RoomTriggerType::SetFlag {..} |
            RoomTriggerType::SaveGame {..} => {
                None  // trigger is not visible
            }

        }
    }

    fn set_left_border(&mut self, val: i32) {
        self.x1 = val.clamp(-256, self.x2);
    }

    fn set_right_border(&mut self, val: i32) {
        self.x2 = val.clamp(self.x1, u16::MAX as i32);
    }

    fn set_top_border(&mut self, val: i32) {
        self.y1 = val.clamp(-256, self.y2);
    }

    fn set_bottom_border(&mut self, val: i32) {
        self.y2 = val.clamp(self.y1, u16::MAX as i32);
    }

    fn apply_to_trigger(&self, trigger: &mut RoomTrigger) {
        trigger.x = self.x1.clamp(-256, i16::MAX as i32) as i16;
        trigger.y = self.y1.clamp(-256, i16::MAX as i32) as i16;
        match &mut trigger.trigger_type {
            RoomTriggerType::WallButton { width, height, .. } |
            RoomTriggerType::DetectorButton { width, height, .. } |
            RoomTriggerType::UnblockTiles { width, height, .. } |
            RoomTriggerType::DisableTileAnimation { width, height, .. } => {
                *width = (self.x2 - self.x1).clamp(0, u16::MAX as i32) as u16;
                *height = (self.y2 - self.y1).clamp(0, u16::MAX as i32) as u16;
            }
            RoomTriggerType::GetUpgrade {..} |
            RoomTriggerType::GetCollectable {..} |
            RoomTriggerType::GetPickup {..} |
            RoomTriggerType::Door {..} |
            RoomTriggerType::EnemySpawn {..} |
            RoomTriggerType::PlayerSpawn {..} |
            RoomTriggerType::SetEnemyState {..} |
            RoomTriggerType::RemoveEnemy {..} |
            RoomTriggerType::PlayOneShotAnimation {..} |
            RoomTriggerType::StartAnimation {..} |
            RoomTriggerType::UpdateAnimation {..} |
            RoomTriggerType::CancelAnimation {..} |
            RoomTriggerType::PlayCutscene {..} |
            RoomTriggerType::PlaySfx {..} |
            RoomTriggerType::StopSfx {..} |
            RoomTriggerType::PlayMod {..} |
            RoomTriggerType::UpdateMod {..} |
            RoomTriggerType::StopMod {..} |
            RoomTriggerType::ChangeTiles {..} |
            RoomTriggerType::DelayEffect {..} |
            RoomTriggerType::SetEffect {..} |
            RoomTriggerType::SetFlag {..} |
            RoomTriggerType::SaveGame {..} |
            RoomTriggerType::Unknown {..} => {
                // not resizable
            }
        }
    }

    fn egui_rect(self) -> Rect {
        egui::Rect {
            min: Pos2::new(self.x1 as f32, self.y1 as f32),
            max: Pos2::new(self.x2 as f32, self.y2 as f32),
        }
    }
}

fn draw_trigger_sprite(ui: &mut egui::Ui, wc: &mut WindowContext, to_canvas: &RectTransform, trigger: &RoomTrigger, sprite: &Sprite) {
    let sprite_rect = Rect::from_min_size(
        Pos2::new(trigger.x as f32, trigger.y as f32),
        Vec2::new(sprite.width as f32, sprite.height as f32)
    );
    let draw_rect = to_canvas.transform_rect(sprite_rect);
    let texture = sprite.texture(wc.tex_man, wc.egui.ctx, TextureSlot::Transparent);
    let uv = sprite.get_item_uv(0);
    Image::from_texture((texture.id(), sprite.get_item_size())).uv(uv).paint_at(ui, draw_rect);
}

pub struct RoomEditorWidget {
    pub zoom: f32,
    pub scroll: Vec2,
    pub lock_maps: bool,
    pub display: RoomDisplay,
    screen_pos: ScreenPos,
    selected_item: RoomItemRef,
    selected_item_changed: bool,
    scroll_to_selected_item: bool,
    resize_border: Option<RectBorder>,
    dragging_item: bool,
    drag_item_origin: Pos2,
    drag_mouse_origin: Pos2,
    grid: GridAlign,
    tool_mouse_down: bool,
    sorted_trigger_indices: Vec<usize>,
}

impl RoomEditorWidget {
    const DEFAULT_ROOM_DISPLAY: u32 = RoomDisplay::FOREGROUND |
        RoomDisplay::BACKGROUND |
        RoomDisplay::BACK_BACKGROUND |
        RoomDisplay::TRIGGER_IMAGES |
        RoomDisplay::TRIGGER_BOXES;

    pub fn new() -> Self {
        RoomEditorWidget {
            zoom: 0.5,
            scroll: Vec2::ZERO,
            display: RoomDisplay::new(Self::DEFAULT_ROOM_DISPLAY),
            selected_item: RoomItemRef::None,
            selected_item_changed: false,
            scroll_to_selected_item: false,
            lock_maps: true,
            screen_pos: ScreenPos { x: 0, y: 0 },
            resize_border: None,
            dragging_item: false,
            drag_item_origin: Pos2::ZERO,
            drag_mouse_origin: Pos2::ZERO,
            grid: GridAlign::new(Tileset::TILE_SIZE as u16),
            tool_mouse_down: false,
            sorted_trigger_indices: Vec::new(),
        }
    }

    fn is_item_displayed(&self, item: RoomItemRef) -> bool {
        item.is_trigger() && self.display.has_bits(RoomDisplay::TRIGGER_BOXES|RoomDisplay::TRIGGER_IMAGES)
    }

    pub fn get_selected_item(&self) -> RoomItemRef {
        self.selected_item
    }

    pub fn set_selected_item(&mut self, item: RoomItemRef, scroll_to: bool) {
        self.selected_item = item;
        self.selected_item_changed = true;
        if ! matches!(item, RoomItemRef::None) {
            self.scroll_to_selected_item = scroll_to;
        }
    }

    pub fn has_selected_item_changed(&self) -> bool {
        self.selected_item_changed
    }

    pub fn clear_selected_item_changed(&mut self) {
        self.selected_item_changed = false;
    }

    fn get_room_size(size: RoomSize) -> Vec2 {
        Vec2 {
            x: size.width as f32 * TILE_SIZE,
            y: size.height as f32 * TILE_SIZE,
        }
    }

    fn get_tile_rect(x: u32, y: u32, map_pos: Pos2) -> Rect {
        let tile_pos = TILE_SIZE * Vec2::new(x as f32, y as f32);
        Rect::from_min_size(map_pos + tile_pos, Vec2::splat(TILE_SIZE))
    }

    fn get_map_rect(room_map: &RoomMap, map_data: &MapData) -> Rect {
        let map_pos = Pos2::new(room_map.x as f32, room_map.y as f32);
        let map_size = Vec2::new(map_data.width as f32, map_data.height as f32);
        TILE_SIZE * egui::Rect::from_min_size(map_pos, map_size)
    }

    fn get_trigger_rect(trigger: &RoomTrigger, room: &Room, assets: &RoomEditorAssetLists) -> Option<Rect> {
        TriggerRect::from_trigger(trigger, room, assets).map(|r| r.egui_rect())
    }

    fn get_item_rect(&self, item: RoomItemRef, room: &Room, assets: &RoomEditorAssetLists) -> Option<Rect> {
        match item {
            RoomItemRef::None => None,

            RoomItemRef::Screen => {
                Some(self.screen_pos.get_rect())
            }

            RoomItemRef::Map(map_index) => {
                let room_map = room.maps.get(map_index)?;
                let map_data = assets.maps.get(&room_map.map_id)?;
                Some(Self::get_map_rect(room_map, map_data))
            }

            RoomItemRef::Trigger(trg_index) => {
                let trigger = room.triggers.get(trg_index)?;
                Self::get_trigger_rect(trigger, room, assets)
            }
        }
    }

    fn move_selected_item(&mut self, pos: Pos2, room: &mut Room, assets: &RoomEditorAssetLists) -> Option<bool> {
        match self.selected_item {
            RoomItemRef::None => { None }

            RoomItemRef::Screen => {
                let room_size = Self::get_room_size(RoomSize::from_room(room, assets.maps));
                self.screen_pos.x = if room_size.x < SCREEN_SIZE.x { 0 } else {
                    pos.x.clamp(0.0, room_size.x - SCREEN_SIZE.x).round() as u16
                };
                self.screen_pos.y = if room_size.y < SCREEN_SIZE.y { 0 } else {
                    pos.y.clamp(0.0, room_size.y - SCREEN_SIZE.y).round() as u16
                };
                Some(true)
            }

            RoomItemRef::Map(map_index) => {
                if self.lock_maps {
                    None
                } else {
                    let room_map = room.maps.get_mut(map_index)?;
                    room_map.x = (pos.x / TILE_SIZE).round().clamp(0.0, 1024.0) as u16;
                    room_map.y = (pos.y / TILE_SIZE).round().clamp(0.0, 1024.0) as u16;
                    Some(true)
                }
            }

            RoomItemRef::Trigger(trg_index) => {
                let trigger = room.triggers.get(trg_index)?;
                let (new_x, new_y) = if self.grid.align &&
                    matches!(trigger.trigger_type, RoomTriggerType::EnemySpawn {..}) &&
                    let Some(size) = Self::get_trigger_rect(trigger, room, assets).map(|r| r.size()) {
                        // align grid to bottom
                        let height = size.y.clamp(i16::MIN as f32, i16::MAX as f32) as i16;
                        let pos = Vec2::new(pos.x, pos.y + size.y);
                        let new_x = self.grid.align_i16(pos.x.round().clamp(i16::MIN as f32, i16::MAX as f32) as i16);
                        let new_y = self.grid.align_i16(pos.y.round().clamp(i16::MIN as f32, i16::MAX as f32) as i16) - height;
                        (new_x, new_y)
                    } else {
                        let new_x = self.grid.align_i16(pos.x.round().clamp(i16::MIN as f32, i16::MAX as f32) as i16);
                        let new_y = self.grid.align_i16(pos.y.round().clamp(i16::MIN as f32, i16::MAX as f32) as i16);
                        (new_x, new_y)
                    };
                let trigger = room.triggers.get_mut(trg_index)?;
                trigger.x = new_x;
                trigger.y = new_y;
                Some(true)
            }
        }
    }

    fn get_rect_border(rect: Rect, pos: Pos2, zoom: f32) -> Option<RectBorder> {
        let fudge = DRAG_BORDER_FUDGE_SIZE / zoom;
        let corner_size = Vec2::splat(fudge);
        let horizontal_size = Vec2::new(rect.width(), fudge);
        let vertical_size = Vec2::new(fudge, rect.height());

        if Rect::from_center_size(rect.left_top(), corner_size).contains(pos) { return Some(RectBorder::TopLeft); }
        if Rect::from_center_size(rect.right_top(), corner_size).contains(pos) { return Some(RectBorder::TopRight); }
        if Rect::from_center_size(rect.right_bottom(), corner_size).contains(pos) { return Some(RectBorder::BottomRight); }
        if Rect::from_center_size(rect.left_bottom(), corner_size).contains(pos) { return Some(RectBorder::BottomLeft); }

        if Rect::from_center_size(rect.center_top(), horizontal_size).contains(pos) { return Some(RectBorder::Top); }
        if Rect::from_center_size(rect.center_bottom(), horizontal_size).contains(pos) { return Some(RectBorder::Bottom); }
        if Rect::from_center_size(rect.left_center(), vertical_size).contains(pos) { return Some(RectBorder::Left); }
        if Rect::from_center_size(rect.right_center(), vertical_size).contains(pos) { return Some(RectBorder::Right); }

        None
    }

    fn get_trigger_border(
        item: RoomItemRef,
        room: &mut Room,
        pos: Pos2,
        zoom: f32,
        assets: &RoomEditorAssetLists
    ) -> Option<RectBorder> {
        if let RoomItemRef::Trigger(trg_index) = item {
            let trigger = room.triggers.get(trg_index)?;
            let rect = TriggerRect::from_trigger(trigger, room, assets)?;
            if rect.resizable {
                Self::get_rect_border(rect.egui_rect(), pos, zoom)
            } else {
                None
            }
        } else {
            None
        }
    }

    fn resize_start(&mut self, border: RectBorder, item_rect: Rect, mouse_pos: Pos2) {
        self.dragging_item = true;
        self.drag_mouse_origin = mouse_pos;
        self.resize_border = Some(border);
        self.drag_item_origin = match border {
            RectBorder::Top | RectBorder::Left | RectBorder::TopLeft => item_rect.min,
            RectBorder::Bottom | RectBorder::Right | RectBorder::BottomRight => item_rect.max,
            RectBorder::BottomLeft => Pos2::new(item_rect.min.x, item_rect.max.y),
            RectBorder::TopRight => Pos2::new(item_rect.max.x, item_rect.min.y),
        };
    }

    fn resize_move(&mut self, mouse_pos: Pos2, room: &mut Room, border: RectBorder, assets: &RoomEditorAssetLists) -> bool {
        let new_pos = TriggerPos::from_pos2(self.drag_item_origin + (mouse_pos - self.drag_mouse_origin));

        if self.dragging_item && let RoomItemRef::Trigger(trigger_index) = self.selected_item {
            let new_rect = if let Some(trigger) = room.triggers.get(trigger_index) &&
                let Some(mut rect) = TriggerRect::from_trigger(trigger, room, assets) {
                    if ! rect.resizable { return false; }
                    let x = self.grid.align_i32(new_pos.x);
                    let y = self.grid.align_i32(new_pos.y);
                    match border {
                        RectBorder::Top         => { rect.set_top_border(y);    }
                        RectBorder::Left        => { rect.set_left_border(x);   }
                        RectBorder::Bottom      => { rect.set_bottom_border(y); }
                        RectBorder::Right       => { rect.set_right_border(x);  }
                        RectBorder::TopLeft     => { rect.set_top_border(y);    rect.set_left_border(x);  }
                        RectBorder::TopRight    => { rect.set_top_border(y);    rect.set_right_border(x); }
                        RectBorder::BottomRight => { rect.set_bottom_border(y); rect.set_right_border(x); }
                        RectBorder::BottomLeft  => { rect.set_bottom_border(y); rect.set_left_border(x);  }
                    }
                    rect
                } else {
                    return false;
                };
            if let Some(trigger) = room.triggers.get_mut(trigger_index) {
                new_rect.apply_to_trigger(trigger);
            }
            true
        } else {
            false
        }
    }

    fn drag_start(&mut self, item_pos: Pos2, mouse_pos: Pos2) {
        self.dragging_item = true;
        self.drag_item_origin = item_pos;
        self.drag_mouse_origin = mouse_pos;
        self.resize_border = None;
    }

    fn drag_move(&mut self, mouse_pos: Pos2, room: &mut Room, assets: &RoomEditorAssetLists) -> bool {
        let new_pos = self.drag_item_origin + (mouse_pos - self.drag_mouse_origin);
        self.move_selected_item(new_pos, room, assets).unwrap_or(false)
    }

    fn drag_stop(&mut self) {
        self.dragging_item = false;
        self.resize_border = None;
    }

    fn handle_mouse_hover(&mut self, resp: &egui::Response, mouse_pos: Pos2, room: &mut Room, assets: &RoomEditorAssetLists) {
        let keys_pressed = resp.ctx.input(|i| i.modifiers);
        if keys_pressed.alt {
            resp.ctx.set_cursor_icon(egui::CursorIcon::AllScroll);
        } else if keys_pressed.command {
            resp.ctx.set_cursor_icon(egui::CursorIcon::ZoomIn);
        } else if let Some(border) = Self::get_trigger_border(self.selected_item, room, mouse_pos, self.zoom, assets) {
            resp.ctx.set_cursor_icon(border.cursor());
        }
    }

    fn handle_mouse_down(&mut self, resp: &egui::Response, mouse_pos: Pos2, room: &mut Room, assets: &RoomEditorAssetLists) {
        if resp.drag_stopped() {
            self.drag_stop();
            return;
        }
        if ! self.tool_mouse_down {
            return;
        }

        if self.dragging_item && self.selected_item.is_some() {
            if ! resp.dragged_by(egui::PointerButton::Primary) {
                self.drag_stop();
                return;
            }
            if let Some(border) = self.resize_border {
                resp.ctx.set_cursor_icon(border.cursor());
                if self.resize_move(mouse_pos, room, border, assets) {
                    return;
                }
            }
            if self.drag_move(mouse_pos, room, assets) {
                return;
            }
            self.drag_stop();
        }

        // drag trigger border
        if resp.drag_started() &&
            resp.dragged_by(egui::PointerButton::Primary) &&
            self.selected_item.is_trigger() &&
            let Some(border) = Self::get_trigger_border(self.selected_item, room, mouse_pos, self.zoom, assets) &&
            let Some(rect) = self.get_item_rect(self.selected_item, room, assets) {
                self.resize_start(border, rect, mouse_pos);
                return;
            }

        // drag selected trigger
        if self.selected_item.is_trigger() {
            let rect = self.get_item_rect(self.selected_item, room, assets).unwrap_or(Rect::NOTHING);
            if rect.contains(mouse_pos) && resp.dragged_by(egui::PointerButton::Primary) {
                if resp.drag_started() {
                    self.drag_start(rect.min, mouse_pos);
                }
                return;
            }
        }

        // drag selected screen
        if self.display.has_bits(RoomDisplay::SCREEN) && self.selected_item.is_screen() {
            let rect = self.screen_pos.get_rect();
            if rect.contains(mouse_pos) && resp.dragged_by(egui::PointerButton::Primary) {
                if resp.drag_started() {
                    self.drag_start(rect.min, mouse_pos);
                }
                return;
            }
        }

        // select clicked trigger
        for &index in &self.sorted_trigger_indices {
            let item = RoomItemRef::Trigger(index);
            let rect = self.get_item_rect(item, room, assets).unwrap_or(Rect::NOTHING);
            if self.is_item_displayed(item) && rect.contains(mouse_pos) && resp.dragged_by(egui::PointerButton::Primary) {
                self.set_selected_item(item, false);
                return;
            }
        }

        // select clicked screen
        if self.display.has_bits(RoomDisplay::SCREEN) {
            let rect = self.screen_pos.get_rect();
            if rect.contains(mouse_pos) && resp.dragged_by(egui::PointerButton::Primary) {
                self.set_selected_item(RoomItemRef::Screen, false);
                return;
            }
        }

        // drag selected map
        if self.selected_item.is_map() {
            let rect = self.get_item_rect(self.selected_item, room, assets).unwrap_or(Rect::NOTHING);
            if rect.contains(mouse_pos) && resp.dragged_by(egui::PointerButton::Primary) {
                if resp.drag_started() {
                    self.drag_start(rect.min, mouse_pos);
                }
                return;
            }
        }

        // select clicked map
        if ! self.lock_maps {
            for index in 0..room.maps.len() {
                let item = RoomItemRef::Map(index);
                let rect = self.get_item_rect(item, room, assets).unwrap_or(Rect::NOTHING);
                if rect.contains(mouse_pos) && resp.dragged_by(egui::PointerButton::Primary) {
                    self.set_selected_item(item, false);
                    return;
                }
            }
        }

        // left-click nowhere deselects selected item
        if resp.dragged_by(egui::PointerButton::Primary) {
            self.set_selected_item(RoomItemRef::None, false);
        }
    }

    pub fn set_zoom(&mut self, zoom: f32, center_delta: Vec2) {
        let zoom = zoom.max(0.25);
        let zoom_delta = zoom / self.zoom;
        self.zoom = zoom;
        self.scroll = center_delta - (center_delta - self.scroll) * zoom_delta;
    }

    pub fn clip_scroll(&mut self, canvas_size: Vec2, room_size: Vec2) {
        self.scroll = self.scroll.max(canvas_size - (self.zoom * room_size + 2.0 * BORDER_SIZE)).min(Vec2::ZERO);
    }

    fn draw_selection_rect(painter: &egui::Painter, rect: Rect, rect_type: SelectionRectType) {
        let outer_stroke = egui::Stroke::new(1.0, Color32::WHITE);
        let inner_stroke = egui::Stroke::new(1.0, Color32::RED);
        let fill = match rect_type {
            SelectionRectType::Screen => { egui::Color32::from_rgba_unmultiplied_const(0, 0, 255, 64) }
            SelectionRectType::Map => { egui::Color32::from_rgba_unmultiplied_const(0, 255, 0, 64) }
            SelectionRectType::Trigger => { egui::Color32::from_rgba_unmultiplied_const(255, 0, 0, 64) }
        };

        painter.rect(rect, egui::CornerRadius::ZERO, fill, outer_stroke, egui::StrokeKind::Outside);
        painter.rect_stroke(rect, egui::CornerRadius::ZERO, outer_stroke, egui::StrokeKind::Outside);
        painter.rect_stroke(rect.expand(1.0), egui::CornerRadius::ZERO, inner_stroke, egui::StrokeKind::Outside);
        painter.rect_stroke(rect.expand(2.0), egui::CornerRadius::ZERO, outer_stroke, egui::StrokeKind::Outside);
    }

    fn draw_outline_rect(painter: &egui::Painter, rect: Rect) {
        let outer_stroke = egui::Stroke::new(1.0, Color32::WHITE);
        let inner_stroke = egui::Stroke::new(1.0, Color32::BLUE);
        let fill = egui::Color32::from_rgba_unmultiplied_const(0, 0, 255, 64);

        painter.rect(rect, egui::CornerRadius::ZERO, fill, outer_stroke, egui::StrokeKind::Outside);
        painter.rect_stroke(rect.expand(1.0), egui::CornerRadius::ZERO, inner_stroke, egui::StrokeKind::Outside);
    }

    fn draw_screen_rect(painter: &egui::Painter, rect: Rect) {
        let outer_stroke = egui::Stroke::new(1.0, Color32::WHITE);
        let inner_stroke = egui::Stroke::new(1.0, Color32::GREEN);

        painter.rect_stroke(rect, egui::CornerRadius::ZERO, outer_stroke, egui::StrokeKind::Outside);
        painter.rect_stroke(rect.expand(1.0), egui::CornerRadius::ZERO, inner_stroke, egui::StrokeKind::Outside);
    }

    fn get_default_animation_sprite_frame(animation: &SpriteAnimation) -> u32 {
        animation.loops
            .first()
            .or_else(|| animation.loops.first())
            .and_then(|aloop| aloop.frame_indices.first())
            .and_then(|frame| frame.head_index)
            .unwrap_or(0) as u32
    }

    fn get_animation_sprite_frame(animation: &SpriteAnimation, loop_index: u8, frame: u8) -> u32 {
        animation.loops
            .first()
            .or_else(|| animation.loops.get(loop_index as usize))
            .and_then(|aloop| aloop.frame_indices.get(frame as usize))
            .and_then(|frame| frame.head_index)
            .unwrap_or(0) as u32
    }

    fn get_enemy_sprite_frame(enemy: &Enemy, animation: &SpriteAnimation) -> u32 {
        let aloop = match enemy.enemy_type {
            EnemyType::Walker => { animation.loops.iter().find(|aloop| aloop.name_id == "run") }
            EnemyType::Chiller => { animation.loops.iter().find(|aloop| aloop.name_id == "stand") }
            EnemyType::Hopper => { animation.loops.iter().find(|aloop| aloop.name_id == "stand") }
            EnemyType::Floater => { animation.loops.iter().find(|aloop| aloop.name_id == "float") }
            EnemyType::WallClimber => { animation.loops.iter().find(|aloop| aloop.name_id == "stand") }
            EnemyType::Fallen => { animation.loops.iter().find(|aloop| aloop.name_id == "sprawl") }
            EnemyType::Generic => { animation.loops.first() }
            EnemyType::Other(_) => { animation.loops.first() }
        };
        aloop
            .or_else(|| animation.loops.first())
            .and_then(|aloop| aloop.frame_indices.first())
            .and_then(|frame| frame.head_index)
            .unwrap_or(0) as u32
    }

    fn draw_trigger_image(
        &self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        to_canvas: &RectTransform,
        trigger: &RoomTrigger,
        assets: &RoomEditorAssetLists
    ) -> bool {
        if ! self.display.has_bits(RoomDisplay::TRIGGER_IMAGES) {
            return true;
        }

        match trigger.trigger_type {
            RoomTriggerType::EnemySpawn { enemy_id, direction, .. } => {
                if let Some(enemy) = assets.enemies.get(&enemy_id) &&
                    let Some(animation) = assets.animations.get(&enemy.anim_id) &&
                    let Some(sprite) = assets.sprites.get(&animation.sprite_id) {
                        let sprite_frame = Self::get_enemy_sprite_frame(enemy, animation);
                        let x = trigger.x as f32 - if direction == RoomEntityDirection::Right {
                            animation.clip_rect.x as f32
                        } else {
                            sprite.width as f32 - (animation.clip_rect.x + animation.clip_rect.w) as f32
                        };
                        let y = trigger.y as f32 - animation.clip_rect.y as f32;
                        let sprite_rect = Rect::from_min_size(
                            Pos2::new(x, y),
                            Vec2::new(sprite.width as f32, sprite.height as f32)
                        );
                        let draw_rect = to_canvas.transform_rect(sprite_rect);
                        let texture = sprite.texture(wc.tex_man, wc.egui.ctx, TextureSlot::Transparent);
                        let frame_uv = sprite.get_item_uv(sprite_frame);
                        let uv = match direction {
                            RoomEntityDirection::Right => {
                                frame_uv
                            }
                            RoomEntityDirection::Left => {
                                Rect::from_min_max(
                                    Pos2::new(frame_uv.max.x, frame_uv.min.y),
                                    Pos2::new(frame_uv.min.x, frame_uv.max.y)
                                )
                            }
                        };
                        Image::from_texture((texture.id(), sprite.get_item_size())).uv(uv).paint_at(ui, draw_rect);
                        return true;
                    }
            }

            RoomTriggerType::PlayOneShotAnimation { anim_id, .. } => {
                if let Some(animation) = assets.animations.get(&anim_id) &&
                    let Some(sprite) = assets.sprites.get(&animation.sprite_id) {
                        let sprite_frame = Self::get_default_animation_sprite_frame(animation);
                        let x = trigger.x as f32 - animation.clip_rect.x as f32;
                        let y = trigger.y as f32 - animation.clip_rect.y as f32;
                        let sprite_rect = Rect::from_min_size(
                            Pos2::new(x, y),
                            Vec2::new(sprite.width as f32, sprite.height as f32)
                        );
                        let draw_rect = to_canvas.transform_rect(sprite_rect);
                        let texture = sprite.texture(wc.tex_man, wc.egui.ctx, TextureSlot::Transparent);
                        let uv = sprite.get_item_uv(sprite_frame);
                        Image::from_texture((texture.id(), sprite.get_item_size())).uv(uv).paint_at(ui, draw_rect);
                        return true;
                    }
            }

            RoomTriggerType::StartAnimation { anim_id, loop_index, loop_frame, .. } => {
                if let Some(animation) = assets.animations.get(&anim_id) &&
                    let Some(sprite) = assets.sprites.get(&animation.sprite_id) {
                        let sprite_frame = Self::get_animation_sprite_frame(animation, loop_index, loop_frame);
                        let x = trigger.x as f32 - animation.clip_rect.x as f32;
                        let y = trigger.y as f32 - animation.clip_rect.y as f32;
                        let sprite_rect = Rect::from_min_size(
                            Pos2::new(x, y),
                            Vec2::new(sprite.width as f32, sprite.height as f32)
                        );
                        let draw_rect = to_canvas.transform_rect(sprite_rect);
                        let texture = sprite.texture(wc.tex_man, wc.egui.ctx, TextureSlot::Transparent);
                        let uv = sprite.get_item_uv(sprite_frame);
                        Image::from_texture((texture.id(), sprite.get_item_size())).uv(uv).paint_at(ui, draw_rect);
                        return true;
                    }
            }

            RoomTriggerType::GetUpgrade { get_upgrade_id, .. } => {
                if let Some(item) = assets.tables.upgrade.items.get(get_upgrade_id as usize) &&
                    let Some(sprite) = assets.sprites.get(&item.sprite_id) {
                        draw_trigger_sprite(ui, wc, to_canvas, trigger, sprite);
                        return true;
                    }
            }

            RoomTriggerType::GetCollectable { get_collectable_id, .. } => {
                if let Some(item) = assets.tables.collectable.items.get(get_collectable_id as usize) &&
                    let Some(sprite) = assets.sprites.get(&item.sprite_id) {
                        draw_trigger_sprite(ui, wc, to_canvas, trigger, sprite);
                        return true;
                    }
            }

            RoomTriggerType::GetPickup { get_pickup_id, .. } => {
                if let Some(item) = assets.tables.pickup.items.get(get_pickup_id as usize) &&
                    let Some(sprite) = assets.sprites.get(&item.sprite_id) {
                        draw_trigger_sprite(ui, wc, to_canvas, trigger, sprite);
                        return true;
                    }
            }

            _ => {
                return true;
            }
        }

        false
    }

    fn draw_trigger_outline(
        &self,
        painter: &egui::Painter,
        to_canvas: &RectTransform,
        trigger: &RoomTrigger,
        room: &Room,
        assets: &RoomEditorAssetLists
    ) {
        if ! self.display.has_bits(RoomDisplay::TRIGGER_BOXES) {
            return;
        }

        if let Some(rect) = Self::get_trigger_rect(trigger, room, assets) {
            Self::draw_outline_rect(painter, to_canvas.transform_rect(rect));
        }
    }

    fn draw_map_fx_layer(
        &self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        to_canvas: &RectTransform,
        map_pos: Pos2,
        map_data: &MapData,
        fx_tiles: &StaticImageData
    ) {
        let texture = fx_tiles.texture(wc.tex_man, wc.egui.ctx, TextureSlot::Transparent);
        for y in 0..map_data.height {
            for x in 0..map_data.width {
                let tile = get_map_layer_tile(map_data, MapLayer::Effects, x, y);
                if tile == MapData::NO_TILE || tile as u32 >= fx_tiles.num_items() { continue; }
                let draw_rect = to_canvas.transform_rect(Self::get_tile_rect(x, y, map_pos));
                Image::from_texture((texture.id(), Vec2::splat(TILE_SIZE))).uv(fx_tiles.get_item_uv(tile as u32)).paint_at(ui, draw_rect);
            }
        }
    }

    fn sort_triggers(&mut self, room: &Room, assets: &RoomEditorAssetLists) {
        self.sorted_trigger_indices.splice(.., 0..room.triggers.len());
        self.sorted_trigger_indices.sort_by(|&index1, &index2| {
            let r1 = room.triggers.get(index1).and_then(|trigger| Self::get_trigger_rect(trigger, room, assets));
            let r2 = room.triggers.get(index2).and_then(|trigger| Self::get_trigger_rect(trigger, room, assets));
            if let Some(r1) = r1 && let Some(r2) = r2 {
                let area1 = r1.area();
                let area2 = r2.area();
                let order = area1.total_cmp(&area2);
                if order == std::cmp::Ordering::Equal { index1.cmp(&index2) } else { order }
            } else if r1.is_some() {
                std::cmp::Ordering::Greater
            } else if r2.is_some() {
                std::cmp::Ordering::Less
            } else {
                index1.cmp(&index2)
            }
        });
    }

    pub fn show(&mut self, ui: &mut egui::Ui, wc: &mut WindowContext, room: &mut Room, assets: &RoomEditorAssetLists) {
        let room_size_in_tiles = RoomSize::from_room(room, assets.maps);
        let room_size = Self::get_room_size(room_size_in_tiles);
        let room_rect = Rect::from_min_size(Pos2::ZERO, room_size);
        self.grid.align = ui.ctx().input(|i| i.modifiers.shift);
        self.sort_triggers(room, assets);

        let min_size = ui.available_size();
        let (response, mut painter) = ui.allocate_painter(min_size, Sense::drag());
        let response_rect = response.rect;
        let canvas_rect = response_rect.expand2(Vec2::splat(-1.0));

        if self.scroll_to_selected_item {
            self.scroll_to_selected_item = false;
            if let Some(rect) = self.get_item_rect(self.selected_item, room, assets) {
                match self.selected_item {
                    RoomItemRef::Map(_) => {
                        self.scroll = -self.zoom * rect.min.to_vec2()
                    }
                    _ => {
                        self.scroll = -self.zoom * rect.min.to_vec2() + 0.5 * (canvas_rect.size() - self.zoom * rect.size());
                    }
                }
            }
        }
        self.clip_scroll(canvas_rect.size(), room_size);  // always needed in case the window was resized

        let to_canvas = RectTransform::from_to(
            Rect::from_min_size(Pos2::ZERO, room_size),
            Rect::from_min_size(canvas_rect.min + BORDER_SIZE + self.scroll, room_size * self.zoom),
        );
        let bg_rect = Rect {
            min: response_rect.min,
            max: response_rect.max.min(response_rect.min + room_size * self.zoom + Vec2::splat(2.0) + 2.0 * BORDER_SIZE),
        };
        painter.rect_filled(bg_rect, egui::CornerRadius::ZERO, Color32::from_rgb(0, 0, 0));
        let stroke = egui::Stroke::new(1.0, Color32::WHITE);
        painter.rect_stroke(bg_rect, egui::CornerRadius::ZERO, stroke, egui::StrokeKind::Inside);
        painter.shrink_clip_rect(canvas_rect);
        ui.shrink_clip_rect(canvas_rect);

        if canvas_rect.width() == 0.0 || canvas_rect.height() == 0.0 || room_rect.width() == 0.0 || room_rect.height() == 0.0 {
            return; // nothing to do!
        }

        // draw room parallax layer
        if self.display.has_bits(RoomDisplay::PARALLAX) &&
            let Some(tileset_id) = room.parallax.tileset_id &&
            let Some(tileset) = assets.tilesets.get(&tileset_id) {
                let draw_room_info = DrawRoomLayerInfo {
                    zoom: self.zoom,
                    pos: to_canvas.to().min,
                    screen_rect: canvas_rect,
                };
                let draw_room_data = DrawRoomLayerData {
                    tileset,
                    slot: TextureSlot::Opaque,
                    width: room.parallax.width,
                    height: room.parallax.height,
                    stride: room.parallax.width,
                    tiles: &room.parallax.tiles,
                };
                draw_room_layer(ui, wc, &draw_room_info, &draw_room_data, None);
            }

        let mut has_animated_tiles = false;
        let animation_step = get_animation_step(wc);
        let draw_info = DrawMapInfo {
            zoom: self.zoom,
            pos: to_canvas.to().min,
            screen_rect: canvas_rect,
            animation_step: if self.display.has_bits(RoomDisplay::ANIMATE_TILES) {
                Some(animation_step)
            } else {
                None
            },
        };

        // draw map BB layer
        if self.display.has_bits(RoomDisplay::BACK_BACKGROUND) {
            for room_map in room.maps.iter() {
                if let Some(map_data) = assets.maps.get(&room_map.map_id) {
                    let map_rect = Self::get_map_rect(room_map, map_data);
                    let draw_bg_info = draw_info.add_pos(self.zoom * map_rect.min);
                    if draw_bb_layer(ui, wc, map_data, assets.tilesets, assets.tile_anims, &draw_bg_info, None) {
                        has_animated_tiles = true;
                    }
                }
            }
        }

        // draw map BG layer
        if self.display.has_bits(RoomDisplay::BACKGROUND) {
            for room_map in room.maps.iter() {
                if let Some(map_data) = assets.maps.get(&room_map.map_id) {
                    let map_rect = Self::get_map_rect(room_map, map_data);
                    let draw_bg_info = draw_info.add_pos(self.zoom * map_rect.min);
                    if draw_bg_layer(ui, wc, map_data, assets.tilesets, assets.tile_anims, &draw_bg_info, None) {
                        has_animated_tiles = true;
                    }
                }
            }
        }

        // draw trigger images
        for (trg_index, trigger) in room.triggers.iter().enumerate() {
            if ! self.selected_item.is_trigger_index(trg_index) {
                self.draw_trigger_image(ui, wc, &to_canvas, trigger, assets);
            }
        }

        // draw map FG layer
        if self.display.has_bits(RoomDisplay::FOREGROUND) {
            for room_map in room.maps.iter() {
                if let Some(map_data) = assets.maps.get(&room_map.map_id) {
                    let map_rect = Self::get_map_rect(room_map, map_data);
                    let draw_fg_info = draw_info.add_pos(self.zoom * map_rect.min);
                    if draw_fg_layer(ui, wc, map_data, assets.tilesets, assets.tile_anims, &draw_fg_info, None) {
                        has_animated_tiles = true;
                    }
                }
            }
        }

        // draw map effects layer
        if self.display.has_bits(RoomDisplay::EFFECTS) {
            let fx_tiles = STATIC_IMAGES.fx_tiles();
            for room_map in room.maps.iter() {
                if let Some(map_data) = assets.maps.get(&room_map.map_id) {
                    let map_rect = Self::get_map_rect(room_map, map_data);
                    self.draw_map_fx_layer(ui, wc, &to_canvas, map_rect.min, map_data, fx_tiles);
                }
            }
        }

        // draw grid
        if self.display.has_bits(RoomDisplay::GRID) {
            let stroke = egui::Stroke::new(1.0, wc.settings.map_grid_color);
            let zoomed_tile_size = TILE_SIZE * self.zoom;
            let x_range = egui::emath::Rangef::new(bg_rect.min.x + BORDER_SIZE.x, bg_rect.max.x - BORDER_SIZE.x);
            let y_range = egui::emath::Rangef::new(bg_rect.min.y + BORDER_SIZE.y, bg_rect.max.y - BORDER_SIZE.y);
            for y in 0..room_size_in_tiles.height+1 {
                let cy = canvas_rect.min.y + BORDER_SIZE.y + y as f32 * zoomed_tile_size + self.scroll.y%zoomed_tile_size;
                painter.hline(x_range, cy, stroke);
            }
            for x in 0..room_size_in_tiles.width+1 {
                let cx = canvas_rect.min.x + BORDER_SIZE.x + x as f32 * zoomed_tile_size + self.scroll.x % zoomed_tile_size;
                painter.vline(cx, y_range, stroke);
            }
        }

        // draw screen rect
        if self.display.has_bits(RoomDisplay::SCREEN) {
            let rect = self.screen_pos.get_rect();
            if self.selected_item.is_screen() {
                Self::draw_selection_rect(&painter, to_canvas.transform_rect(rect), SelectionRectType::Screen);
            } else {
                Self::draw_screen_rect(&painter, to_canvas.transform_rect(rect));
            }
        }

        // draw trigger outlines
        for &index in self.sorted_trigger_indices.iter().rev() {
            if ! self.selected_item.is_trigger_index(index) && let Some(trigger) = room.triggers.get(index) {
                self.draw_trigger_outline(&painter, &to_canvas, trigger, room, assets);
            }
        }

        // outline selected map
        if let RoomItemRef::Map(map_index) = self.selected_item &&
            let Some(room_map) = room.maps.get(map_index) &&
            let Some(map_data) = assets.maps.get(&room_map.map_id) {
                let rect = Self::get_map_rect(room_map, map_data);
                Self::draw_selection_rect(&painter, to_canvas.transform_rect(rect), SelectionRectType::Map);
            }

        // draw selected trigger image and outline
        if let RoomItemRef::Trigger(trg_index) = self.selected_item &&
            let Some(trigger) = room.triggers.get(trg_index) {
                self.draw_trigger_image(ui, wc, &to_canvas, trigger, assets);
                if let Some(rect) = Self::get_trigger_rect(trigger, room, assets) {
                    self.draw_trigger_outline(&painter, &to_canvas, trigger, room, assets);
                    Self::draw_selection_rect(&painter, to_canvas.transform_rect(rect), SelectionRectType::Trigger);
                }
            }

        if has_animated_tiles {
            wc.request_animation_repaint();
        }

        // ====================================================
        // == handle input

        let keys_pressed = ui.ctx().input(|i| i.modifiers);

        // check hover
        if response.contains_pointer() && let Some(hover_pos) = response.hover_pos() {
            let mouse_pos = to_canvas.inverse() * hover_pos;
            self.handle_mouse_hover(&response, mouse_pos, room, assets);
        }

        // check pan
        if response.dragged_by(egui::PointerButton::Middle) || (response.dragged() && keys_pressed.alt) {
            self.scroll += response.drag_delta();
            self.clip_scroll(canvas_rect.size(), room_size);
        }

        // check click
        if response.drag_stopped() {
            self.tool_mouse_down = false;
        }
        if let Some(pointer_pos) = response.interact_pointer_pos() && ! (keys_pressed.alt || keys_pressed.command) {
            if response.drag_started() {
                self.tool_mouse_down = true;
            }
            let click_pos = to_canvas.inverse() * pointer_pos;
            self.handle_mouse_down(&response, click_pos, room, assets);
        }

        // check zoom (must be last)
        if response.contains_pointer() && let Some(hover_pos) = response.hover_pos() {
            let zoom_delta = if keys_pressed.command && response.dragged_by(egui::PointerButton::Primary) {
                (response.drag_delta().y * -0.01).exp()
            } else {
                ui.input(|i| i.zoom_delta())
            };
            if zoom_delta != 1.0 {
                self.set_zoom(self.zoom * zoom_delta, hover_pos - canvas_rect.min);
            }
        }
    }
}
