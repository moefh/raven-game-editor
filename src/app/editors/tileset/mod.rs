mod properties;
mod add_tiles;
mod add_imported_tiles;
mod remove_tiles;
mod import;
mod export;
mod export_selected_tiles;
mod organizer;
mod custom_colors;

use core::fmt::NumBuffer;

use crate::misc::IMAGES;
use crate::image::{
    colors,
    ImagePixels,
    ImageRotation,
    ImageCollection,
    TextureSlot,
};
use crate::data_store::{
    DataAssetId,
    GenericAsset,
    Tileset,
};

use super::{
    IMAGE_ZOOM_OPTIONS,
    ImageZoomOption,
    AssetEditorBase,
    WindowContext,
    SysDialogResponse,
    TileGrid,
    TileGridImage,
    TilesetTileFixer,
    TilesetTileShuffler,
    MapTileFixer,
};
use super::dialogs::{
    CreateColorsetDialog,
    SwapColorsDialog,
};
use super::widgets::{
    ColorPickerWidget,
    ColorPickerResponse,
    ImagePickerWidget,
    ImagePickerSelection,
    ImageEditorWidget,
    TilePickerPopupWidget,
    TileGridEditorWidget,
    TileGridEditorAction,
    ImageEditorAction,
    ImageDrawingTool,
    ImageDisplay,
};
use super::super::{
    menu_item,
    menu_item_no_image,
    DialogResult,
};

use properties::PropertiesDialog;
use remove_tiles::RemoveTilesDialog;
use add_tiles::AddTilesDialog;
use add_imported_tiles::AddImportedTilesDialog;
use export::ExportDialog;
use export_selected_tiles::ExportSelectedTilesDialog;
use import::ImportDialog;
use organizer::OrganizerDialog;
use custom_colors::{
    CustomColors,
    CustomColorsDialog
};

enum EditorTab {
    Tile,
    Grid,
    GridTiles,
}

impl EditorTab {
    fn has_tile_picker(&self) -> bool {
        match self {
            EditorTab::Tile => { true }
            EditorTab::Grid => { true }
            EditorTab::GridTiles => { false }
        }
    }
}

pub struct TilesetEditor {
    pub base: AssetEditorBase,
    editor: Editor,
    dialogs: Dialogs,
}

impl TilesetEditor {
    pub fn new(id: DataAssetId, open: bool) -> Self {
        TilesetEditor {
            base: AssetEditorBase::new(id, open),
            editor: Editor::new(id),
            dialogs: Dialogs::new(id),
        }
    }

    pub fn prepare_for_saving(&mut self, tileset: &mut Tileset) {
        self.editor.prepare_for_saving(tileset);
    }

    fn get_tile_name(tile: ImagePickerSelection, buf: &mut NumBuffer<u32>) -> &str {
        if let ImagePickerSelection::Some(tile) = tile {
            tile.format_into(buf)
        } else {
            "-"
        }
     }

    fn show_footer(ui: &mut egui::Ui, wc: &WindowContext, editor: &Editor, base: &AssetEditorBase, tileset: &Tileset) {
        let margin = egui::Margin { left: 5, right: 5, top: 4, bottom: 0 };
        let bottom_frame = egui::Frame::NONE.inner_margin(margin).fill(base.footer_bg_color(wc, tileset.asset.id));
        egui::Panel::bottom(format!("editor_panel_{}_bottom", tileset.asset.id)).frame(bottom_frame).show(ui, |ui| {
            ui.horizontal(|ui| {
                let dirty = if base.is_dirty() { " (modified)" } else { "" };
                ui.add(egui::Label::new(format!(
                    "{} bytes [{} tiles]{}",
                    tileset.data_size(),
                    tileset.num_tiles, dirty
                )).truncate());

                ui.with_layout(egui::Layout::default().with_cross_align(egui::Align::RIGHT), |ui| {
                    ui.horizontal(|ui| {
                        let spacing = ui.spacing().item_spacing;
                        ui.spacing_mut().item_spacing = egui::Vec2::new(12.0, 0.0);
                        ui.add_space(1.0);

                        match editor.selected_tab {
                            EditorTab::Tile => {
                                ui.label(format!("[tile {}]", editor.tile_picker.get_selected_image_l().unwrap_or(0)));
                            }
                            EditorTab::Grid => {
                                let mut left_buf = NumBuffer::new();
                                let mut right_buf = NumBuffer::new();
                                ui.label(format!(
                                    "[tiles {}/{}]",
                                    Self::get_tile_name(editor.grid_tile_picker.get_selected_image_l(), &mut left_buf),
                                    Self::get_tile_name(editor.grid_tile_picker.get_selected_image_r(), &mut right_buf)
                                ));
                            }
                            EditorTab::GridTiles => {}
                        }

                        if let Some(hover_pos) = editor.get_hover_pos() {
                            ui.label(format!("({},{})", hover_pos.x, hover_pos.y));
                        }

                        if let Some(sel_rect) = editor.get_selection_rectangle() && sel_rect.is_positive() {
                            ui.label(format!("[sel {}x{}]", sel_rect.width(), sel_rect.height()));
                        }

                        ui.spacing_mut().item_spacing = spacing;
                    });
                });
            });
        });
    }

    pub fn show(&mut self, wc: &mut WindowContext, tileset: &mut Tileset) {
        self.dialogs.show(wc, &mut self.editor, tileset);

        let (min_size, default_size) = AssetEditorBase::calc_image_editor_window_size(tileset);
        let min_size = min_size.max(egui::Vec2::new(620.0, 400.0));
        let default_size = default_size.max(egui::Vec2::new(620.0, 400.0));
        self.base.show_window(wc, tileset, min_size, default_size, |ui, wc, tileset, base| {
            Self::show_footer(ui, wc, &self.editor, base, tileset);
            self.editor.show(ui, wc, &mut self.dialogs, tileset);
        });
    }
}

impl MapTileFixer for TilesetEditor {
    fn get_tile_planes_mut(&mut self) -> Vec<&mut [u8]> {
        self.editor.tile_grid.get_tile_planes_mut()
    }
}

impl TilesetTileFixer for TilesetEditor {
    fn move_tile(&mut self, _tileset_id: DataAssetId, src_index: u8, dst_index: u8) {
        self.editor.tile_image_editor.move_frame_undo_history(src_index as u32, dst_index as u32);
    }
}

impl TilesetTileShuffler for TilesetEditor {
    fn shuffle_tiles(&mut self, _tileset_id: DataAssetId, shuffle: &[u32]) {
        self.editor.tile_image_editor.shuffle_frame_undo_history(shuffle);
    }
}

struct Dialogs {
    properties_dialog: PropertiesDialog,
    add_tiles_dialog: AddTilesDialog,
    add_imported_tiles_dialog: AddImportedTilesDialog,
    rm_tiles_dialog: RemoveTilesDialog,
    import_dialog: ImportDialog,
    export_dialog: ExportDialog,
    export_selected_tiles_dialog: ExportSelectedTilesDialog,
    create_colorset_dialog: CreateColorsetDialog,
    organizer_dialog: OrganizerDialog,
    custom_colors_dialog: CustomColorsDialog,
    swap_colors_dialog: SwapColorsDialog,
}

impl Dialogs {
    fn new(id: DataAssetId) -> Self {
        Dialogs {
            properties_dialog: PropertiesDialog::new(),
            add_tiles_dialog: AddTilesDialog::new(),
            add_imported_tiles_dialog: AddImportedTilesDialog::new(),
            rm_tiles_dialog: RemoveTilesDialog::new(),
            import_dialog: ImportDialog::new(),
            export_dialog: ExportDialog::new(),
            export_selected_tiles_dialog: ExportSelectedTilesDialog::new(),
            create_colorset_dialog: CreateColorsetDialog::new(id),
            organizer_dialog: OrganizerDialog::new(),
            custom_colors_dialog: CustomColorsDialog::new(),
            swap_colors_dialog: SwapColorsDialog::new(id),
       }
    }

    fn ensure_valid_selected_image(&self, editor: &mut Editor, tileset: &Tileset) {
        if editor.tile_image_editor.get_selected_image() >= tileset.num_tiles {
            let selected_image = tileset.num_tiles - 1;
            editor.tile_picker.set_selected_image_l(ImagePickerSelection::Some(selected_image));
        }
    }

    fn show(&mut self, wc: &mut WindowContext, editor: &mut Editor, tileset: &mut Tileset) {
        if self.properties_dialog.open && self.properties_dialog.show(wc, tileset) {
            self.ensure_valid_selected_image(editor, tileset);
            editor.tile_image_editor.set_image_changed();
        }
        if self.organizer_dialog.open && self.organizer_dialog.show(wc, tileset) {
            editor.tile_image_editor.set_image_changed();
        }
        if self.add_tiles_dialog.open && self.add_tiles_dialog.show(wc, tileset) {
            editor.tile_image_editor.set_image_changed();
        }
        if self.add_imported_tiles_dialog.open && self.add_imported_tiles_dialog.show(wc, tileset) {
            editor.tile_image_editor.set_image_changed();
        }
        if self.rm_tiles_dialog.open && self.rm_tiles_dialog.show(wc, tileset) {
            self.ensure_valid_selected_image(editor, tileset);
            editor.tile_image_editor.set_image_changed();
        }
        if self.export_dialog.open {
            self.export_dialog.show(wc, tileset);
        }
        if self.export_selected_tiles_dialog.open {
            self.export_selected_tiles_dialog.show(wc, tileset);
        }
        if self.import_dialog.open && self.import_dialog.show(wc, tileset) {
            self.ensure_valid_selected_image(editor, tileset);
            editor.tile_image_editor.clear_undo_history();
            editor.tile_image_editor.set_image_changed();
        }
        if self.create_colorset_dialog.open && self.create_colorset_dialog.show(wc, tileset) {
            editor.color_picker.set_colorset(self.create_colorset_dialog.created_colorset_index);
        }
        if self.custom_colors_dialog.open && self.custom_colors_dialog.show(wc, &mut editor.custom_colors) {
            editor.tile_image_editor.custom_grid_color = editor.custom_colors.get_grid_color();
            editor.tile_image_editor.custom_bg_color = editor.custom_colors.get_bg_color();
            editor.tile_picker.custom_bg_color = editor.custom_colors.get_bg_color();
        }
        if self.swap_colors_dialog.open && self.swap_colors_dialog.show(wc, tileset) == DialogResult::Yes {
            if self.swap_colors_dialog.image_item.is_none() {
                editor.tile_image_editor.set_undo_target_for_all_items(tileset);
                tileset.swap_colors_in_all_items(&self.swap_colors_dialog.swap_map);
            } else {
                editor.tile_image_editor.set_undo_target(tileset);
                tileset.swap_colors(editor.tile_image_editor.get_selected_image(), &self.swap_colors_dialog.swap_map);
            }
            Editor::reload_images(wc, tileset);
        }
    }
}

struct Editor {
    asset_id: DataAssetId,
    tile_picker_panel_id: egui::Id,
    import_tile_sys_dlg_id: String,
    selected_tab: EditorTab,
    color_picker: ColorPickerWidget,
    tile_picker: ImagePickerWidget,
    tile_picker_popup: TilePickerPopupWidget,
    tile_image_editor: ImageEditorWidget<Tileset>,
    grid_tile_picker: ImagePickerWidget,
    grid_image_editor: ImageEditorWidget<TileGridImage>,
    tile_grid_editor: TileGridEditorWidget,
    tile_grid: TileGrid,
    custom_colors: CustomColors,
}

impl Editor {
    const MAX_TILE_GRID_WIDTH: u32 = 10;
    const MAX_TILE_GRID_HEIGHT: u32 = 10;

    fn new(asset_id: DataAssetId) -> Self {
        Editor {
            asset_id,
            tile_picker_panel_id: egui::Id::unique(format!("editor_panel_{}_left", asset_id)),
            import_tile_sys_dlg_id: format!("editor_{}_import_tile", asset_id),
            selected_tab: EditorTab::Tile,
            color_picker: ColorPickerWidget::new(format!("editor_{}_color_picker", asset_id), colors::RED, colors::BLUE, true),
            tile_picker: ImagePickerWidget::new(),
            tile_picker_popup: TilePickerPopupWidget::new(egui::Id::unique(format!("editor_panel_{}_tile_picker_popup", asset_id))),
            tile_image_editor: ImageEditorWidget::new(),
            grid_tile_picker: ImagePickerWidget::new().use_as_palette(true),
            grid_image_editor: ImageEditorWidget::new(),
            tile_grid_editor: TileGridEditorWidget::new(),
            tile_grid: TileGrid::new(asset_id),
            custom_colors: CustomColors {
                use_grid_color: false,
                use_bg_color: false,
                grid_color: egui::Color32::RED,
                bg_color: egui::Color32::from_rgb(0, 0xffu8, 0),
            },
        }
    }

    fn prepare_for_saving(&mut self, tileset: &mut Tileset) {
        self.tile_image_editor.drop_selection(tileset);

        let grid_image = self.tile_grid.get_image_mut(tileset);
        self.grid_image_editor.drop_selection(grid_image);
        self.tile_grid.image_to_tileset(tileset);
    }

    fn handle_grid_image_changed(&mut self, wc: &mut WindowContext, tileset: &mut Tileset) {
        self.tile_grid.image_to_tileset(tileset);
        ImageEditorWidget::<Tileset>::update_texture(wc, tileset);
    }

    fn get_hover_pos(&self) -> Option<egui::Vec2> {
        match self.selected_tab {
            EditorTab::Tile => {
                Some(self.tile_image_editor.hover_pos)
            }
            EditorTab::Grid => {
                None
            }
            EditorTab::GridTiles => {
                Some(self.grid_image_editor.hover_pos)
            }
        }
    }

    fn get_selection_rectangle(&self) -> Option<egui::Rect> {
        match self.selected_tab {
            EditorTab::Tile => {
                self.tile_image_editor.selection.get_rect()
            }
            EditorTab::GridTiles => {
                self.grid_image_editor.selection.get_rect()
            }
            _ => {
                None
            }
        }
    }

    fn vflip(&mut self, wc: &mut WindowContext, tileset: &mut Tileset) {
        match self.selected_tab {
            EditorTab::Tile => {
                self.tile_image_editor.vflip(tileset, self.color_picker.state.right_color);
            }
            EditorTab::GridTiles => {
                let image = self.tile_grid.get_image_mut(tileset);
                self.grid_image_editor.vflip(image, self.color_picker.state.right_color);
                self.handle_grid_image_changed(wc, tileset);
            }
            _ => {}
        }
    }

    fn hflip(&mut self, wc: &mut WindowContext, tileset: &mut Tileset) {
        match self.selected_tab {
            EditorTab::Tile => {
                self.tile_image_editor.hflip(tileset, self.color_picker.state.right_color);
            }
            EditorTab::GridTiles => {
                let image = self.tile_grid.get_image_mut(tileset);
                self.grid_image_editor.hflip(image, self.color_picker.state.right_color);
                self.handle_grid_image_changed(wc, tileset);
            }
            _ => {}
        }
    }

    fn rotate(&mut self, wc: &mut WindowContext, tileset: &mut Tileset, rotation: ImageRotation) {
        match self.selected_tab {
            EditorTab::Tile => {
                self.tile_image_editor.rotate(tileset, rotation, self.color_picker.state.right_color);
            }
            EditorTab::GridTiles => {
                let image = self.tile_grid.get_image_mut(tileset);
                self.grid_image_editor.rotate(image, rotation, self.color_picker.state.right_color);
                self.handle_grid_image_changed(wc, tileset);
            }
            _ => {}
        }
    }

    fn can_undo(&self) -> bool {
        match self.selected_tab {
            EditorTab::Tile => { self.tile_image_editor.can_undo() }
            EditorTab::GridTiles => { self.grid_image_editor.can_undo() }
            _ => { false }
        }
    }

    fn can_redo(&self) -> bool {
        match self.selected_tab {
            EditorTab::Tile => { self.tile_image_editor.can_redo() }
            EditorTab::GridTiles => { self.grid_image_editor.can_redo() }
            _ => { false }
        }
    }

    fn undo(&mut self, wc: &mut WindowContext, tileset: &mut Tileset) {
        match self.selected_tab {
            EditorTab::Tile => {
                self.tile_image_editor.undo(tileset);
            }
            EditorTab::GridTiles => {
                let image = self.tile_grid.get_image_mut(tileset);
                self.grid_image_editor.undo(image);
                self.handle_grid_image_changed(wc, tileset);
            }
            _ => {}
        }
    }

    fn redo(&mut self, wc: &mut WindowContext, tileset: &mut Tileset) {
        match self.selected_tab {
            EditorTab::Tile => {
                self.tile_image_editor.redo(tileset);
            }
            EditorTab::GridTiles => {
                let image = self.tile_grid.get_image_mut(tileset);
                self.grid_image_editor.redo(image);
                self.handle_grid_image_changed(wc, tileset);
            }
            _ => {}
        }
    }

    fn selection_is_empty(&self) -> bool {
        match self.selected_tab {
            EditorTab::Tile => { self.tile_image_editor.selection.is_empty() }
            EditorTab::GridTiles => { self.grid_image_editor.selection.is_empty() }
            _ => { false }
        }
    }

    fn delete_selection(&mut self, wc: &mut WindowContext, tileset: &mut Tileset) {
        match self.selected_tab {
            EditorTab::Tile => {
                self.tile_image_editor.delete_selection(tileset, self.color_picker.state.right_color);
            }
            EditorTab::GridTiles => {
                let image = self.tile_grid.get_image_mut(tileset);
                self.grid_image_editor.delete_selection(image, self.color_picker.state.right_color);
                self.handle_grid_image_changed(wc, tileset);
            }
            _ => {}
        }
    }

    fn paste_pixels(&mut self, wc: &mut WindowContext, tileset: &mut Tileset, pixels: ImagePixels) {
        match self.selected_tab {
            EditorTab::Tile => {
                self.tile_image_editor.paste_pixels(tileset, pixels);
            }
            EditorTab::GridTiles => {
                let image = self.tile_grid.get_image_mut(tileset);
                self.grid_image_editor.paste_pixels(image, pixels);
                self.handle_grid_image_changed(wc, tileset);
            }
            _ => {}
        }
    }

    fn paste(&mut self, wc: &mut WindowContext, tileset: &mut Tileset) {
        match self.selected_tab {
            EditorTab::Tile => {
                self.tile_image_editor.paste(wc, tileset);
            }
            EditorTab::GridTiles => {
                let image = self.tile_grid.get_image_mut(tileset);
                self.grid_image_editor.paste(wc, image);
                self.handle_grid_image_changed(wc, tileset);
            }
            _ => {}
        }
    }

    fn cut(&mut self, wc: &mut WindowContext, tileset: &mut Tileset) {
        match self.selected_tab {
            EditorTab::Tile => {
                self.tile_image_editor.cut(wc, tileset, self.color_picker.state.right_color);
            }
            EditorTab::GridTiles => {
                let image = self.tile_grid.get_image_mut(tileset);
                self.grid_image_editor.cut(wc, image, self.color_picker.state.right_color);
                self.handle_grid_image_changed(wc, tileset);
            }
            _ => {}
        }
    }

    fn copy(&mut self, wc: &mut WindowContext, tileset: &Tileset) {
        match self.selected_tab {
            EditorTab::Tile => {
                self.tile_image_editor.copy(wc, tileset);
            }
            EditorTab::GridTiles => {
                let image = self.tile_grid.get_image(tileset);
                self.grid_image_editor.copy(wc, image);
            }
            _ => {}
        }
    }

    fn show_menu_bar(&mut self, ui: &mut egui::Ui, wc: &mut WindowContext, dialogs: &mut Dialogs, tileset: &mut Tileset) {
        if let Some(SysDialogResponse::File(file)) = wc.sys_dialogs.get_response_for(&self.import_tile_sys_dlg_id) {
            let image = match file.read_data().and_then(|data| ImagePixels::load_png(&data)) {
                Ok(img) => img,
                Err(e) => {
                    wc.open_message_box("Error Loading Image", format!("Error loading {}:\n{}", file.filename(), e));
                    return;
                }
            };
            self.paste_pixels(wc, tileset, image);
        }

        egui::Panel::top(format!("editor_panel_{}_top", self.asset_id)).show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.menu_button("Tileset", |ui| {
                    if ui.add(menu_item(IMAGES.import, " Import...")).clicked() {
                        dialogs.import_dialog.set_open(wc, tileset);
                    }
                    if ui.add(menu_item(IMAGES.export, " Export...")).clicked() {
                        dialogs.export_dialog.set_open(wc, tileset);
                    }

                    ui.separator();

                    if ui.add(menu_item(IMAGES.properties, " Properties...")).clicked() {
                        dialogs.properties_dialog.set_open(wc, tileset, self.color_picker.state.right_color);
                    }
                });
                ui.menu_button("Edit", |ui| {
                    let can_undo = self.can_undo();
                    let can_redo = self.can_redo();
                    let has_selection = ! self.selection_is_empty();
                    let can_paste = wc.image_clipboard.is_some();
                    let can_change_tiles = matches!(self.selected_tab, EditorTab::Tile);

                    if ui.add_enabled(can_undo, menu_item(IMAGES.undo, " Undo")).clicked() {
                        self.undo(wc, tileset);
                    }
                    if ui.add_enabled(can_redo, menu_item(IMAGES.redo, " Redo")).clicked() {
                        self.redo(wc, tileset);
                    }

                    ui.separator();

                    if ui.add_enabled(has_selection, menu_item(IMAGES.cut, " Cut")).clicked() {
                        self.cut(wc, tileset);
                    }
                    if ui.add_enabled(has_selection, menu_item(IMAGES.copy, " Copy")).clicked() {
                        self.copy(wc, tileset);
                    }
                    if ui.add_enabled(can_paste, menu_item(IMAGES.paste, " Paste")).clicked() {
                        self.paste(wc, tileset);
                    }
                    if ui.add_enabled(has_selection, menu_item(IMAGES.trash, " Delete selection")).clicked() {
                        self.delete_selection(wc, tileset);
                    }

                    ui.separator();

                    if ui.add_enabled(can_change_tiles, menu_item(IMAGES.import, " Paste from file...")).clicked() {
                        wc.sys_dialogs.open_file(
                            Some(wc.egui.window),
                            self.import_tile_sys_dlg_id.clone(),
                            "tileset",
                            "Paste From File",
                            &[
                                ("PNG files (*.png)", &["png"]),
                                ("All files (*.*)", &["*"]),
                            ]
                        );
                    }

                    if ui.add_enabled(can_change_tiles, menu_item_no_image(" Add tiles from file...")).clicked() {
                        dialogs.add_imported_tiles_dialog.set_open(
                            wc,
                            self.tile_image_editor.get_selected_image(),
                            self.color_picker.state.right_color,
                            tileset
                        );
                    }

                    if ui.add_enabled(can_change_tiles, menu_item(IMAGES.export, " Export tiles to file...")).clicked() {
                        dialogs.export_selected_tiles_dialog.set_open(
                            wc,
                            self.tile_image_editor.get_selected_image(),
                            tileset
                        );
                    }

                    ui.separator();

                    if ui.add_enabled(can_change_tiles, menu_item(IMAGES.add, " Add tiles...")).clicked() {
                        dialogs.add_tiles_dialog.set_open(
                            wc,
                            self.tile_image_editor.get_selected_image(),
                            self.color_picker.state.right_color
                        );
                    }
                    if ui.add_enabled(can_change_tiles && tileset.num_tiles > 1, menu_item(IMAGES.trash, " Remove tiles...")).clicked() {
                        dialogs.rm_tiles_dialog.set_open(wc, tileset, self.tile_image_editor.get_selected_image());
                    }
                });
                ui.menu_button("Tools", |ui| {
                    if ui.add_enabled(tileset.num_tiles > 1, menu_item(IMAGES.properties, " Organize Tiles")).clicked() {
                        dialogs.organizer_dialog.set_open(wc, tileset);
                    }
                    ui.separator();
                    let selected_tile = match self.selected_tab {
                        EditorTab::Tile => { self.tile_image_editor.get_selected_image() }
                        EditorTab::GridTiles | EditorTab::Grid => {
                            self.grid_tile_picker.get_selected_image_l().unwrap_or(0)
                        }
                    };

                    if self.selected_tab.has_tile_picker() &&
                        ui.add(menu_item_no_image(" Swap tile colors...")).clicked() {
                            dialogs.swap_colors_dialog.set_open(
                                wc,
                                tileset,
                                Some(selected_tile),
                                selected_tile,
                            );
                        }
                    if ui.add(menu_item_no_image(" Swap colors for all tiles...")).clicked() {
                        dialogs.swap_colors_dialog.set_open(
                            wc,
                            tileset,
                            None,
                            selected_tile,
                        );
                    }
                });
            });
        });
    }

    fn show_toolbar(&mut self, ui: &mut egui::Ui, wc: &mut WindowContext, dialogs: &mut Dialogs, tileset: &mut Tileset) {
        egui::Panel::top(format!("editor_panel_{}_toolbar", self.asset_id)).show(ui, |ui| {
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                ui.add_space(2.0);
                let spacing = ui.spacing().item_spacing;
                ui.spacing_mut().item_spacing = egui::Vec2::new(1.0, 0.0);
                ui.label("Tool:");
                ui.add_space(1.0);
                if ui.add(egui::Button::image(IMAGES.pen)
                          .selected(self.tile_image_editor.get_tool() == ImageDrawingTool::Pencil)
                          .frame_when_inactive(self.tile_image_editor.get_tool() == ImageDrawingTool::Pencil))
                    .on_hover_text("Pencil (A)").clicked() {
                        self.tile_image_editor.set_tool(ImageDrawingTool::Pencil);
                        self.grid_image_editor.set_tool(ImageDrawingTool::Pencil);
                    }

                if ui.add(egui::Button::image(IMAGES.fill)
                          .selected(self.tile_image_editor.get_tool() == ImageDrawingTool::Fill)
                          .frame_when_inactive(self.tile_image_editor.get_tool() == ImageDrawingTool::Fill))
                    .on_hover_text("Fill (S)").clicked() {
                        self.tile_image_editor.set_tool(ImageDrawingTool::Fill);
                        self.grid_image_editor.set_tool(ImageDrawingTool::Fill);
                    }

                if ui.add(egui::Button::image(IMAGES.select)
                          .selected(self.tile_image_editor.get_tool() == ImageDrawingTool::Select)
                          .frame_when_inactive(self.tile_image_editor.get_tool() == ImageDrawingTool::Select))
                    .on_hover_text("Select (D)").clicked() {
                        self.tile_image_editor.set_tool(ImageDrawingTool::Select);
                        self.grid_image_editor.set_tool(ImageDrawingTool::Select);
                    }

                ui.add_space(5.0);
                ui.separator();
                ui.add_space(5.0);

                if ui.add(egui::Button::image(IMAGES.v_flip)).on_hover_text("Flip vertically").clicked() {
                    self.vflip(wc, tileset);
                }
                if ui.add(egui::Button::image(IMAGES.h_flip)).on_hover_text("Flip horizontally").clicked() {
                    self.hflip(wc, tileset);
                }
                ui.add_space(5.0);
                if ui.add(egui::Button::image(IMAGES.rot_cw)).on_hover_text("Rotate 90° clockwise").clicked() {
                    self.rotate(wc, tileset, ImageRotation::CW90);
                }
                if ui.add(egui::Button::image(IMAGES.rot_ccw)).on_hover_text("Rotate 90° counter-clockwise").clicked() {
                    self.rotate(wc, tileset, ImageRotation::CCW90);
                }
                ui.spacing_mut().item_spacing = spacing;

                ui.with_layout(egui::Layout::default().with_cross_align(egui::Align::RIGHT), |ui| {
                    ui.horizontal(|ui| {
                        let spacing = ui.spacing().item_spacing;
                        ui.spacing_mut().item_spacing = egui::Vec2::new(1.0, 0.0);
                        if ui.add(egui::Button::image(IMAGES.grid)
                                  .selected(self.tile_image_editor.display.has_bits(ImageDisplay::GRID))
                                  .frame_when_inactive(self.tile_image_editor.display.has_bits(ImageDisplay::GRID)))
                            .on_hover_text("Toggle Grid display").clicked() {
                                self.tile_image_editor.toggle_display(ImageDisplay::GRID);
                                self.grid_image_editor.display = self.tile_image_editor.display;
                            }
                        if ui.add(egui::Button::image(IMAGES.transparency)
                                  .selected(self.tile_image_editor.display.is_transparent())
                                  .frame_when_inactive(self.tile_image_editor.display.is_transparent()))
                            .on_hover_text("Toggle Transparency display").clicked() {
                                self.tile_image_editor.toggle_display(ImageDisplay::TRANSPARENT);
                                self.grid_image_editor.display = self.tile_image_editor.display;
                            }
                        ui.add_space(1.0);
                        ui.label("Display:");

                        ui.add_space(5.0);
                        ui.separator();
                        ui.add_space(5.0);

                        let cur_zoom = match self.selected_tab {
                            EditorTab::Tile => { self.tile_image_editor.zoom }
                            EditorTab::GridTiles => { self.grid_image_editor.zoom }
                            EditorTab::Grid => { self.grid_image_editor.zoom }
                        };
                        let mut cur_zoom_option = ImageZoomOption::from_image_editor_zoom(cur_zoom);
                        egui::ComboBox::from_id_salt(format!("tileset_editor_{}_zoom_combo", self.asset_id))
                            .selected_text(cur_zoom_option.name())
                            .width(60.0)
                            .show_ui(ui, |ui| {
                                for option in IMAGE_ZOOM_OPTIONS {
                                    if option.is_custom() && ! cur_zoom_option.is_custom() { continue; }
                                    ui.selectable_value(&mut cur_zoom_option, option, option.name());
                                }
                            });
                        let new_zoom = cur_zoom_option.image_editor_zoom(cur_zoom);
                        match self.selected_tab {
                            EditorTab::Tile => { self.tile_image_editor.zoom = new_zoom; }
                            EditorTab::GridTiles => { self.grid_image_editor.zoom = new_zoom; }
                            EditorTab::Grid => { self.grid_image_editor.zoom = new_zoom; }
                        };
                        ui.add_space(1.0);
                        ui.label("Zoom:");

                        ui.add_space(10.0);

                        if ui.button("Colors").on_hover_text("Use custom colors").clicked() {
                            dialogs.custom_colors_dialog.set_open(wc);
                        }

                        ui.spacing_mut().item_spacing = spacing;
                    });
                });
            });
            ui.add_space(0.0);  // don't remove this, it's necessary
        });
    }

    fn show_tile_tab(&mut self, ui: &mut egui::Ui, wc: &mut WindowContext, tileset: &mut Tileset) {
        // tile picker (use the SAME ID as the other tab's panel to avoid red flashing)
        egui::Panel::left(self.tile_picker_panel_id).resizable(false).show(ui, |ui| {
            ui.add_space(5.0);
            if let ImagePickerSelection::Some(tile) = self.tile_picker_popup.show_anchor(
                ui,
                wc,
                "Select...",
                tileset,
                self.tile_picker.get_selected_image_l()
            ) {
                self.tile_picker.set_selected_image_l(ImagePickerSelection::Some(tile));
            }

            self.tile_picker.display = self.tile_image_editor.display;
            self.tile_picker.show(ui, wc, tileset, None);
            if let ImagePickerSelection::Some(selected_image) = self.tile_picker.get_selected_image_l() {
                self.tile_image_editor.set_selected_image(selected_image, tileset);
            }
        });

        // tile editor
        egui::CentralPanel::default().show(ui, |ui| {
            let colors = (self.color_picker.state.left_color, self.color_picker.state.right_color);
            self.tile_image_editor.show(ui, wc, tileset, colors);
            self.grid_image_editor.set_tool(self.tile_image_editor.get_tool());
            if self.tile_image_editor.has_image_changed() {
                self.grid_image_editor.set_image_changed();
            }
            self.color_picker.maybe_set_colors(
                self.tile_image_editor.pick_left_color.take(),
                self.tile_image_editor.pick_right_color.take()
            );
        });

        // keyboard shortcuts
        if wc.is_editor_on_top(self.asset_id) {
            self.tile_image_editor.handle_keyboard(ui, wc, tileset, self.color_picker.state.right_color);
        }
    }

    fn show_grid_tab(&mut self, ui: &mut egui::Ui, wc: &mut WindowContext, tileset: &mut Tileset) {
        // grid tile picker (use the SAME ID as the other tab's panel to avoid red flashing)
        egui::Panel::left(self.tile_picker_panel_id).resizable(false).show(ui, |ui| {
            ui.add_space(5.0);
            if let ImagePickerSelection::Some(tile) = self.tile_picker_popup.show_anchor(
                ui,
                wc,
                "Select...",
                tileset,
                self.grid_tile_picker.get_selected_image_l()
            ) {
                self.grid_tile_picker.set_selected_image_l(ImagePickerSelection::Some(tile));
            }

            self.grid_tile_picker.display = self.grid_image_editor.display;
            self.grid_tile_picker.show(ui, wc, tileset, None);
            self.tile_grid_editor.left_selected_tile = self.grid_tile_picker.get_selected_image_l();
            self.tile_grid_editor.right_selected_tile = self.grid_tile_picker.get_selected_image_r();
        });

        // toolbar
        egui::Panel::top(format!("editor_panel_{}_grid_tab_toolbar", self.asset_id)).show(ui, |ui| {
            ui.add_space(5.0);
            ui.horizontal(|ui| {
                ui.label("Width:");
                if ui.button("\u{2796}").clicked() && self.tile_grid.width > 1 {
                    self.tile_grid.resize(tileset, self.tile_grid.width-1, self.tile_grid.height);
                    self.grid_image_editor.set_image_changed();
                }
                ui.label(format!("{}", self.tile_grid.width));
                if ui.button("\u{2795}").clicked() && self.tile_grid.width < Self::MAX_TILE_GRID_WIDTH {
                    self.tile_grid.resize(tileset, self.tile_grid.width+1, self.tile_grid.height);
                    self.grid_image_editor.set_image_changed();
                }

                ui.separator();
                ui.label("Height:");

                if ui.button("\u{2796}").clicked() && self.tile_grid.height > 1 {
                    self.tile_grid.resize(tileset, self.tile_grid.width, self.tile_grid.height-1);
                    self.grid_image_editor.set_image_changed();
                }
                ui.label(format!("{}", self.tile_grid.height));
                if ui.button("\u{2795}").clicked() && self.tile_grid.height < Self::MAX_TILE_GRID_HEIGHT {
                    self.tile_grid.resize(tileset, self.tile_grid.width, self.tile_grid.height+1);
                    self.grid_image_editor.set_image_changed();
                }
            });
        });

        egui::CentralPanel::default().show(ui, |ui| {
            match self.tile_grid_editor.show(ui, wc, &mut self.tile_grid, tileset) {
                TileGridEditorAction::None => {}
                TileGridEditorAction::PickLeftTile(tile) => {
                    self.grid_tile_picker.set_selected_image_l(tile);
                }
                TileGridEditorAction::PickRightTile(tile) => {
                    self.grid_tile_picker.set_selected_image_r(tile);
                }
                TileGridEditorAction::SetTile => {
                    self.tile_grid.tileset_to_image(tileset);
                    self.grid_image_editor.set_image_changed();
                }
            }
        });
    }

    fn show_grid_tiles_tab(&mut self, ui: &mut egui::Ui, wc: &mut WindowContext, tileset: &mut Tileset) {
        egui::CentralPanel::default().show(ui, |ui| {
            let colors = (self.color_picker.state.left_color, self.color_picker.state.right_color);

            let grid_image = self.tile_grid.get_image_mut(tileset);
            self.grid_image_editor.show(ui, wc, grid_image, colors);
            self.tile_image_editor.set_tool(self.grid_image_editor.get_tool());
            if self.grid_image_editor.has_image_changed() {
                self.handle_grid_image_changed(wc, tileset);
            }
            self.color_picker.maybe_set_colors(
                self.grid_image_editor.pick_left_color.take(),
                self.grid_image_editor.pick_right_color.take(),
            );
        });

        // keyboard shortcuts
        if wc.is_editor_on_top(self.asset_id) {
            let image = self.tile_grid.get_image_mut(tileset);
            if ! matches!(
                self.grid_image_editor.handle_keyboard(ui, wc, image, self.color_picker.state.right_color),
                ImageEditorAction::None
            ) {
                self.handle_grid_image_changed(wc, tileset);
            }
        }
    }

    pub fn reload_images(wc: &mut WindowContext, asset: &impl ImageCollection) {
        asset.load_texture(wc.tex_man, wc.egui.ctx, TextureSlot::Opaque, true);
        asset.load_texture(wc.tex_man, wc.egui.ctx, TextureSlot::Transparent, true);
    }

    fn show(&mut self, ui: &mut egui::Ui, wc: &mut WindowContext, dialogs: &mut Dialogs, tileset: &mut Tileset) {
        self.show_menu_bar(ui, wc, dialogs, tileset);
        self.show_toolbar(ui, wc, dialogs, tileset);

        // color picker:
        egui::Panel::right(format!("editor_panel_{}_right", self.asset_id)).resizable(false).show(ui, |ui| {
            ui.add_space(5.0);
            match self.color_picker.show(ui, wc) {
                ColorPickerResponse::None => {}
                ColorPickerResponse::CreateColorset => {
                    dialogs.create_colorset_dialog.set_open(wc, self.tile_image_editor.get_selected_image());
                }
            }
        });

        // tabs
        egui::Panel::top(format!("editor_panel_{}_tabs", self.asset_id)).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.selectable_label(matches!(self.selected_tab, EditorTab::Tile), "Tile").clicked() {
                    self.selected_tab = EditorTab::Tile;
                }
                if ui.selectable_label(matches!(self.selected_tab, EditorTab::Grid), "Grid").clicked() {
                    self.selected_tab = EditorTab::Grid;
                }
                if ui.selectable_label(matches!(self.selected_tab, EditorTab::GridTiles), "Grid Tiles").clicked() {
                    self.selected_tab = EditorTab::GridTiles;
                }
            });
        });
        match self.selected_tab {
            EditorTab::Tile => { self.show_tile_tab(ui, wc, tileset); }
            EditorTab::Grid => { self.show_grid_tab(ui, wc, tileset); }
            EditorTab::GridTiles => { self.show_grid_tiles_tab(ui, wc, tileset); }
        }
    }
}
