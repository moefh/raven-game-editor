mod properties;
mod map_selection;
mod cutscene_properties;

use core::fmt::NumBuffer;
use std::collections::HashMap;

use crate::misc::IMAGES;
use crate::data_store::{
    self,
    DataAssetId,
    DataStoreTables,
    DataAssetIdCollection,
    GenericAsset,
    DataAssetList,
    Enemy,
    Room,
    RoomMap,
    RoomTrigger,
    RoomTriggerType,
    RoomTriggerMapLayer,
    RoomTriggerAnimationLayer,
    RoomCutscene,
    RoomCutsceneAction,
    RoomCutsceneActionType,
    RoomEntityDirection,
    MapData,
    Tileset,
    TileAnimation,
    SpriteAnimation,
    Sprite,
    Sfx,
    ModData,
};

use super::{
    fix_room_after_data_table_item_removed,
    AssetEditorBase,
    WindowContext,
    RoomSize,
    RoomTriggerTypeSel,
    RoomCutsceneActionTypeSel,
    EditorAction,
    MapTileFixer,
    DataTableItemEditor,
    DataTableReference,
};
use super::widgets::{
    RoomDisplay,
    RoomEditorWidget,
    RoomParallaxEditorWidget,
    RoomParallaxDisplay,
    RoomParallaxTool,
    ImagePickerWidget,
    ImagePickerSelection,
    TilePickerPopupWidget,
};
use super::super::{
    menu_item,
};
use super::fixpoint::FixpointHexFormatter;
use super::super::widgets::{
    TreeViewWidget,
    TreeViewItem,
    TreeViewFolder,
    TreeViewFolderId,
};

use properties::PropertiesDialog;
use map_selection::MapSelectionDialog;
use cutscene_properties::CutscenePropertiesDialog;

const ZOOM_OPTIONS: &[f32] = &[ 0.5, 0.75, 1.0, 1.5, 2.0, 2.5, 3.0, 4.0 ];

enum EditorTab {
    Maps,
    Parallax,
    Cutscenes,
    Effects,
}

enum TriggerTreeAction {
    None,
    Add(Option<TreeViewFolderId>),
    Select(usize),
    Duplicate(usize),
    Remove(usize),
}

enum EffectTreeAction {
    None,
    Add(Option<TreeViewFolderId>),
    Select(usize),
    Remove(usize),
}

enum CutsceneListItemAction {
    None,
    Edit(usize),
    Remove(usize),
    AddAbove(usize),
    AddBelow(usize),
    MoveUp(usize),
    MoveDown(usize),
}

fn get_trigger_image(trigger: &RoomTrigger) -> egui::ImageSource<'static> {
    match trigger.trigger_type {
        RoomTriggerType::Door {..} => { IMAGES.room }
        RoomTriggerType::PlayerSpawn {..} => { IMAGES.player_char }
        RoomTriggerType::EnemySpawn {..} => { IMAGES.enemy }
        RoomTriggerType::SetEnemyState {..} => { IMAGES.enemy }
        RoomTriggerType::RemoveEnemy {..} => { IMAGES.enemy }
        RoomTriggerType::WallButton {..} => { IMAGES.switch }
        RoomTriggerType::DetectorButton {..} => { IMAGES.switch }
        RoomTriggerType::SetFlag {..} => { IMAGES.room_effect }
        RoomTriggerType::SetEffect {..} => { IMAGES.room_effect }
        RoomTriggerType::DelayEffect {..} => { IMAGES.room_effect }
        RoomTriggerType::UnblockTiles {..} => { IMAGES.layer_fx }
        RoomTriggerType::DisableTileAnimation {..} => { IMAGES.tile_anim }
        RoomTriggerType::ChangeTiles {..} => { IMAGES.tileset }
        RoomTriggerType::SaveGame {..} => { IMAGES.save }
        RoomTriggerType::PlayOneShotAnimation {..} => { IMAGES.room_anim }
        RoomTriggerType::StartAnimation {..} => { IMAGES.room_anim }
        RoomTriggerType::UpdateAnimation {..} => { IMAGES.room_anim }
        RoomTriggerType::CancelAnimation {..} => { IMAGES.room_anim }
        RoomTriggerType::PlayCutscene {..} => { IMAGES.cutscene }
        RoomTriggerType::PlaySfx {..} => { IMAGES.sfx }
        RoomTriggerType::StopSfx {..} => { IMAGES.sfx }
        RoomTriggerType::PlayMod {..} => { IMAGES.mod_data }
        RoomTriggerType::UpdateMod {..} => { IMAGES.mod_data }
        RoomTriggerType::StopMod {..} => { IMAGES.mod_data }
        RoomTriggerType::GetUpgrade {..} => { IMAGES.room_item }
        RoomTriggerType::GetCollectable {..} => { IMAGES.room_item }
        RoomTriggerType::GetPickup {..} => { IMAGES.room_item }
       _ => { IMAGES.info }
    }
}

pub struct RoomEditorAssetLists<'a> {
    pub maps: &'a DataAssetList<MapData>,
    pub tilesets: &'a DataAssetList<Tileset>,
    pub tile_anims: &'a DataAssetList<TileAnimation>,
    pub enemies: &'a DataAssetList<Enemy>,
    pub animations: &'a DataAssetList<SpriteAnimation>,
    pub sprites: &'a DataAssetList<Sprite>,
    pub room_names: &'a HashMap<DataAssetId, String>,
    pub sfxs: &'a DataAssetList<Sfx>,
    pub mods: &'a DataAssetList<ModData>,
    pub tables: &'a DataStoreTables,
}

struct RoomTriggerEditorInfo<'a> {
    maps: &'a [RoomMap],
    cutscenes: &'a [RoomCutscene],
    effects: &'a [String],
}

struct RoomCutsceneActionEditorInfo<'a> {
    effects: &'a [String],
}

#[derive(Clone, Copy, Debug)]
pub enum RoomItemRef {
    None,
    Screen,
    Map(usize),
    Trigger(usize),
}

#[allow(dead_code)]
impl RoomItemRef {
    pub fn is_none(&self) -> bool {
        matches!(self, RoomItemRef::None)
    }

    pub fn is_some(&self) -> bool {
        ! self.is_none()
    }

    pub fn is_screen(&self) -> bool {
        matches!(self, RoomItemRef::Screen)
    }

    pub fn is_map(&self) -> bool {
        matches!(self, RoomItemRef::Map(_))
    }

    pub fn is_trigger(&self) -> bool {
        matches!(self, RoomItemRef::Trigger(_))
    }

    pub fn is_trigger_index(&self, trg_index: usize) -> bool {
        if let RoomItemRef::Trigger(ref_trg_index) = self && *ref_trg_index == trg_index {
            true
        } else {
            false
        }
    }

    pub fn is_the_map(&self, map_index: usize) -> bool {
        match self {
            RoomItemRef::Map(sel_map) => *sel_map == map_index,
            _ => false,
        }
    }

    pub fn is_the_trigger(&self, trg_index: usize) -> bool {
        match self {
            RoomItemRef::Trigger(sel_trigger) => *sel_trigger == trg_index,
            _ => false,
        }
    }
}

pub struct RoomEditor {
    pub base: AssetEditorBase,
    editor: Editor,
    dialogs: Dialogs,
}

impl RoomEditor {
    pub fn new(id: DataAssetId, open: bool) -> Self {
        RoomEditor {
            base: AssetEditorBase::new(id, open),
            editor: Editor::new(id),
            dialogs: Dialogs::new(),
        }
    }

    pub fn prepare_for_saving(&mut self, _asset: &mut impl crate::data_store::GenericAsset) {
    }

    fn show_footer(
        ui: &mut egui::Ui,
        wc: &WindowContext,
        room: &Room,
        maps: &DataAssetList<MapData>,
        base: &AssetEditorBase,
    ) {
        let margin = egui::Margin { left: 5, right: 5, top: 4, bottom: 0 };
        let bottom_frame = egui::Frame::NONE.inner_margin(margin).fill(base.footer_bg_color(wc, room.asset.id));
        egui::Panel::bottom(format!("editor_panel_{}_bottom", room.asset.id)).frame(bottom_frame).show(ui, |ui| {
            let dirty = if base.is_dirty() { " (modified)" } else { "" };
            let room_size = RoomSize::from_room(room, maps);
            ui.add(egui::Label::new(format!(
                "{} bytes [{}x{}, {} map{}, {} trigger{}]{}",
                room.data_size(),
                room_size.width,
                room_size.height,
                room.maps.len(),
                if room.maps.len() != 1 { "s" } else { "" },
                room.triggers.len(),
                if room.triggers.len() != 1 { "s" } else { "" },
                dirty
            )).truncate());
        });
    }

    pub fn show(
        &mut self,
        wc: &mut WindowContext,
        room: &mut Room,
        asset_ids: &DataAssetIdCollection,
        assets: &RoomEditorAssetLists,
    ) {
        self.dialogs.show(wc, &mut self.editor, room, asset_ids, assets);

        self.base.show_window(wc, room, [650.0, 300.0], [700.0, 400.0], |ui, wc, room, base| {
            Self::show_footer(ui, wc, room, assets.maps, base);
            self.editor.show(ui, wc, &mut self.dialogs, room, asset_ids, assets);
        });
    }
}

impl MapTileFixer for RoomEditor {
    fn get_tile_planes_mut(&mut self) -> Vec<&mut [u8]> {
        self.editor.para_editor.get_tile_planes()
    }
}

struct Dialogs {
    properties_dialog: PropertiesDialog,
    map_selection_dialog: MapSelectionDialog,
    cutscene_properties_dialog: CutscenePropertiesDialog,
}

impl Dialogs {
    fn new() -> Self {
        Dialogs {
            properties_dialog: PropertiesDialog::new(),
            map_selection_dialog: MapSelectionDialog::new(),
            cutscene_properties_dialog: CutscenePropertiesDialog::new(),
        }
    }

    fn get_selected_map_id(editor: &Editor, room: &Room) -> Option<DataAssetId> {
        if let RoomItemRef::Map(map_index) = editor.room_editor.get_selected_item() {
            room.maps.get(map_index).map(|m| m.map_id)
        } else {
            None
        }
    }

    fn select_map_id(map_id: Option<DataAssetId>, editor: &mut Editor, room: &Room) {
        if let Some(map_id) = map_id {
            let new_selection = if let Some(map_index) = room.maps.iter().position(|m| m.map_id == map_id) {
                RoomItemRef::Map(map_index)
            } else {
                RoomItemRef::None
            };
            editor.room_editor.set_selected_item(new_selection, false);
        }
    }

    fn show(
        &mut self,
        wc: &mut WindowContext,
        editor: &mut Editor,
        room: &mut Room,
        asset_ids: &DataAssetIdCollection,
        assets: &RoomEditorAssetLists
    ) {
        if self.properties_dialog.open {
            self.properties_dialog.show(wc, room, asset_ids, assets.tilesets);
        }
        if self.cutscene_properties_dialog.open {
            self.cutscene_properties_dialog.show(wc, room);
        }
        let selected_map_id = Self::get_selected_map_id(editor, room);
        if self.map_selection_dialog.open && self.map_selection_dialog.show(wc, room, assets.maps, assets.tilesets) {
            Self::select_map_id(selected_map_id, editor, room);
        }
    }
}

struct Editor {
    asset_id: DataAssetId,
    selected_tab: EditorTab,
    selected_cutscene: usize,
    selected_action: usize,
    selected_effect: Option<usize>,
    room_editor: RoomEditorWidget,
    trigger_tree: TreeViewWidget,
    effect_tree: TreeViewWidget,
    tile_picker: ImagePickerWidget,
    tile_picker_popup: TilePickerPopupWidget,
    para_editor: RoomParallaxEditorWidget,
    data_table_editor: DataTableItemEditor,
    sorted_effect_indices: Vec<usize>,
    sorted_enemy_ids: Vec<DataAssetId>,
    sorted_animation_ids: Vec<DataAssetId>,
    sorted_room_ids: Vec<DataAssetId>,
    sorted_sfx_ids: Vec<DataAssetId>,
    sorted_mod_ids: Vec<DataAssetId>,
}

impl Editor {
    const TRIGGER_TREE_PANEL_WIDTH: f32 = 200.0;
    const TRIGGER_PROPERTIES_PANEL_WIDTH: f32 = 200.0;
    const CUTSCENE_LIST_PANEL_WIDTH: f32 = 190.0;
    const CUTSCENE_TIMELINE_PANEL_WIDTH: f32 = 350.0;
    const EFFECTS_TREE_PANEL_WIDTH: f32 = 250.0;

    fn new(asset_id: DataAssetId) -> Self {
        Editor {
            asset_id,
            selected_tab: EditorTab::Maps,
            selected_cutscene: 0,
            selected_action: 0,
            selected_effect: None,
            room_editor: RoomEditorWidget::new(),
            data_table_editor: DataTableItemEditor::new(),
            sorted_effect_indices: Vec::new(),
            sorted_enemy_ids: Vec::new(),
            sorted_animation_ids: Vec::new(),
            sorted_room_ids: Vec::new(),
            sorted_sfx_ids: Vec::new(),
            sorted_mod_ids: Vec::new(),
            tile_picker: ImagePickerWidget::new().use_as_palette(true),
            tile_picker_popup: TilePickerPopupWidget::new(egui::Id::unique(format!("editor_{}_tile_picker_popup", asset_id))),
            para_editor: RoomParallaxEditorWidget::new(),
            trigger_tree: TreeViewWidget::new(format!("editor_{}_trigger_tree", asset_id), "Triggers"),
            effect_tree: TreeViewWidget::new(format!("editor_{}_effect_tree", asset_id), "Effects"),
        }
    }

    fn tile_to_image_selection(tile: u8) -> ImagePickerSelection {
        if tile == MapData::NO_TILE {
            ImagePickerSelection::None
        } else {
            ImagePickerSelection::Some(tile as u32)
        }
    }

    fn image_selection_to_tile(image_selection: ImagePickerSelection) -> u8 {
        if let ImagePickerSelection::Some(image_selection) = image_selection {
            (image_selection & 0xff) as u8
        } else {
            MapData::NO_TILE
        }
    }

    fn show_menubar(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        dialogs: &mut Dialogs,
        room: &mut Room,
        _asset_ids: &DataAssetIdCollection,
        assets: &RoomEditorAssetLists
    ) {
        egui::Panel::top(format!("editor_panel_{}_top", self.asset_id)).show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.menu_button("Room", |ui| {
                    if ui.add(menu_item(IMAGES.import, " Import...")).clicked() {
                        wc.add_editor_action(EditorAction::ImportRoom { room_id: self.asset_id });
                    }

                    if ui.add(menu_item(IMAGES.export, " Export...")).clicked() {
                        wc.add_editor_action(EditorAction::ExportRoom { room_id: self.asset_id });
                    }

                    ui.separator();

                    if ui.add(menu_item(IMAGES.properties, " Properties...")).clicked() {
                        dialogs.properties_dialog.set_open(
                            wc,
                            room,
                            assets.maps,
                            Self::image_selection_to_tile(self.tile_picker.get_selected_image_r())
                        );
                    }
                });

                match self.selected_tab {
                    EditorTab::Maps => {
                        ui.menu_button("Edit", |ui| {
                            if ui.add(menu_item(IMAGES.map_data, " Select maps...")).clicked() {
                                dialogs.map_selection_dialog.set_open(wc, room, assets.maps);
                            }
                            if ui.add(menu_item(IMAGES.info, " Add trigger")).clicked() {
                                self.add_trigger(room, None);
                            }
                        });
                    }
                    EditorTab::Parallax => {
                        if room.parallax.tileset_id.is_some() {
                            ui.menu_button("Edit", |ui| {
                                if ui.add_enabled(self.para_editor.can_undo(), menu_item(IMAGES.undo, " Undo")).clicked() {
                                    self.para_editor.undo(room);
                                }
                                if ui.add_enabled(self.para_editor.can_redo(), menu_item(IMAGES.redo, " Redo")).clicked() {
                                    self.para_editor.redo(room);
                                }

                                ui.separator();

                                let has_selection = ! self.para_editor.selection.is_empty();
                                if ui.add_enabled(has_selection, menu_item(IMAGES.cut, " Cut")).clicked() {
                                    self.para_editor.cut(wc, room);
                                }
                                if ui.add_enabled(has_selection, menu_item(IMAGES.copy, " Copy")).clicked() {
                                    self.para_editor.copy(wc, room);
                                }
                                if ui.add_enabled(! wc.map_clipboard.is_none(), menu_item(IMAGES.paste, " Paste")).clicked() {
                                    self.para_editor.paste(wc, room);
                                }
                                if ui.add_enabled(has_selection, menu_item(IMAGES.trash, " Delete selection")).clicked() {
                                    self.para_editor.delete_selection(room);
                                }
                            });
                        }
                    }
                    EditorTab::Cutscenes => {
                    }
                    EditorTab::Effects => {
                    }
                }
            });
        });
    }

    // ================================================================
    // === MAPS/TRIGGERS
    // ================================================================

    fn get_new_trigger_name_id(triggers: &[RoomTrigger], base: &str) -> String {
        use std::fmt::Write;

        let mut num: usize = 1;
        let mut new_name_id = String::new();
        loop {
            new_name_id.replace_range(.., base);
            if write!(new_name_id, "{}", num).is_err() { break; }
            if ! triggers.iter().any(|tr| tr.name_id == new_name_id) { break; }
            num += 1;
        }
        new_name_id
    }

    fn get_new_trigger_id(triggers: &[RoomTrigger]) -> u16 {
        let mut new_id = 0;
        loop {
            if ! triggers.iter().any(|tr| tr.trigger_id == new_id) { break; }
            new_id += 1;
        }
        new_id
    }

    fn add_trigger(&mut self, room: &mut Room, folder_id: Option<TreeViewFolderId>) {
        let trigger_id = Self::get_new_trigger_id(&room.triggers);
        let def_name = if let Some(folder_name) = folder_id.and_then(|folder_id| self.trigger_tree.get_node_name(folder_id)) {
            &format!("{}/trigger", folder_name)
        } else {
            "trigger"
        };
        let name_id = Self::get_new_trigger_name_id(&room.triggers, def_name);
        let pos = if self.room_editor.zoom <= 0.0 { egui::Vec2::ZERO } else { self.room_editor.scroll / -self.room_editor.zoom };
        let new_trigger_index = room.triggers.len();
        room.triggers.push(RoomTrigger {
            trigger_id,
            name_id,
            x: pos.x.floor().clamp(0.0, i16::MAX as f32) as i16,
            y: pos.y.floor().clamp(0.0, i16::MAX as f32) as i16,
            trigger_type: RoomTriggerType::Unknown {
                data0: 0,
                data1: 0,
                data2: 0,
                data3: 0,
                data4: 0,
                data5: 0,
                data6: 0,
                data7: 0,
            },
        });
        self.room_editor.set_selected_item(RoomItemRef::Trigger(new_trigger_index), true);
    }

    fn remove_trigger(&mut self, room: &mut Room, trg_index: usize) {
        if trg_index < room.triggers.len() {
            room.triggers.remove(trg_index);
        }
        if let RoomItemRef::Trigger(sel_index) = self.room_editor.get_selected_item() && sel_index == trg_index {
            self.room_editor.set_selected_item(RoomItemRef::None, false);
        }
    }

    fn duplicate_trigger(&mut self, room: &mut Room, trg_index: usize) {
        if let Some(mut new_trigger) = room.triggers.get(trg_index).cloned() {
            let new_trigger_index = room.triggers.len();
            new_trigger.name_id.push_str("_copy");
            new_trigger.trigger_id = 1 + room.triggers.iter().fold(0, |max, tr| { max.max(tr.trigger_id) });
            room.triggers.push(new_trigger);
            self.room_editor.set_selected_item(RoomItemRef::Trigger(new_trigger_index), true);
        }
    }

    fn show_map_tree(&self, ui: &mut egui::Ui, room: &Room, maps: &DataAssetList<MapData>) -> (bool, Option<usize>) {
        let (mut choose_maps, mut sel_map) = (false, None);

        let tree_node_id = ui.make_persistent_id(format!("editor_{}_map_tree", room.asset.id));
        let node = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), tree_node_id, true);
        let mut toggle_node_open = false;
        let mut node_resp = node.show_header(ui, |ui| {
            let resp = ui.add(egui::Label::new("Maps").selectable(false).sense(egui::Sense::click()));
            egui::Popup::context_menu(&resp).show(|ui| {
                if ui.add(menu_item(IMAGES.map_data, " Select maps...")).clicked() {
                    choose_maps = true;
                }
            });
            toggle_node_open = resp.clicked();
        });
        if toggle_node_open {
            node_resp.toggle();
        }
        node_resp.body(|ui| {
            for (map_index, room_map) in room.maps.iter().enumerate() {
                if let Some(map) = maps.get(&room_map.map_id) {
                    let item = ui.horizontal(|ui| {
                        let mut selected = self.room_editor.get_selected_item().is_the_map(map_index);
                        let button = egui::Button::image_and_text(IMAGES.map_data, &map.asset.name)
                            .frame_when_inactive(selected)
                            .selected(selected)
                            .frame(true);
                        let resp = ui.add(button);
                        if resp.clicked() {
                            selected = ! selected;
                            sel_map = Some(map_index);
                        }
                        egui::Popup::context_menu(&resp).show(|ui| {
                            if ui.add(menu_item(IMAGES.map_data, " Select maps...")).clicked() {
                                choose_maps = true;
                            }
                        });
                        selected
                    });
                    if item.inner && self.room_editor.has_selected_item_changed() {
                        item.response.scroll_to_me(None);
                    }
                }
            }
        });
        (choose_maps, sel_map)
    }

    fn show_trigger_tree(&mut self, ui: &mut egui::Ui, room: &Room) -> TriggerTreeAction {
        self.trigger_tree.update_items(&room.triggers);

        if self.room_editor.has_selected_item_changed() && let RoomItemRef::Trigger(index) = self.room_editor.get_selected_item() {
            self.trigger_tree.expand_to_show_item(index);
        }

        let is_folder_open = |folder: &TreeViewFolder| { folder.level == 0 };
        let mut folder_action = TriggerTreeAction::None;
        let mut show_folder = |ui: &mut egui::Ui, folder: &TreeViewFolder| -> egui::Response {
            let resp = ui.add(egui::Label::new(&folder.display_name).selectable(false).sense(egui::Sense::click()));
            egui::Popup::context_menu(&resp).show(|ui| {
                if ui.add(menu_item(IMAGES.info, " Add trigger")).clicked() {
                    folder_action = TriggerTreeAction::Add(Some(folder.node_id));
                }
            });
            resp
        };
        let mut clear_sorted_ids = false;
        let mut item_action = TriggerTreeAction::None;
        let mut show_item = |ui: &mut egui::Ui, _folder: &TreeViewFolder, item: &TreeViewItem, scroll_to_expanded: bool| {
            if let Some(trg) = room.triggers.get(item.item_id) {
                let mut selected = self.room_editor.get_selected_item().is_the_trigger(item.item_id);
                let button = egui::Button::image_and_text(get_trigger_image(trg), &item.display_name)
                    .frame_when_inactive(selected)
                    .selected(selected)
                    .frame(true);
                let resp = ui.add(button);
                if resp.clicked() {
                    selected = ! selected;
                    item_action = TriggerTreeAction::Select(item.item_id);
                }
                egui::Popup::context_menu(&resp).show(|ui| {
                    if ui.add(menu_item(IMAGES.copy, " Duplicate trigger")).clicked() {
                        item_action = TriggerTreeAction::Duplicate(item.item_id);
                    }
                    if ui.add(menu_item(IMAGES.trash, " Remove trigger")).clicked() {
                        item_action = TriggerTreeAction::Remove(item.item_id);
                    }
                });
                if selected && self.room_editor.has_selected_item_changed() || scroll_to_expanded {
                    clear_sorted_ids = true;
                    resp.scroll_to_me(None);
                }
            }
        };
        self.trigger_tree.show(ui, &is_folder_open, &mut show_folder, &mut show_item);
        if clear_sorted_ids {
            self.clear_sorted_ids();
        }
        self.room_editor.clear_selected_item_changed();
        if ! matches!(item_action, TriggerTreeAction::None) {
            item_action
        } else {
            folder_action
        }
    }

    fn show_map_properties(
        &self,
        ui: &mut egui::Ui,
        map_index: usize,
        room: &mut Room,
        maps: &DataAssetList<MapData>
    ) -> Option<()> {
        let room_map = room.maps.get_mut(map_index)?;

        let map_name = if let Some(map_data) = maps.get(&room_map.map_id) {
            &map_data.asset.name
        } else {
            &format!("?map_id:{}", room_map.map_id)
        };

        egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
            egui::Grid::new(format!("editor_{}_map_prop_grid", self.asset_id))
                .num_columns(2)
                .spacing([8.0, 2.0])
                .show(ui, |ui| {
                    ui.label("Map:");
                    ui.label(map_name);
                    ui.end_row();

                    if self.room_editor.lock_maps {
                        ui.label("X:"); ui.label(format!("{}", room_map.x)); ui.end_row();
                        ui.label("Y:"); ui.label(format!("{}", room_map.y)); ui.end_row();
                    } else {
                        ui.label("X:"); ui.add(egui::DragValue::new(&mut room_map.x).speed(1.0).range(0..=2048)); ui.end_row();
                        ui.label("Y:"); ui.add(egui::DragValue::new(&mut room_map.y).speed(1.0).range(0..=2048)); ui.end_row();
                    }
                    if let Some(map) = maps.get(&room_map.map_id) {
                        ui.label("Width:"); ui.label(format!("{}", map.width)); ui.end_row();
                        ui.label("Height:"); ui.label(format!("{}", map.height)); ui.end_row();
                    }
                });
        });

        None
    }

    fn show_trigger_map_index_editor(
        &self,
        ui: &mut egui::Ui,
        combo_id: &str,
        map_index: &mut u16,
        maps: &DataAssetList<MapData>,
        room_maps: &[RoomMap]
    ) {
        let sel_map_name = room_maps.get(*map_index as usize)
            .and_then(|room_map| maps.get(&room_map.map_id))
            .map(|m| m.asset.name.as_ref())
            .unwrap_or("<invalid selection>");
        egui::ComboBox::from_id_salt(format!("editor_{}_trg_{}", self.asset_id, combo_id))
            .selected_text(sel_map_name)
            .show_ui(ui, |ui| {
                for (index, room_map) in room_maps.iter().enumerate() {
                    ui.selectable_value(
                        map_index,
                        index as u16,
                        maps.get(&room_map.map_id).map(|m| m.asset.name.as_ref()).unwrap_or("?")
                    );
                }
            });
    }

    fn show_trigger_tile_change_index_editor(
        &self,
        ui: &mut egui::Ui,
        combo_id: &str,
        tile_change_index: &mut u16,
        map_data: &MapData
    ) {
        if map_data.tile_changes.is_empty() {
            ui.label("<none in map>");
            *tile_change_index = 0;
            return;
        }
        let sel_tile_change_name = map_data.tile_changes.get(*tile_change_index as usize)
            .map(|change| change.name.as_ref())
            .unwrap_or("<invalid selection>");
        egui::ComboBox::from_id_salt(format!("editor_{}_trg_{}", self.asset_id, combo_id))
            .selected_text(sel_tile_change_name)
            .show_ui(ui, |ui| {
                for (index, change) in map_data.tile_changes.iter().enumerate() {
                    ui.selectable_value(
                        tile_change_index,
                        index as u16,
                        &change.name
                    );
                }
            });
    }

    fn show_map_layer_editor(&self, ui: &mut egui::Ui, combo_id: &str, map_layer: &mut RoomTriggerMapLayer) {
        let sel_layer_text = match map_layer {
            RoomTriggerMapLayer::Background2 => { "2nd background" }
            RoomTriggerMapLayer::Background => { "background" }
            RoomTriggerMapLayer::Foreground => { "foreground" }
        };
        egui::ComboBox::from_id_salt(format!("editor_{}_trg_{}", self.asset_id, combo_id))
            .selected_text(sel_layer_text)
            .show_ui(ui, |ui| {
                ui.selectable_value(map_layer, RoomTriggerMapLayer::Background2, "2nd background");
                ui.selectable_value(map_layer, RoomTriggerMapLayer::Background, "background");
                ui.selectable_value(map_layer, RoomTriggerMapLayer::Foreground, "foreground");
            });
    }

    fn show_animation_layer_editor(&self, ui: &mut egui::Ui, combo_id: &str, anim_layer: &mut RoomTriggerAnimationLayer) {
        let sel_layer_text = match anim_layer {
            RoomTriggerAnimationLayer::Background => { "background" }
            RoomTriggerAnimationLayer::Foreground => { "foreground" }
            RoomTriggerAnimationLayer::Darkness => { "darkness" }
        };
        egui::ComboBox::from_id_salt(format!("editor_{}_trg_{}", self.asset_id, combo_id))
            .selected_text(sel_layer_text)
            .show_ui(ui, |ui| {
                ui.selectable_value(anim_layer, RoomTriggerAnimationLayer::Background, "background");
                ui.selectable_value(anim_layer, RoomTriggerAnimationLayer::Foreground, "foreground");
                ui.selectable_value(anim_layer, RoomTriggerAnimationLayer::Darkness, "darkness");
            });
    }

    fn show_direction_editor(&self, ui: &mut egui::Ui, combo_id: &str, direction: &mut RoomEntityDirection) {
        egui::ComboBox::from_id_salt(combo_id)
            .selected_text(if *direction == RoomEntityDirection::Right { "Right" } else { "Left" })
            .show_ui(ui, |ui| {
                ui.selectable_value(direction, RoomEntityDirection::Right, "Right");
                ui.selectable_value(direction, RoomEntityDirection::Left, "Left");
            });
    }

    fn show_fixpoint_hex_editor<N: egui::emath::Numeric>(
        &self,
        ui: &mut egui::Ui,
        val: &mut N,
        int_digits: u8,
        frac_digits: u8,
        range: core::ops::RangeInclusive<N>,
        suffix: &str,
    ) {
        let fmt = FixpointHexFormatter::new(false, int_digits, frac_digits);
        ui.horizontal(|ui| {
            ui.add(
                egui::DragValue::new(val)
                    .custom_formatter(|n, _| { fmt.format(n as i64) })
                    .custom_parser(|s| { fmt.parse(s).map(|n| n as f64) })
                    .range(range)
                    .min_size(egui::Vec2::new(60.0, 0.0))
            );
            if suffix.is_empty() {
                ui.label("(hex)");
            } else {
                ui.label(format!("(hex) {}", suffix));
            }
        });
    }

    fn show_cutscene_index_editor(
        &self,
        ui: &mut egui::Ui,
        combo_id: &str,
        cutscenes: &[RoomCutscene],
        cutscene_index: &mut u16,
    ) {
        let cur_name = match cutscenes.get(*cutscene_index as usize) {
            Some(cutscene) => { &cutscene.name_id }
            None => { "??" }
        };
        egui::ComboBox::from_id_salt(combo_id)
            .selected_text(cur_name)
            .show_ui(ui, |ui| {
                for (index, cutscene) in cutscenes.iter().enumerate() {
                    ui.selectable_value(cutscene_index, (index & 0xffff) as u16, &cutscene.name_id);
                }
            });
    }

    fn show_effect_id_editor(
        &self,
        ui: &mut egui::Ui,
        combo_id: &str,
        effect_id: &mut u16,
        tables: &DataStoreTables,
        effects: &[String],
    ) {
        let effect_table = &tables.effect;

        let mut show_other = false;
        let cur_name = if *effect_id == u16::MAX {
            "(none)"
        } else {
            let name = if *effect_id >= Room::LOCAL_EFFECT_ID_START {
                effects.get((*effect_id - Room::LOCAL_EFFECT_ID_START) as usize).map(|name| name.as_str())
            } else {
                effect_table.names.get(*effect_id as usize).map(|name| name.as_str())
            };
            name.unwrap_or_else(|| {
                show_other = true;
                "other..."
            })
        };
        egui::ComboBox::from_id_salt(combo_id)
            .selected_text(cur_name)
            .show_ui(ui, |ui| {
                ui.selectable_value(effect_id, u16::MAX, "(none)");
                ui.separator();

                // local effects
                for &index in &self.sorted_effect_indices {
                    if let Some(name) = effects.get(index) {
                        ui.selectable_value(effect_id, index as u16 + Room::LOCAL_EFFECT_ID_START, name);
                    }
                }

                ui.separator();

                // global effects
                for &index in self.data_table_editor.get_sorted_table_indices(DataTableReference::Effects) {
                    if let Some(name) = effect_table.names.get(index) {
                        ui.selectable_value(effect_id, index as u16, name);
                    }
                }

                ui.separator();
                ui.selectable_value(effect_id, effect_table.names.len() as u16, "other...");
            });

        if *effect_id != u16::MAX &&
            ((*effect_id as usize >= effects.len() + Room::LOCAL_EFFECT_ID_START as usize) ||
             (*effect_id as usize >= effect_table.names.len() && *effect_id < Room::LOCAL_EFFECT_ID_START)) {
                 show_other = true;
             }

        if show_other {
            ui.end_row();
            ui.label("   other:");
            ui.add(egui::DragValue::new(effect_id).speed(1.0).range(0..=u16::MAX));
        }
    }

    fn show_asset_id_editor<A: GenericAsset>(
        &self,
        ui: &mut egui::Ui,
        combo_id: &str,
        assets: &DataAssetList<A>,
        sorted_ids: &[DataAssetId],
        asset_id: &mut DataAssetId
    ) {
        let cur_name = match assets.get(asset_id) {
            Some(asset) => { &asset.asset().name }
            None => { "??" }
        };
        egui::ComboBox::from_id_salt(combo_id)
            .selected_text(cur_name)
            .show_ui(ui, |ui| {
                for id in sorted_ids {
                    if let Some(asset) = assets.get(id) {
                        ui.selectable_value(asset_id, *id, &asset.asset().name);
                    }
                }
            });
    }

    fn show_trigger_properties_grid(
        &self,
        ui: &mut egui::Ui,
        trigger: &mut RoomTrigger,
        asset_ids: &DataAssetIdCollection,
        assets: &RoomEditorAssetLists,
        room_info: &RoomTriggerEditorInfo,
    ) {
        ui.label("Trigger id:");
        ui.horizontal(|ui| {
            if ui.button("\u{2796}").clicked() && trigger.trigger_id > 0 { trigger.trigger_id -= 1; }
            ui.label(format!("{}", trigger.trigger_id));
            if ui.button("\u{2795}").clicked() && trigger.trigger_id < u16::MAX-1 { trigger.trigger_id += 1; }
        });
        ui.end_row();

        ui.label("Name:");
        ui.add(egui::TextEdit::singleline(&mut trigger.name_id));
        ui.end_row();

        ui.label("Type:");
        let mut type_sel = RoomTriggerTypeSel::from_trigger_type(&trigger.trigger_type);
        egui::ComboBox::from_id_salt(format!("editor_{}_ent_prop_type", self.asset_id))
            .selected_text(type_sel.text())
            .show_ui(ui, |ui| {
                for sel in RoomTriggerTypeSel::items() {
                    ui.selectable_value(&mut type_sel, sel, sel.text());
                }
            });
        type_sel.convert_trigger_type(&mut trigger.trigger_type, asset_ids);
        ui.end_row();

        match &mut trigger.trigger_type {
            RoomTriggerType::Unknown {
                data0,
                data1,
                data2,
                data3,
                data4,
                data5,
                data6,
                data7,
            } => {
                ui.label("Data0:"); ui.add(egui::DragValue::new(data0).speed(1.0).range(0..=u16::MAX)); ui.end_row();
                ui.label("Data1:"); ui.add(egui::DragValue::new(data1).speed(1.0).range(0..=u16::MAX)); ui.end_row();
                ui.label("Data2:"); ui.add(egui::DragValue::new(data2).speed(1.0).range(0..=u16::MAX)); ui.end_row();
                ui.label("Data3:"); ui.add(egui::DragValue::new(data3).speed(1.0).range(0..=u16::MAX)); ui.end_row();
                ui.label("Data4:"); ui.add(egui::DragValue::new(data4).speed(1.0).range(0..=u16::MAX)); ui.end_row();
                ui.label("Data5:"); ui.add(egui::DragValue::new(data5).speed(1.0).range(0..=u16::MAX)); ui.end_row();
                ui.label("Data6:"); ui.add(egui::DragValue::new(data6).speed(1.0).range(0..=u16::MAX)); ui.end_row();
                ui.label("Data7:"); ui.add(egui::DragValue::new(data7).speed(1.0).range(0..=u16::MAX)); ui.end_row();
            }

            RoomTriggerType::PlayerSpawn {
                direction,
            } => {
                ui.label("Dir:");
                self.show_direction_editor(ui, "player_spawn_direction", direction);
                ui.end_row();
            }

            RoomTriggerType::EnemySpawn {
                enemy_id,
                enemy_num,
                direction,
                effect_id_on_death,
                on_effect_id,
                req_flag_id,
                deny_flag_id,
            } => {
                ui.label("On Effect:");
                self.show_effect_id_editor(
                    ui,
                    "enemy_spawn_on_effect_id",
                    on_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Enemy:");
                self.show_asset_id_editor(
                    ui,
                    "enemy_spawn_enemy_asset_id",
                    assets.enemies,
                    &self.sorted_enemy_ids,
                    enemy_id
                );
                ui.end_row();

                ui.label("Dir:");
                self.show_direction_editor(ui, "enemy_spawn_direction", direction);
                ui.end_row();

                ui.label("Enemy Num:");
                ui.add(egui::DragValue::new(enemy_num).speed(1.0).range(0..=u16::MAX));
                ui.end_row();

                ui.label("Effect on Death:");
                self.show_effect_id_editor(
                    ui,
                    "enemy_spawn_effect_id_on_death",
                    effect_id_on_death,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Req Flag:");
                self.data_table_editor.show_flag_id_editor(
                    ui,
                    "enemy_spawn_req_flag_id",
                    req_flag_id,
                    assets.tables,
                );
                ui.end_row();

                ui.label("Deny Flag:");
                self.data_table_editor.show_flag_id_editor(
                    ui,
                    "enemy_spawn_deny_flag_id",
                    deny_flag_id,
                    assets.tables,
                );
                ui.end_row();
            }

            RoomTriggerType::SetEnemyState {
                enemy_num,
                direction,
                state,
                on_effect_id,
            } => {
                ui.label("On Effect:");
                self.show_effect_id_editor(
                    ui,
                    "set_enemy_state_on_effect_id",
                    on_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Enemy Num:");
                ui.add(egui::DragValue::new(enemy_num).speed(1.0).range(0..=u16::MAX));
                ui.end_row();

                ui.label("Dir:");
                self.show_direction_editor(ui, "set_enemy_state_direction", direction);
                ui.end_row();

                ui.label("State:");
                ui.add(egui::DragValue::new(state).speed(1.0).range(0..=u8::MAX));
                ui.end_row();
            }

            RoomTriggerType::RemoveEnemy {
                enemy_num,
                on_effect_id,
            } => {
                ui.label("On Effect:");
                self.show_effect_id_editor(
                    ui,
                    "remove_enemy_on_effect_id",
                    on_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Enemy Num:");
                ui.add(egui::DragValue::new(enemy_num).speed(1.0).range(0..=u16::MAX));
                ui.end_row();
            }

            RoomTriggerType::Door {
                dest_room_id,
                dest_trigger_id,
                req_flag_id,
                deny_flag_id,
            } => {
                ui.label("To room:");
                let cur_room_name = match assets.room_names.get(dest_room_id) {
                    Some(name) => { name }
                    None => { "??" }
                };
                egui::ComboBox::from_id_salt(format!("editor_{}_trg_door_room", self.asset_id))
                    .selected_text(cur_room_name)
                    .show_ui(ui, |ui| {
                        for sel_room_id in self.sorted_room_ids.iter() {
                            if let Some(sel_room_name) = assets.room_names.get(sel_room_id) {
                                ui.selectable_value(dest_room_id, *sel_room_id, sel_room_name);
                            }
                        }
                    });
                ui.end_row();

                ui.label("To trigger:");
                ui.add(egui::DragValue::new(dest_trigger_id).speed(1.0).range(0..=u16::MAX));
                ui.end_row();

                ui.label("Req Flag:");
                self.data_table_editor.show_flag_id_editor(
                    ui,
                    "door_req_flag_id",
                    req_flag_id,
                    assets.tables,
                );
                ui.end_row();

                ui.label("Deny Flag:");
                self.data_table_editor.show_flag_id_editor(
                    ui,
                    "door_deny_flag_id",
                    deny_flag_id,
                    assets.tables,
                );
                ui.end_row();
            }

            RoomTriggerType::WallButton {
                width,
                height,
                interact_prompt_id,
                deny_prompt_id,
                set_effect_id,
                req_effect_id,
                req_flag_id,
                deny_flag_id,
            } => {
                ui.label("OK Prompt:");
                self.data_table_editor.show_prompt_id_editor(
                    ui,
                    "wall_button_ok_prompt_id",
                    interact_prompt_id,
                    assets.tables,
                );
                ui.end_row();

                ui.label("Deny Prompt:");
                self.data_table_editor.show_prompt_id_editor(
                    ui,
                    "wall_button_deny_prompt_id",
                    deny_prompt_id,
                    assets.tables,
                );
                ui.end_row();

                ui.label("Req Effect:");
                self.show_effect_id_editor(
                    ui,
                    "wall_button_req_effect_id",
                    req_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Req Flag:");
                self.data_table_editor.show_flag_id_editor(
                    ui,
                    "wall_button_req_flag_id",
                    req_flag_id,
                    assets.tables,
                );
                ui.end_row();

                ui.label("Deny Flag:");
                self.data_table_editor.show_flag_id_editor(
                    ui,
                    "wall_button_deny_flag_id",
                    deny_flag_id,
                    assets.tables,
                );
                ui.end_row();

                ui.label("Set Effect:");
                self.show_effect_id_editor(
                    ui,
                    "wall_button_set_effect_id",
                    set_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Width:");
                ui.add(egui::DragValue::new(width).speed(1.0).range(0..=u16::MAX));
                ui.end_row();

                ui.label("Height:");
                ui.add(egui::DragValue::new(height).speed(1.0).range(0..=u16::MAX));
                ui.end_row();
            }

            RoomTriggerType::DetectorButton {
                width,
                height,
                set_effect_id,
                req_effect_id,
                req_flag_id,
                deny_flag_id,
            } => {
                ui.label("Set Effect:");
                self.show_effect_id_editor(
                    ui,
                    "detector_button_on_effect_id",
                    set_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Req Effect:");
                self.show_effect_id_editor(
                    ui,
                    "detector_button_req_effect_id",
                    req_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Req Flag:");
                self.data_table_editor.show_flag_id_editor(
                    ui,
                    "detector_button_req_flag_id",
                    req_flag_id,
                    assets.tables,
                );
                ui.end_row();

                ui.label("Deny Flag:");
                self.data_table_editor.show_flag_id_editor(
                    ui,
                    "detector_button_deny_flag_id",
                    deny_flag_id,
                    assets.tables,
                );
                ui.end_row();

                ui.label("Width:");
                ui.add(egui::DragValue::new(width).speed(1.0).range(0..=u16::MAX));
                ui.end_row();

                ui.label("Height:");
                ui.add(egui::DragValue::new(height).speed(1.0).range(0..=u16::MAX));
                ui.end_row();
            }

            RoomTriggerType::UnblockTiles {
                width,
                height,
                on_effect_id,
            } => {
                ui.label("On Effect:");
                self.show_effect_id_editor(
                    ui,
                    "unblock_tiles_on_effect_id",
                    on_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Width:");
                ui.add(egui::DragValue::new(width).speed(1.0).range(0..=u16::MAX));
                ui.end_row();

                ui.label("Height:");
                ui.add(egui::DragValue::new(height).speed(1.0).range(0..=u16::MAX));
                ui.end_row();
            }

            RoomTriggerType::DisableTileAnimation {
                width,
                height,
                on_effect_id,
            } => {
                ui.label("On Effect:");
                self.show_effect_id_editor(
                    ui,
                    "disable_tile_animation_on_effect_id",
                    on_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Width:");
                ui.add(egui::DragValue::new(width).speed(1.0).range(0..=u16::MAX));
                ui.end_row();

                ui.label("Height:");
                ui.add(egui::DragValue::new(height).speed(1.0).range(0..=u16::MAX));
                ui.end_row();
            }

            RoomTriggerType::ChangeTiles {
                map_index,
                tile_change_index,
                map_layer,
                on_effect_id,
            } => {
                ui.label("On Effect:");
                self.show_effect_id_editor(
                    ui,
                    "change_tiles_on_effect_id",
                    on_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Map:");
                self.show_trigger_map_index_editor(ui,
                    "change_tiles_map_index",
                    map_index,
                    assets.maps,
                    room_info.maps,
                );
                ui.end_row();

                ui.label("New tiles:");
                if let Some(map_data) = room_info.maps.get(*map_index as usize).and_then(|room_map| {
                    assets.maps.get(&room_map.map_id)
                }) {
                    self.show_trigger_tile_change_index_editor(
                        ui,
                        "change_tiles_tile_change_index",
                        tile_change_index,
                        map_data,
                    );
                } else {
                    ui.label("<invalid map>");
                }
                ui.end_row();

                ui.label("Layer:");
                self.show_map_layer_editor(ui, "change_tiles_map_layer", map_layer);
                ui.end_row();
            }

            RoomTriggerType::PlayOneShotAnimation {
                anim_id,
                anim_num,
                direction,
                layer,
                on_effect_id,
                set_effect_id,
            } => {
                ui.label("On Effect:");
                self.show_effect_id_editor(
                    ui,
                    "play_one_shot_animation_on_effect_id",
                    on_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Animation:");
                self.show_asset_id_editor(
                    ui,
                    "play_one_shot_animation_asset_id",
                    assets.animations,
                    &self.sorted_animation_ids,
                    anim_id,
                );
                ui.end_row();

                ui.label("Anim Num:");
                ui.add(egui::DragValue::new(anim_num).speed(1.0).range(0..=u16::MAX));
                ui.end_row();

                ui.label("Dir:");
                self.show_direction_editor(ui, "play_one_shot_animation_direction", direction);
                ui.end_row();

                ui.label("Layer:");
                self.show_animation_layer_editor(ui, "play_one_shot_animation_layer", layer);
                ui.end_row();

                ui.label("Set Effect:");
                self.show_effect_id_editor(
                    ui,
                    "play_one_shot_animation_set_effect_id",
                    set_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();
            }

            RoomTriggerType::StartAnimation {
                anim_id,
                anim_num,
                direction,
                layer,
                loop_index,
                loop_frame,
                pause,
                on_effect_id,
            } => {
                ui.label("On Effect:");
                self.show_effect_id_editor(
                    ui,
                    "start_animation_on_effect_id",
                    on_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Animation:");
                self.show_asset_id_editor(
                    ui,
                    "start_animation_asset_id",
                    assets.animations,
                    &self.sorted_animation_ids,
                    anim_id,
                );
                ui.end_row();

                ui.label("Anim Num:");
                ui.add(egui::DragValue::new(anim_num).speed(1.0).range(0..=u16::MAX));
                ui.end_row();

                ui.label("Dir:");
                self.show_direction_editor(ui, "start_animation_direction", direction);
                ui.end_row();

                ui.label("Layer:");
                self.show_animation_layer_editor(ui, "start_animation_layer", layer);
                ui.end_row();

                ui.label("Loop Index:");
                ui.add(egui::DragValue::new(loop_index).speed(1.0).range(0..=u16::MAX));
                ui.end_row();

                ui.label("Loop Frame:");
                ui.add(egui::DragValue::new(loop_frame).speed(1.0).range(0..=u16::MAX));
                ui.end_row();

                ui.label("Pause:");
                ui.add(egui::Checkbox::without_text(pause));
                ui.end_row();
            }

            RoomTriggerType::UpdateAnimation {
                anim_num,
                direction,
                layer,
                loop_index,
                loop_frame,
                pause,
                hide,
                on_effect_id,
            } => {
                ui.label("On Effect:");
                self.show_effect_id_editor(
                    ui,
                    "update_animation_on_effect_id",
                    on_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Anim Num:");
                ui.add(egui::DragValue::new(anim_num).speed(1.0).range(0..=u16::MAX));
                ui.end_row();

                ui.label("Dir:");
                self.show_direction_editor(ui, "update_animation_direction", direction);
                ui.end_row();

                ui.label("Layer:");
                self.show_animation_layer_editor(ui, "update_animation_layer", layer);
                ui.end_row();

                ui.label("Loop Index:");
                ui.add(egui::DragValue::new(loop_index).speed(1.0).range(0..=u16::MAX));
                ui.end_row();

                ui.label("Loop Frame:");
                ui.add(egui::DragValue::new(loop_frame).speed(1.0).range(0..=u16::MAX));
                ui.end_row();

                ui.label("Pause:");
                ui.add(egui::Checkbox::without_text(pause));
                ui.end_row();

                ui.label("Hide:");
                ui.add(egui::Checkbox::without_text(hide));
                ui.end_row();
            }

            RoomTriggerType::CancelAnimation {
                anim_num,
                on_effect_id,
            } => {
                ui.label("On Effect:");
                self.show_effect_id_editor(ui,
                    "cancel_animation_on_effect_id",
                    on_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Anim Num:");
                ui.add(egui::DragValue::new(anim_num).speed(1.0).range(0..=u16::MAX));
                ui.end_row();
            }

            RoomTriggerType::PlayCutscene {
                cutscene_index,
                on_effect_id,
                req_flag_id,
                deny_flag_id,
            } => {
                ui.label("On Effect:");
                self.show_effect_id_editor(
                    ui,
                    "play_cutscene_on_effect_id",
                    on_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Cutscene:");
                self.show_cutscene_index_editor(
                    ui,
                    "play_cutscene_asset_id",
                    room_info.cutscenes,
                    cutscene_index,
                );
                ui.end_row();

                ui.label("Req Flag:");
                self.data_table_editor.show_flag_id_editor(
                    ui,
                    "play_cutscene_req_flag_id",
                    req_flag_id,
                    assets.tables,
                );
                ui.end_row();

                ui.label("Deny Flag:");
                self.data_table_editor.show_flag_id_editor(
                    ui,
                    "play_cutscene_deny_flag_id",
                    deny_flag_id,
                    assets.tables,
                );
                ui.end_row();
            }

            RoomTriggerType::PlaySfx {
                sfx_id,
                sound_id,
                volume,
                pitch_shift,
                play_loop,
                on_effect_id,
            } => {
                ui.label("On Effect:");
                self.show_effect_id_editor(
                    ui,
                    "play_sfx_on_effect_id",
                    on_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Sound Id:");
                ui.add(egui::DragValue::new(sound_id).speed(1.0).range(0..=u16::MAX));
                ui.end_row();

                ui.label("Sfx:");
                self.show_asset_id_editor(
                    ui,
                    "play_sfx_asset_id",
                    assets.sfxs,
                    &self.sorted_sfx_ids,
                    sfx_id,
                );
                ui.end_row();

                ui.label("Volume:");
                self.show_fixpoint_hex_editor(ui, volume, 1, 2, 1..=u16::MAX, "");
                ui.end_row();

                ui.label("Pitch Shift:");
                self.show_fixpoint_hex_editor(ui, pitch_shift, 1, 3, 1..=u16::MAX, "");
                ui.end_row();

                ui.label("Loop:");
                ui.add(egui::Checkbox::without_text(play_loop));
                ui.end_row();
            }

            RoomTriggerType::StopSfx {
                sound_id,
                on_effect_id,
            } => {
                ui.label("On Effect:");
                self.show_effect_id_editor(
                    ui,
                    "stop_sfx_on_effect_id",
                    on_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Sound Id:");
                ui.add(egui::DragValue::new(sound_id).speed(1.0).range(0..=u16::MAX));
                ui.end_row();
            }

            RoomTriggerType::PlayMod {
                mod_data_id,
                volume,
                play_loop,
                suspend_on_pause,
                on_effect_id,
            } => {
                ui.label("On Effect:");
                self.show_effect_id_editor(
                    ui,
                    "play_mod_on_effect_id",
                    on_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("MOD:");
                self.show_asset_id_editor(
                    ui,
                    "play_mod_asset_id",
                    assets.mods,
                    &self.sorted_mod_ids,
                    mod_data_id,
                );
                ui.end_row();

                ui.label("Volume:");
                self.show_fixpoint_hex_editor(ui, volume, 1, 2, 1..=u16::MAX, "");
                ui.end_row();

                ui.label("Loop:");
                ui.add(egui::Checkbox::without_text(play_loop));
                ui.end_row();

                ui.label("Suspend:");
                ui.add(egui::Checkbox::without_text(suspend_on_pause)).on_hover_text("Suspend on game pause");
                ui.end_row();
            }

            RoomTriggerType::UpdateMod {
                volume,
                pause,
                play_loop,
                suspend_on_pause,
                on_effect_id,
            } => {
                ui.label("On Effect:");
                self.show_effect_id_editor(
                    ui,
                    "update_mod_on_effect_id",
                    on_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Pause:");
                ui.add(egui::Checkbox::without_text(pause));
                ui.end_row();

                ui.label("Volume:");
                self.show_fixpoint_hex_editor(ui, volume, 1, 2, 1..=u16::MAX, "");
                ui.end_row();

                ui.label("Loop:");
                ui.add(egui::Checkbox::without_text(play_loop));
                ui.end_row();

                ui.label("Suspend:");
                ui.add(egui::Checkbox::without_text(suspend_on_pause)).on_hover_text("Suspend on game pause");
                ui.end_row();
            }

            RoomTriggerType::StopMod {
                on_effect_id,
            } => {
                ui.label("On Effect:");
                self.show_effect_id_editor(
                    ui,
                    "stop_mod_on_effect_id",
                    on_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();
            }

            RoomTriggerType::GetUpgrade {
                get_upgrade_id,
                set_effect_id,
                req_effect_id,
                req_flag_id,
                deny_flag_id,
            } => {
                ui.label("Upgrade:");
                self.data_table_editor.show_upgrade_id_editor(
                    ui,
                    "get_upgrade_id",
                    get_upgrade_id,
                    assets.tables,
                );
                ui.end_row();

                ui.label("Set Effect:");
                self.show_effect_id_editor(
                    ui,
                    "get_upgrade_set_effect_id",
                    set_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Req Effect:");
                self.show_effect_id_editor(
                    ui,
                    "get_upgrade_req_effect_id",
                    req_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Req Flag:");
                self.data_table_editor.show_flag_id_editor(
                    ui,
                    "get_upgrade_req_flag_id",
                    req_flag_id,
                    assets.tables,
                );
                ui.end_row();

                ui.label("Deny Flag:");
                self.data_table_editor.show_flag_id_editor(
                    ui,
                    "get_upgrade_deny_flag_id",
                    deny_flag_id,
                    assets.tables,
                );
                ui.end_row();
            }

            RoomTriggerType::GetCollectable {
                get_collectable_id,
                interact_prompt_id,
                set_effect_id,
                req_effect_id,
                req_flag_id,
                deny_flag_id,
            } => {
                ui.label("Collectable:");
                self.data_table_editor.show_collectable_id_editor(
                    ui,
                    "get_collectable_id",
                    get_collectable_id,
                    assets.tables,
                );
                ui.end_row();

                ui.label("Prompt:");
                self.data_table_editor.show_prompt_id_editor(
                    ui,
                    "get_collectable_prompt_id",
                    interact_prompt_id,
                    assets.tables,
                );
                ui.end_row();

                ui.label("Set Effect:");
                self.show_effect_id_editor(
                    ui,
                    "get_collectable_set_effect_id",
                    set_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Req Effect:");
                self.show_effect_id_editor(
                    ui,
                    "get_collectable_req_effect_id",
                    req_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Req Flag:");
                self.data_table_editor.show_flag_id_editor(
                    ui,
                    "get_collectable_req_flag_id",
                    req_flag_id,
                    assets.tables,
                );
                ui.end_row();

                ui.label("Deny Flag:");
                self.data_table_editor.show_flag_id_editor(
                    ui,
                    "get_upgrade_deny_flag_id",
                    deny_flag_id,
                    assets.tables,
                );
                ui.end_row();
            }

            RoomTriggerType::GetPickup {
                get_pickup_id,
                respawn_delay,
                value,
                set_effect_id,
                req_effect_id,
                req_flag_id,
                deny_flag_id,
            } => {
                ui.label("Pickup:");
                self.data_table_editor.show_pickup_id_editor(
                    ui,
                    "get_pickup_id",
                    get_pickup_id,
                    assets.tables,
                );
                ui.end_row();

                ui.label("Respawn:");
                ui.add(egui::DragValue::new(respawn_delay).speed(1.0).range(0..=u16::MAX));
                ui.end_row();

                ui.label("Value:");
                ui.add(egui::DragValue::new(value).speed(1.0).range(0..=u16::MAX));
                ui.end_row();

                ui.label("Set Effect:");
                self.show_effect_id_editor(
                    ui,
                    "get_pickup_set_effect_id",
                    set_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Req Effect:");
                self.show_effect_id_editor(
                    ui,
                    "get_pickup_req_effect_id",
                    req_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Req Flag:");
                self.data_table_editor.show_flag_id_editor(
                    ui,
                    "get_pickup_req_flag_id",
                    req_flag_id,
                    assets.tables,
                );
                ui.end_row();

                ui.label("Deny Flag:");
                self.data_table_editor.show_flag_id_editor(
                    ui,
                    "get_upgrade_deny_flag_id",
                    deny_flag_id,
                    assets.tables,
                );
                ui.end_row();
            }

            RoomTriggerType::DelayEffect {
                set_effect_id,
                delay_frames,
                on_effect_id,
            } => {
                ui.label("On Effect:");
                self.show_effect_id_editor(
                    ui,
                    "delay_effect_on_effect_id",
                    on_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Set Effect:");
                self.show_effect_id_editor(
                    ui,
                    "delay_effect_set_effect_id",
                    set_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Delay Frames:");
                ui.add(egui::DragValue::new(delay_frames).speed(1.0).range(1..=u16::MAX));
                ui.end_row();
            }

            RoomTriggerType::SetEffect {
                set_effect_id,
                on_effect_id,
                req_flag_id,
                deny_flag_id,
                req_upgrade_id,
                req_collectable_id,
            } => {
                ui.label("On Effect:");
                self.show_effect_id_editor(
                    ui,
                    "set_effect_on_effect_id",
                    on_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Set Effect:");
                self.show_effect_id_editor(
                    ui,
                    "set_effect_id",
                    set_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Req Flag:");
                self.data_table_editor.show_flag_id_editor(
                    ui,
                    "set_effect_req_flag_id",
                    req_flag_id,
                    assets.tables,
                );
                ui.end_row();

                ui.label("Deny Flag:");
                self.data_table_editor.show_flag_id_editor(
                    ui,
                    "set_effect_deny_flag_id",
                    deny_flag_id,
                    assets.tables,
                );
                ui.end_row();

                ui.label("Req Upgrade:");
                self.data_table_editor.show_upgrade_id_editor(
                    ui,
                    "set_effect_req_upgrade_id",
                    req_upgrade_id,
                    assets.tables,
                );
                ui.end_row();

                ui.label("Req Collectable:");
                self.data_table_editor.show_collectable_id_editor(
                    ui,
                    "set_effect_req_collectable_id",
                    req_collectable_id,
                    assets.tables,
                );
                ui.end_row();
            }

            RoomTriggerType::SetFlag {
                set_flag_id,
                on_effect_id,
            } => {
                ui.label("On Effect:");
                self.show_effect_id_editor(
                    ui,
                    "set_flag_on_effect_id",
                    on_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();

                ui.label("Set Flag:");
                self.data_table_editor.show_flag_id_editor(
                    ui,
                    "set_flag_id",
                    set_flag_id,
                    assets.tables,
                );
                ui.end_row();
            }

            RoomTriggerType::SaveGame {
                on_effect_id,
            } => {
                ui.label("On Effect:");
                self.show_effect_id_editor(
                    ui,
                    "save_game_on_effect_id",
                    on_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();
            }
        }

        ui.label("X:"); ui.add(egui::DragValue::new(&mut trigger.x).speed(1.0).range(-256..=i16::MAX)); ui.end_row();
        ui.label("Y:"); ui.add(egui::DragValue::new(&mut trigger.y).speed(1.0).range(-256..=i16::MAX)); ui.end_row();
    }

    fn show_trigger_properties(
        &self,
        ui: &mut egui::Ui,
        trg_index: usize,
        room: &mut Room,
        asset_ids: &DataAssetIdCollection,
        assets: &RoomEditorAssetLists
    ) -> Option<()> {
        let trigger = room.triggers.get_mut(trg_index)?;

        egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
            egui::Grid::new(format!("editor_{}_trg_prop_grid", self.asset_id))
                .num_columns(2)
                .spacing([8.0, 2.0])
                .show(ui, |ui| {
                    let room_info = RoomTriggerEditorInfo {
                        maps: &room.maps,
                        cutscenes: &room.cutscenes,
                        effects: &room.effects,
                    };
                    self.show_trigger_properties_grid(ui, trigger, asset_ids, assets, &room_info);
                });
            ui.add_space(8.0);
        });
        None
    }

    fn show_item_properties(
        &self,
        ui: &mut egui::Ui,
        room: &mut Room,
        asset_ids: &DataAssetIdCollection,
        assets: &RoomEditorAssetLists,
    ) {
        match self.room_editor.get_selected_item() {
            RoomItemRef::None | RoomItemRef::Screen => {
                egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                    ui.label("No item selected");
                });
            }
            RoomItemRef::Map(map_index) => {
                self.show_map_properties(ui, map_index, room, assets.maps);
            },
            RoomItemRef::Trigger(trg_index) => {
                self.show_trigger_properties(ui, trg_index, room, asset_ids, assets);
            },
        }
    }

    fn show_maps_toolbar(&mut self, ui: &mut egui::Ui, wc: &mut WindowContext, room: &Room) {
        egui::Panel::top(format!("editor_panel_{}_maps_toolbar", self.asset_id)).show(ui, |ui| {
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                let spacing = ui.spacing().item_spacing;
                ui.spacing_mut().item_spacing = egui::Vec2::new(1.0, 0.0);

                ui.add_space(2.0);
                if ui.add(egui::Button::image_and_text(IMAGES.lock, "Maps")
                          .selected(self.room_editor.lock_maps)
                          .frame_when_inactive(self.room_editor.lock_maps))
                    .on_hover_text("Lock maps in place").clicked() {
                        self.room_editor.lock_maps = ! self.room_editor.lock_maps;
                    }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                    ui.horizontal(|ui| {
                        if ui.add(egui::Button::image(IMAGES.tile_anim)
                            .selected(self.room_editor.display.has_bits(RoomDisplay::ANIMATE_TILES))
                            .frame_when_inactive(self.room_editor.display.has_bits(RoomDisplay::ANIMATE_TILES)))
                            .on_hover_text("Animate tiles").clicked() {
                                self.room_editor.display.toggle(RoomDisplay::ANIMATE_TILES);
                            }

                        ui.separator();

                        if ui.add(egui::Button::image(IMAGES.screen)
                            .selected(self.room_editor.display.has_bits(RoomDisplay::SCREEN))
                            .frame_when_inactive(self.room_editor.display.has_bits(RoomDisplay::SCREEN)))
                            .on_hover_text("Show screen size").clicked() {
                                self.room_editor.display.toggle(RoomDisplay::SCREEN);
                            }
                        if ui.add(egui::Button::image(IMAGES.grid)
                            .selected(self.room_editor.display.has_bits(RoomDisplay::GRID))
                            .frame_when_inactive(self.room_editor.display.has_bits(RoomDisplay::GRID)))
                            .on_hover_text("Show grid").clicked() {
                                self.room_editor.display.toggle(RoomDisplay::GRID);
                            }
                        if ui.add(egui::Button::image(IMAGES.select)
                            .selected(self.room_editor.display.has_bits(RoomDisplay::TRIGGER_BOXES))
                            .frame_when_inactive(self.room_editor.display.has_bits(RoomDisplay::TRIGGER_BOXES)))
                            .on_hover_text("Show triggers boxes").clicked() {
                                self.room_editor.display.toggle(RoomDisplay::TRIGGER_BOXES);
                            }
                        if ui.add(egui::Button::image(IMAGES.sprite)
                            .selected(self.room_editor.display.has_bits(RoomDisplay::TRIGGER_IMAGES))
                            .frame_when_inactive(self.room_editor.display.has_bits(RoomDisplay::TRIGGER_IMAGES)))
                            .on_hover_text("Show trigger images").clicked() {
                                self.room_editor.display.toggle(RoomDisplay::TRIGGER_IMAGES);
                            }
                        if ui.add(egui::Button::image(IMAGES.layer_fx)
                            .selected(self.room_editor.display.has_bits(RoomDisplay::EFFECTS))
                            .frame_when_inactive(self.room_editor.display.has_bits(RoomDisplay::EFFECTS)))
                            .on_hover_text("Show collision").clicked() {
                                self.room_editor.display.toggle(RoomDisplay::EFFECTS);
                            }
                        if ui.add(egui::Button::image(IMAGES.layer_para)
                            .selected(self.room_editor.display.has_bits(RoomDisplay::PARALLAX))
                            .frame_when_inactive(self.room_editor.display.has_bits(RoomDisplay::PARALLAX)))
                            .on_hover_text("Show parallax").clicked() {
                                self.room_editor.display.toggle(RoomDisplay::PARALLAX);
                            }
                        if ui.add(egui::Button::image(IMAGES.layer_bb)
                            .selected(self.room_editor.display.has_bits(RoomDisplay::BACK_BACKGROUND))
                            .frame_when_inactive(self.room_editor.display.has_bits(RoomDisplay::BACK_BACKGROUND)))
                            .on_hover_text("Show 2nd background").clicked() {
                                self.room_editor.display.toggle(RoomDisplay::BACK_BACKGROUND);
                            }
                        if ui.add(egui::Button::image(IMAGES.layer_bg)
                            .selected(self.room_editor.display.has_bits(RoomDisplay::BACKGROUND))
                            .frame_when_inactive(self.room_editor.display.has_bits(RoomDisplay::BACKGROUND)))
                            .on_hover_text("Show background").clicked() {
                                self.room_editor.display.toggle(RoomDisplay::BACKGROUND);
                            }
                        if ui.add(egui::Button::image(IMAGES.layer_fg)
                            .selected(self.room_editor.display.has_bits(RoomDisplay::FOREGROUND))
                            .frame_when_inactive(self.room_editor.display.has_bits(RoomDisplay::FOREGROUND)))
                            .on_hover_text("Show foreground").clicked() {
                                self.room_editor.display.toggle(RoomDisplay::FOREGROUND);
                            }

                        ui.add_space(1.0);
                        ui.label("Display:");

                        ui.add_space(2.0);
                        ui.separator();
                        ui.add_space(2.0);

                        let cur_zoom_name = if let Some(zoom) = ZOOM_OPTIONS.iter().find(|&z| *z == self.room_editor.zoom) {
                            &format!("{:3.2}x", zoom)
                        } else {
                            "custom"
                        };
                        egui::ComboBox::from_id_salt(format!("room_editor_{}_zoom_combo", self.asset_id))
                            .selected_text(cur_zoom_name)
                            .width(60.0)
                            .show_ui(ui, |ui| {
                                for zoom in ZOOM_OPTIONS {
                                    ui.selectable_value(&mut self.room_editor.zoom, *zoom, format!("{:3.2}x", zoom));
                                }
                            });
                        ui.add_space(1.0);
                        ui.label("Zoom:");

                        ui.add_space(5.0);
                        ui.separator();
                        ui.add_space(5.0);

                        if ui.button("\u{23f5}").on_hover_text("Test Room").clicked() {
                            wc.add_editor_action(EditorAction::StartGameRunnerOnRoom { room_id: room.asset.id });
                        }
                    });
                });
                ui.spacing_mut().item_spacing = spacing;
            });

            ui.add_space(0.0);  // don't remove this, it's necessary
        });
    }

    fn show_maps_tab(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        dialogs: &mut Dialogs,
        room: &mut Room,
        asset_ids: &DataAssetIdCollection,
        assets: &RoomEditorAssetLists
    ) {
        self.show_maps_toolbar(ui, wc, room);

        // map/trigger tree
        egui::Panel::left(format!("editor_panel_{}_trigger_tree", self.asset_id))
            .resizable(true)
            .default_size(Self::TRIGGER_TREE_PANEL_WIDTH)
            .show(ui, |ui| {
                ui.add_space(5.0);
                egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                    let (change_maps, sel_map) = self.show_map_tree(ui, room, assets.maps);
                    let trigger_action = self.show_trigger_tree(ui, room);

                    if change_maps { dialogs.map_selection_dialog.set_open(wc, room, assets.maps); }
                    if let Some(map_index) = sel_map {
                        self.room_editor.set_selected_item(RoomItemRef::Map(map_index), true);
                        self.clear_sorted_ids();
                    }
                    match trigger_action {
                        TriggerTreeAction::Add(folder_id) => { self.add_trigger(room, folder_id); }
                        TriggerTreeAction::Select(trg_index) => {
                            self.room_editor.set_selected_item(RoomItemRef::Trigger(trg_index), true);
                            self.clear_sorted_ids();
                        }
                        TriggerTreeAction::Duplicate(trg_index) => {
                            self.duplicate_trigger(room, trg_index);
                        }
                        TriggerTreeAction::Remove(trg_index) => {
                            self.remove_trigger(room, trg_index);
                        }
                        TriggerTreeAction::None => {}
                    }
                });
            });

        // trigger properties
        egui::Panel::left(format!("editor_panel_{}_trigger_properties", self.asset_id))
            .resizable(true)
            .default_size(Self::TRIGGER_PROPERTIES_PANEL_WIDTH)
            .show(ui, |ui| {
                ui.add_space(5.0);
                self.show_item_properties(ui, room, asset_ids, assets);
            });

        // body:
        egui::CentralPanel::default().show(ui, |ui| {
            self.room_editor.show(ui, wc, room, assets);
        });
    }

    // ================================================================
    // === PARALLAX
    // ================================================================

    fn show_parallax_toolbar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top(format!("editor_panel_{}_parallax_toolbar", self.asset_id)).show(ui, |ui| {
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                let spacing = ui.spacing().item_spacing;
                ui.spacing_mut().item_spacing = egui::Vec2::new(1.0, 0.0);

                ui.label("Tool:");
                ui.add_space(2.0);

                if ui.add(egui::Button::image(IMAGES.pen)
                          .selected(self.para_editor.tool == RoomParallaxTool::Pencil)
                          .frame_when_inactive(self.para_editor.tool == RoomParallaxTool::Pencil))
                    .on_hover_text("Pencil (A)").clicked() {
                        self.para_editor.set_tool(RoomParallaxTool::Pencil);
                    }

                if ui.add(egui::Button::image(IMAGES.select)
                          .selected(self.para_editor.tool == RoomParallaxTool::Select)
                          .frame_when_inactive(self.para_editor.tool == RoomParallaxTool::Select))
                    .on_hover_text("Select (D)").clicked() {
                        self.para_editor.set_tool(RoomParallaxTool::Select);
                    }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                    ui.horizontal(|ui| {
                        if ui.add(egui::Button::image(IMAGES.grid)
                            .selected(self.para_editor.display.has_bits(RoomParallaxDisplay::GRID))
                            .frame_when_inactive(self.para_editor.display.has_bits(RoomParallaxDisplay::GRID)))
                            .on_hover_text("Show grid").clicked() {
                                self.para_editor.display.toggle(RoomParallaxDisplay::GRID);
                            }
                        ui.label("Display:");

                        ui.add_space(2.0);
                        ui.separator();
                        ui.add_space(2.0);

                        let cur_zoom_name = if let Some(zoom) = ZOOM_OPTIONS.iter().find(|&z| *z == self.para_editor.zoom) {
                            &format!("{:3.2}x", zoom)
                        } else {
                            "custom"
                        };
                        egui::ComboBox::from_id_salt(format!("room_editor_{}_para_zoom_combo", self.asset_id))
                            .selected_text(cur_zoom_name)
                            .width(60.0)
                            .show_ui(ui, |ui| {
                                for zoom in ZOOM_OPTIONS {
                                    ui.selectable_value(&mut self.para_editor.zoom, *zoom, format!("{:3.2}x", zoom));
                                }
                            });
                        ui.add_space(1.0);
                        ui.label("Zoom:");
                    });
                });
                ui.spacing_mut().item_spacing = spacing;
            });

            ui.add_space(0.0);  // don't remove this, it's necessary
        });
    }

    fn show_parallax_tab(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        _dialogs: &mut Dialogs,
        room: &mut Room,
        _asset_ids: &DataAssetIdCollection,
        assets: &RoomEditorAssetLists
    ) {
        self.show_parallax_toolbar(ui);

        egui::Panel::left(format!("editor_panel_{}_parallax_left", self.asset_id)).resizable(false).show(ui, |ui| {
            ui.add_space(5.0);
            if let Some(tileset) = room.parallax.tileset_id.and_then(|tileset_id| assets.tilesets.get(&tileset_id)) {
                if let ImagePickerSelection::Some(tile) = self.tile_picker_popup.show_anchor(
                    ui,
                    wc,
                    "Select...",
                    tileset,
                    self.tile_picker.get_selected_image_l()
                ) {
                    self.tile_picker.set_selected_image_l(ImagePickerSelection::Some(tile));
                }

                if self.tile_picker.selection_set != 0 {
                    self.tile_picker.selection_set = 0;
                    self.tile_picker.force_selection_into_visibility();
                }
                self.tile_picker.show(ui, wc, tileset, None);
            }
            self.para_editor.left_draw_tile = Self::image_selection_to_tile(self.tile_picker.get_selected_image_l());
            self.para_editor.right_draw_tile = Self::image_selection_to_tile(self.tile_picker.get_selected_image_r());
        });

        egui::CentralPanel::default().show(ui, |ui| {
            self.para_editor.show(ui, wc, room, assets.tilesets);
            if self.para_editor.left_draw_tile_changed {
                self.para_editor.left_draw_tile_changed = false;
                self.tile_picker.set_selected_image_l(Self::tile_to_image_selection(self.para_editor.left_draw_tile));
            }
            if self.para_editor.right_draw_tile_changed {
                self.para_editor.right_draw_tile_changed = false;
                self.tile_picker.set_selected_image_r(Self::tile_to_image_selection(self.para_editor.right_draw_tile));
            }
        });

        if room.parallax.tileset_id.is_some() && wc.is_editor_on_top(self.asset_id) {
            self.para_editor.handle_keyboard(ui, wc, room);
        }
    }

    // ================================================================
    // === CUTSCENES
    // ================================================================

    fn show_cutscene_action_properties(
        &self,
        ui: &mut egui::Ui,
        _wc: &mut WindowContext,
        action: &mut RoomCutsceneAction,
        asset_ids: &DataAssetIdCollection,
        assets: &RoomEditorAssetLists,
        room_info: &RoomCutsceneActionEditorInfo,
    ) {
        ui.label("Type:");
        let mut type_sel = RoomCutsceneActionTypeSel::from_action_type(&action.action_type);
        egui::ComboBox::from_id_salt(format!("editor_{}_cs_action_prop_type", self.asset_id))
            .selected_text(type_sel.text())
            .show_ui(ui, |ui| {
                for sel in RoomCutsceneActionTypeSel::items() {
                    ui.selectable_value(&mut type_sel, sel, sel.text());
                }
            });
        type_sel.convert_action_type(&mut action.action_type, asset_ids);
        ui.end_row();

        match &mut action.action_type {
            RoomCutsceneActionType::Unknown { data0, data1, data2, data3, data4, data5 } => {
                ui.label("Data0:"); ui.add(egui::DragValue::new(data0).speed(1.0).range(0..=u16::MAX)); ui.end_row();
                ui.label("Data1:"); ui.add(egui::DragValue::new(data1).speed(1.0).range(0..=u16::MAX)); ui.end_row();
                ui.label("Data2:"); ui.add(egui::DragValue::new(data2).speed(1.0).range(0..=u16::MAX)); ui.end_row();
                ui.label("Data3:"); ui.add(egui::DragValue::new(data3).speed(1.0).range(0..=u16::MAX)); ui.end_row();
                ui.label("Data4:"); ui.add(egui::DragValue::new(data4).speed(1.0).range(0..=u16::MAX)); ui.end_row();
                ui.label("Data5:"); ui.add(egui::DragValue::new(data5).speed(1.0).range(0..=u16::MAX)); ui.end_row();
            }

            RoomCutsceneActionType::WaitFrames { num_frames } => {
                ui.label("Num Frames:");
                ui.add(egui::DragValue::new(num_frames).speed(1.0).range(0..=u16::MAX));
                ui.end_row();
            }

            RoomCutsceneActionType::WaitPlayerAnimationEnd {} => {
            }

            RoomCutsceneActionType::SetDarkness { enemy_num, radius, fall_off, off_x, off_y } => {
                ui.label("Enemy Num:");
                ui.add(egui::DragValue::new(enemy_num).speed(1.0).range(0..=u16::MAX));
                ui.end_row();

                ui.label("Radius:");
                ui.add(egui::DragValue::new(radius).speed(1.0).range(0..=1000));
                ui.end_row();

                ui.label("Fall off:");
                ui.add(egui::DragValue::new(fall_off).speed(1.0).range(0..=u8::MAX));
                ui.end_row();

                ui.label("Offset X:");
                ui.add(egui::DragValue::new(off_x).speed(1.0).range(i8::MIN..=i8::MAX));
                ui.end_row();

                ui.label("Offset y:");
                ui.add(egui::DragValue::new(off_y).speed(1.0).range(i8::MIN..=i8::MAX));
                ui.end_row();
            }

            RoomCutsceneActionType::MoveDarkness { off_x, off_y, speed } => {
                ui.label("Offset X:");
                ui.add(egui::DragValue::new(off_x).speed(1.0).range(i8::MIN..=i8::MAX));
                ui.end_row();

                ui.label("Offset y:");
                ui.add(egui::DragValue::new(off_y).speed(1.0).range(i8::MIN..=i8::MAX));
                ui.end_row();

                ui.label("Speed:");
                self.show_fixpoint_hex_editor(ui, speed, 1, 2, 1..=u16::MAX, "px/frame");
                ui.end_row();
            }

            RoomCutsceneActionType::ResizeDarkness { radius, speed } => {
                ui.label("Radius:");
                ui.add(egui::DragValue::new(radius).speed(1.0).range(0..=1000));
                ui.end_row();

                ui.label("Speed:");
                self.show_fixpoint_hex_editor(ui, speed, 1, 2, 1..=u16::MAX, "px/frame");
                ui.end_row();
            }

            RoomCutsceneActionType::SetPlayerState { state, stop_movement } => {
                ui.label("State:");
                ui.add(egui::DragValue::new(state).speed(1.0).range(0..=u8::MAX));
                ui.end_row();

                ui.label("Stop:");
                ui.add(egui::Checkbox::without_text(stop_movement));
                ui.end_row();
            }

            RoomCutsceneActionType::ActivateEffect { set_effect_id } => {
                ui.label("Set Effect:");
                self.show_effect_id_editor(
                    ui,
                    "cutscene_action_effect_id",
                    set_effect_id,
                    assets.tables,
                    room_info.effects,
                );
                ui.end_row();
            }

            RoomCutsceneActionType::SetHudEnabled { enabled } => {
                ui.label("Enabled:");
                let mut checked = *enabled != 0;
                ui.add(egui::Checkbox::without_text(&mut checked));
                *enabled = if checked { 1 } else { 0 };
                ui.end_row();
            }
        }
    }

    fn show_cutscenes_list(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        dialogs: &mut Dialogs,
        room: &mut Room,
    ) {
        ui.horizontal(|ui| {
            ui.label("Cutscenes");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                ui.horizontal(|ui| {
                    if ui.add(
                        egui::Button::image(IMAGES.add).frame_when_inactive(false)
                    ).on_hover_text("Add cutscene").clicked() {
                        room.cutscenes.push(RoomCutscene {
                            name_id: String::from("new_cutscene"),
                            actions: Vec::new(),
                        });
                    }
                });
            });
        });
        ui.separator();
        egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
            let mut item_action = CutsceneListItemAction::None;
            for (cutscene_index, cutscene) in room.cutscenes.iter().enumerate() {
                ui.horizontal(|ui| {
                    let button = egui::Button::new(&cutscene.name_id)
                        .selected(self.selected_cutscene == cutscene_index)
                        .frame_when_inactive(self.selected_cutscene == cutscene_index)
                        .gap(8.0);
                    let resp = ui.add(button);
                    egui::Popup::context_menu(&resp).show(|ui| {
                        if ui.add(menu_item(IMAGES.pen, " Properties")).clicked() {
                            item_action = CutsceneListItemAction::Edit(cutscene_index);
                        }
                        ui.separator();
                        if ui.add(menu_item(IMAGES.trash, " Remove")).clicked() {
                            item_action = CutsceneListItemAction::Remove(cutscene_index);
                        }
                    });
                    if resp.clicked() && self.selected_cutscene != cutscene_index {
                        self.selected_cutscene = cutscene_index;
                        self.selected_action = 0;
                    }
                });
            }
            match item_action {
                CutsceneListItemAction::None => {}
                CutsceneListItemAction::AddAbove(_) => {}
                CutsceneListItemAction::AddBelow(_) => {}
                CutsceneListItemAction::MoveUp(_) => {}
                CutsceneListItemAction::MoveDown(_) => {}
                CutsceneListItemAction::Remove(cutscene_index) => {
                    room.cutscenes.remove(cutscene_index);
                    if self.selected_cutscene > cutscene_index || self.selected_cutscene >= room.cutscenes.len() {
                        self.selected_cutscene = self.selected_cutscene.saturating_sub(1);
                    }
                }
                CutsceneListItemAction::Edit(cutscene_index) => {
                    dialogs.cutscene_properties_dialog.set_open(wc, room, cutscene_index);
                }
            }
        });
    }

    fn show_cutscene_timeline(
        &mut self,
        ui: &mut egui::Ui,
        _wc: &mut WindowContext,
        _dialogs: &mut Dialogs,
        room: &mut Room,
        assets: &RoomEditorAssetLists
    ) {
        ui.horizontal(|ui| {
            ui.label("Timeline");
            if let Some(cutscene) = room.cutscenes.get_mut(self.selected_cutscene) {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                    ui.horizontal(|ui| {
                        if ui.add(
                            egui::Button::image(IMAGES.add).frame_when_inactive(false)
                        ).on_hover_text("Add action").clicked() {
                            self.selected_action = cutscene.actions.len();
                            cutscene.actions.push(RoomCutsceneAction::new());
                        }
                    });
                });
            }
        });
        ui.separator();

        egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
            if let Some(cutscene) = room.cutscenes.get_mut(self.selected_cutscene) {
                let mut item_action = CutsceneListItemAction::None;
                egui::Grid::new(format!("editor_{}_cutscene_timeline_grid", self.asset_id))
                    .num_columns(4)
                    .spacing([0.0, 2.0])
                    .show(ui, |ui| {
                        for (action_index, action) in cutscene.actions.iter().enumerate() {
                            if ui.add_enabled(
                                action_index > 0,
                                egui::Button::image(IMAGES.arrow_up)
                            ).on_hover_text("Move up").clicked() {
                                item_action = CutsceneListItemAction::MoveUp(action_index);
                            }

                            if ui.add_enabled(
                                action_index+1 < cutscene.actions.len(),
                                egui::Button::image(IMAGES.arrow_down)
                            ).on_hover_text("Move down").clicked() {
                                item_action = CutsceneListItemAction::MoveDown(action_index);
                            }

                            let sel = RoomCutsceneActionTypeSel::from_action_type(&action.action_type);
                            let button = egui::Button::new(sel.text())
                                .selected(self.selected_action == action_index)
                                .frame_when_inactive(self.selected_action == action_index)
                                .gap(8.0);
                            let resp = ui.add(button);
                            egui::Popup::context_menu(&resp).show(|ui| {
                                if ui.add(menu_item(IMAGES.add, " Add above")).clicked() {
                                    item_action = CutsceneListItemAction::AddAbove(action_index);
                                }
                                if ui.add(menu_item(IMAGES.add, " Add below")).clicked() {
                                    item_action = CutsceneListItemAction::AddBelow(action_index);
                                }
                                ui.separator();
                                if ui.add(menu_item(IMAGES.trash, " Remove")).clicked() {
                                    item_action = CutsceneListItemAction::Remove(action_index);
                                }
                            });
                            if resp.clicked() || resp.secondary_clicked() {
                                self.selected_action = action_index;
                            }

                            ui.horizontal(|ui| {
                                ui.add_space(8.0);
                                match action.action_type {
                                    RoomCutsceneActionType::Unknown { .. } |
                                    RoomCutsceneActionType::WaitPlayerAnimationEnd { .. } => {
                                    }

                                    RoomCutsceneActionType::WaitFrames { num_frames } => {
                                        let mut num_buf = NumBuffer::new();
                                        ui.label(num_frames.format_into(&mut num_buf));
                                    }

                                    RoomCutsceneActionType::SetDarkness { enemy_num, radius, off_x, off_y, .. } => {
                                        if enemy_num == u16::MAX {
                                            ui.label(format!("player {} ({},{})", radius, off_x, off_y));
                                        } else {
                                            ui.label(format!("enemy<{}> {} ({},{})", enemy_num, radius, off_x, off_y));
                                        }
                                    }

                                    RoomCutsceneActionType::MoveDarkness { off_x, off_y, .. } => {
                                        ui.label(format!("({},{})", off_x, off_y));
                                    }

                                    RoomCutsceneActionType::ResizeDarkness { radius, .. } => {
                                        let mut num_buf = NumBuffer::new();
                                        ui.label(radius.format_into(&mut num_buf));
                                    }

                                    RoomCutsceneActionType::SetPlayerState { state, .. } => {
                                        let mut num_buf = NumBuffer::new();
                                        ui.label(state.format_into(&mut num_buf));
                                    }

                                    RoomCutsceneActionType::ActivateEffect { set_effect_id } => {
                                        let mut num_buf = NumBuffer::new();
                                        let maybe_name = if set_effect_id >= Room::LOCAL_EFFECT_ID_START {
                                            room.effects.get((set_effect_id - Room::LOCAL_EFFECT_ID_START) as usize)
                                                .map(|name| name.as_str())
                                        } else {
                                            assets.tables.effect.names.get(set_effect_id as usize)
                                                .map(|name| name.as_str())
                                        };
                                        let name = maybe_name.unwrap_or_else(|| {
                                            set_effect_id.format_into(&mut num_buf)
                                        });
                                        ui.label(name);
                                    }

                                    RoomCutsceneActionType::SetHudEnabled { enabled } => {
                                        ui.label(if enabled != 0 { "enabled" } else { "disabled" });
                                    }
                                }
                            });

                            ui.end_row();
                        }
                    });
                ui.add_space(4.0);

                match item_action {
                    CutsceneListItemAction::None => {}
                    CutsceneListItemAction::Edit(_) => {}
                    CutsceneListItemAction::AddAbove(action_index) => {
                        cutscene.actions.insert(action_index, RoomCutsceneAction::new());
                        self.selected_action = action_index;
                    }
                    CutsceneListItemAction::AddBelow(action_index) => {
                        cutscene.actions.insert(action_index+1, RoomCutsceneAction::new());
                        self.selected_action = action_index+1;
                    }
                    CutsceneListItemAction::Remove(action_index) => {
                        cutscene.actions.remove(action_index);
                        if self.selected_action > action_index || self.selected_action >= cutscene.actions.len() {
                            self.selected_action = self.selected_action.saturating_sub(1);
                        }
                    }
                    CutsceneListItemAction::MoveUp(action_index) => {
                        if action_index > 0 {
                            cutscene.actions.swap(action_index - 1, action_index);
                            self.selected_action = action_index - 1;
                        }
                    }
                    CutsceneListItemAction::MoveDown(action_index) => {
                        if action_index+1 < cutscene.actions.len() {
                            cutscene.actions.swap(action_index, action_index + 1);
                            self.selected_action = action_index + 1;
                        }
                    }
                }
            }
        });
    }

    fn show_cutscenes_tab(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        dialogs: &mut Dialogs,
        room: &mut Room,
        asset_ids: &DataAssetIdCollection,
        assets: &RoomEditorAssetLists
    ) {
        egui::Panel::left(format!("editor_panel_{}_cutscenes_list", self.asset_id))
            .resizable(true)
            .default_size(Self::CUTSCENE_LIST_PANEL_WIDTH)
            .show(ui, |ui| {
                ui.add_space(5.0);
                self.show_cutscenes_list(ui, wc, dialogs, room);
            });

        egui::Panel::left(format!("editor_panel_{}_cutscenes_timeline", self.asset_id))
            .resizable(true)
            .default_size(Self::CUTSCENE_TIMELINE_PANEL_WIDTH)
            .show(ui, |ui| {
                ui.add_space(5.0);
                self.show_cutscene_timeline(ui, wc, dialogs, room, assets);
            });

        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Action");
            });
            ui.separator();
            egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                if let Some(cutscene) = room.cutscenes.get_mut(self.selected_cutscene) &&
                    let Some(action) = cutscene.actions.get_mut(self.selected_action) {
                        egui::Grid::new(format!("editor_{}_cutscene_action_prop_grid", self.asset_id))
                            .num_columns(2)
                            .spacing([8.0, 2.0])
                            .show(ui, |ui| {
                                let room_info = RoomCutsceneActionEditorInfo {
                                    effects: &room.effects,
                                };
                                self.show_cutscene_action_properties(ui, wc, action, asset_ids, assets, &room_info);
                            });
                    }
            });
        });
    }

    // ================================================================
    // === EFFECTS
    // ================================================================

    fn get_new_effect_name_id(effects: &[String], base: &str) -> String {
        use std::fmt::Write;

        let mut num: usize = 1;
        let mut new_name_id = String::new();
        loop {
            new_name_id.replace_range(.., base);
            if write!(new_name_id, "{}", num).is_err() { break; }
            if effects.iter().find(|&eff| eff == &new_name_id).is_none() { break; }
            num += 1;
        }
        new_name_id
    }

    fn add_effect(&mut self, room: &mut Room, folder_id: Option<TreeViewFolderId>) {
        self.selected_effect = Some(room.effects.len());
        let def_name = if let Some(folder_name) = folder_id.and_then(|folder_id| self.effect_tree.get_node_name(folder_id)) {
            &format!("{}/new_effect", folder_name)
        } else {
            "new_effect"
        };
        room.effects.push(Self::get_new_effect_name_id(&room.effects, def_name));
    }

    fn remove_effect(&mut self, room: &mut Room, effect_index: usize) {
        if effect_index < room.effects.len() {
            room.effects.remove(effect_index);
        }
        fix_room_after_data_table_item_removed(
            room,
            DataTableReference::Effects,
            effect_index + Room::LOCAL_EFFECT_ID_START as usize,
        );
    }

    fn show_effect_tree(&mut self, ui: &mut egui::Ui, room: &Room) -> EffectTreeAction {
        self.effect_tree.update_items(&room.effects);

        let is_folder_open = |folder: &TreeViewFolder| { folder.level == 0 };
        let mut folder_action = EffectTreeAction::None;
        let mut show_folder = |ui: &mut egui::Ui, folder: &TreeViewFolder| -> egui::Response {
            let resp = ui.add(egui::Label::new(&folder.display_name).selectable(false).sense(egui::Sense::click()));
            egui::Popup::context_menu(&resp).show(|ui| {
                if ui.add(menu_item(IMAGES.room_effect, " Add effect")).clicked() {
                    folder_action = EffectTreeAction::Add(Some(folder.node_id));
                }
            });
            resp
        };
        let mut item_action = EffectTreeAction::None;
        let mut show_item = |ui: &mut egui::Ui, _folder: &TreeViewFolder, item: &TreeViewItem, _scroll_to_expanded: bool| {
            let mut selected = self.selected_effect.is_some_and(|index| index == item.item_id);
            let button = egui::Button::new(&item.display_name)
                .frame_when_inactive(selected)
                .selected(selected)
                .frame(true);
            let resp = ui.add(button);
            if resp.clicked() {
                selected = ! selected;
                item_action = EffectTreeAction::Select(item.item_id);
            }
            egui::Popup::context_menu(&resp).show(|ui| {
                if ui.add(menu_item(IMAGES.trash, " Remove effect")).clicked() {
                    item_action = EffectTreeAction::Remove(item.item_id);
                }
            });
        };
        self.effect_tree.show(ui, &is_folder_open, &mut show_folder, &mut show_item);
        if ! matches!(item_action, EffectTreeAction::None) {
            item_action
        } else {
            folder_action
        }
    }

    fn show_effects_tab(
        &mut self,
        ui: &mut egui::Ui,
        _wc: &mut WindowContext,
        _dialogs: &mut Dialogs,
        room: &mut Room,
        _asset_ids: &DataAssetIdCollection,
        _assets: &RoomEditorAssetLists
    ) {
        egui::Panel::left(format!("editor_panel_{}_effects_tree", self.asset_id))
            .resizable(true)
            .default_size(Self::EFFECTS_TREE_PANEL_WIDTH)
            .show(ui, |ui| {
                ui.add_space(5.0);
                egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                    match self.show_effect_tree(ui, room) {
                        EffectTreeAction::Add(folder_id) => { self.add_effect(room, folder_id); }
                        EffectTreeAction::Select(eff_index) => { self.selected_effect = Some(eff_index); }
                        EffectTreeAction::Remove(eff_index) => { self.remove_effect(room, eff_index); }
                        EffectTreeAction::None => {}
                    }
                });
            });

        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(effect_index) = self.selected_effect {
                egui::Grid::new(format!("editor_{}_effect_prop_grid", self.asset_id))
                    .num_columns(2)
                    .spacing([8.0, 2.0])
                    .show(ui, |ui| {
                        ui.label("effect_id:");
                        ui.label(format!(
                            "{} ({})",
                            effect_index + Room::LOCAL_EFFECT_ID_START as usize,
                            effect_index,
                        ));
                        ui.end_row();

                        if let Some(effect) = room.effects.get_mut(effect_index) {
                            ui.label("Name:");
                            ui.add(egui::TextEdit::singleline(effect));
                            ui.end_row();
                        }
                    });
            }
        });
    }

    fn show_tabs_toolbar(&mut self, ui: &mut egui::Ui, room: &Room) {
        egui::Panel::top(format!("editor_panel_{}_tabs_toolbar", self.asset_id)).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(
                    true,
                    egui::Button::selectable(matches!(self.selected_tab, EditorTab::Maps), "Maps")
                ).clicked() {
                    self.selected_tab = EditorTab::Maps;
                }
                if ui.add_enabled(
                    true,
                    egui::Button::selectable(matches!(self.selected_tab, EditorTab::Cutscenes), "Cutscenes")
                ).clicked() {
                    self.selected_tab = EditorTab::Cutscenes;
                }
                if ui.add_enabled(
                    true,
                    egui::Button::selectable(matches!(self.selected_tab, EditorTab::Effects), "Effects")
                ).clicked() {
                    self.selected_tab = EditorTab::Effects;
                }
                if ui.add_enabled(
                    room.parallax.tileset_id.is_some(),
                    egui::Button::selectable(matches!(self.selected_tab, EditorTab::Parallax), "Parallax")
                ).clicked() {
                    self.selected_tab = EditorTab::Parallax;
                }
            });
        });
    }

    fn clear_sorted_ids(&mut self) {
        self.sorted_effect_indices.clear();
        self.sorted_room_ids.clear();
        self.sorted_animation_ids.clear();
        self.sorted_enemy_ids.clear();
        self.sorted_sfx_ids.clear();
        self.sorted_mod_ids.clear();
    }

    fn sort_effect_indices(&mut self, room: &Room) {
        self.sorted_effect_indices.splice(.., 0..room.effects.len());
        self.sorted_effect_indices.sort_by_key(|&index| &room.effects[index]);
    }

    fn sort_ids(&mut self, room: &Room, asset_ids: &DataAssetIdCollection, assets: &RoomEditorAssetLists) {
        self.data_table_editor.sort_indices(assets.tables);
        self.sort_effect_indices(room);

        if self.sorted_animation_ids.len() != asset_ids.animations.len() ||
            self.sorted_enemy_ids.len() != asset_ids.enemies.len() ||
            self.sorted_room_ids.len() != asset_ids.rooms.len() ||
            self.sorted_sfx_ids.len() != asset_ids.sfxs.len() ||
            self.sorted_mod_ids.len() != asset_ids.mods.len() {
            self.clear_sorted_ids();
        }

        if self.sorted_animation_ids.is_empty() {
            asset_ids.animations.copy_to(&mut self.sorted_animation_ids);
            data_store::utils::sort_asset_ids_by_name(&mut self.sorted_animation_ids, assets.animations);
        }
        if self.sorted_enemy_ids.is_empty() {
            asset_ids.enemies.copy_to(&mut self.sorted_enemy_ids);
            data_store::utils::sort_asset_ids_by_name(&mut self.sorted_enemy_ids, assets.enemies);
        }
        if self.sorted_sfx_ids.is_empty() {
            asset_ids.sfxs.copy_to(&mut self.sorted_sfx_ids);
            data_store::utils::sort_asset_ids_by_name(&mut self.sorted_sfx_ids, assets.sfxs);
        }
        if self.sorted_mod_ids.is_empty() {
            asset_ids.mods.copy_to(&mut self.sorted_mod_ids);
            data_store::utils::sort_asset_ids_by_name(&mut self.sorted_mod_ids, assets.mods);
        }
        if self.sorted_room_ids.is_empty() {
            asset_ids.rooms.copy_to(&mut self.sorted_room_ids);
            self.sorted_room_ids.sort_by(|x, y| {
                if let Some(name_x) = assets.room_names.get(x) {
                    if let Some(name_y) = assets.room_names.get(y) {
                        name_x.cmp(name_y)
                    } else {
                        std::cmp::Ordering::Greater
                    }
                } else {
                    if assets.room_names.get(y).is_some() {
                        std::cmp::Ordering::Less
                    } else {
                        x.cmp(y)
                    }
                }
            });
        }
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        dialogs: &mut Dialogs,
        room: &mut Room,
        asset_ids: &DataAssetIdCollection,
        assets: &RoomEditorAssetLists
    ) {
        self.sort_ids(room, asset_ids, assets);
        if room.parallax.tileset_id.is_none() && matches!(self.selected_tab, EditorTab::Parallax) {
            self.selected_tab = EditorTab::Maps;
        }

        self.show_menubar(ui, wc, dialogs, room, asset_ids, assets);
        self.show_tabs_toolbar(ui, room);

        match self.selected_tab {
            EditorTab::Maps => { self.show_maps_tab(ui, wc, dialogs, room, asset_ids, assets); }
            EditorTab::Parallax => { self.show_parallax_tab(ui, wc, dialogs, room, asset_ids, assets); }
            EditorTab::Cutscenes => { self.show_cutscenes_tab(ui, wc, dialogs, room, asset_ids, assets); }
            EditorTab::Effects => { self.show_effects_tab(ui, wc, dialogs, room, asset_ids, assets); }
        }
    }
}
