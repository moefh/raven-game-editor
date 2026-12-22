mod confirmation;

use confirmation::ConfirmationDialog;

use std::collections::{
    HashMap,
};

use crate::misc::IMAGES;
use crate::data_store::{
    self,
    DataStore,
    DataAssetId,
    DataStoreTableItem,
    DataStoreStringTableItem,
};

use super::{
    AppWindowBase,
    AppWindowAction,
};
use super::super::{
    menu_item,
    WindowContext,
    EditorAction,
    DialogResult,
};
use super::super::widgets::{
    TreeViewWidget,
    TreeViewItem,
    TreeViewFolder,
    TreeViewFolderId,
};
use super::super::editors::{
    DataTableReference,
};

fn get_table_image(table_ref: DataTableReference) -> egui::ImageSource<'static> {
    match table_ref {
        DataTableReference::Upgrades => { IMAGES.player_char }
        DataTableReference::Collectables => { IMAGES.player_char }
        DataTableReference::Pickups => { IMAGES.room_item }
        DataTableReference::Flags => { IMAGES.player_char }
        DataTableReference::Effects => { IMAGES.room_effect }
        DataTableReference::InteractPrompts => { IMAGES.info }
    }
}

enum TableItemAction {
    None,
    Select(usize),
    Add(Option<TreeViewFolderId>),
    Remove(usize),
}

enum ConfirmationAction {
    None,
    RemoveTableItem { table_ref: DataTableReference, index: usize },
}

pub struct DataTablesWindow {
    pub base: AppWindowBase,
    dialogs: Dialogs,
    editor: Editor,
}

impl DataTablesWindow {
    pub fn new(base: AppWindowBase) -> Self {
        DataTablesWindow {
            base,
            dialogs: Dialogs::new(),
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
        self.dialogs.show(wc, store);

        let default_rect = self.base.default_rect(wc, 700.0, 400.0);
        self.base.show_window(wc, default_rect, [500.0, 300.0], |ui, wc, base| {
            let action = base.show_title_bar(ui, Some(IMAGES.table), "Lists and Tables");
            self.editor.show(ui, wc, store, &mut self.dialogs);
            action
        })
    }
}

struct Dialogs {
    confirmation: ConfirmationDialog,
    confirmation_result: DialogResult,
}

impl Dialogs {
    fn new() -> Self {
        Dialogs {
            confirmation: ConfirmationDialog::new(),
            confirmation_result: DialogResult::None,
        }
    }

    fn show(&mut self, wc: &mut WindowContext, _store: &mut DataStore) {
        if self.confirmation.open {
            self.confirmation_result = self.confirmation.show(wc);
        }
    }
}

struct Editor {
    sel_table: DataTableReference,
    sel_item: Option<usize>,
    confirmation_action: ConfirmationAction,
    trees: HashMap<DataTableReference, TreeViewWidget>,
    sorted_sprite_ids: Vec<DataAssetId>,
}

impl Editor {
    pub const TABLES_PANEL_WIDTH: f32 = 180.0;
    pub const PROPERTIES_PANEL_WIDTH: f32 = 300.0;

    fn new() -> Self {
        Editor {
            sel_table: DataTableReference::Upgrades,
            sel_item: None,
            confirmation_action: ConfirmationAction::None,
            sorted_sprite_ids: Vec::new(),
            trees: HashMap::from([
                (DataTableReference::Effects, TreeViewWidget::new(
                    "data_table_effects_tree",
                    "Effects",
                )),
                (DataTableReference::Flags, TreeViewWidget::new(
                    "data_table_flags_tree",
                    "Flags",
                )),
                (DataTableReference::Upgrades, TreeViewWidget::new(
                    "data_table_upgrades_tree",
                    "Upgrades",
                )),
                (DataTableReference::Collectables, TreeViewWidget::new(
                    "data_table_collectables_tree",
                    "Collectables",
                )),
                (DataTableReference::Pickups, TreeViewWidget::new(
                    "data_table_pickups_tree",
                    "Pickups",
                )),
                (DataTableReference::InteractPrompts, TreeViewWidget::new(
                    "data_table_interact_prompts_tree",
                    "Prompts",
                )),
            ]),
        }
    }

    fn clear(&mut self) {
        self.sorted_sprite_ids.clear();
    }

    fn show_tree(
        ui: &mut egui::Ui,
        tree: &mut TreeViewWidget,
        sel_item: Option<usize>,
    ) -> TableItemAction {
        let is_folder_open = |folder: &TreeViewFolder| { folder.level == 0 };
        let mut folder_action = TableItemAction::None;
        let mut show_folder = |ui: &mut egui::Ui, folder: &TreeViewFolder| -> egui::Response {
            let resp = ui.add(
                egui::Label::new(&folder.display_name)
                    .selectable(false)
                    .sense(egui::Sense::click())
            );
            egui::Popup::context_menu(&resp).show(|ui| {
                if ui.add(menu_item(IMAGES.info, "Add Item")).clicked() {
                    folder_action = TableItemAction::Add(Some(folder.node_id));
                }
            });
            resp
        };

        let mut item_action = TableItemAction::None;
        let mut show_item = |ui: &mut egui::Ui, _folder: &TreeViewFolder, item: &TreeViewItem, _scroll_to_expanded: bool| {
            let button = egui::Button::new(&item.display_name)
                .selected(sel_item.is_some_and(|sel_item| sel_item == item.item_id));
            let resp = ui.add(button);
            if resp.clicked() {
                item_action = TableItemAction::Select(item.item_id);
            }
            egui::Popup::context_menu(&resp).show(|ui| {
                if ui.add(menu_item(IMAGES.trash, " Remove Item")).clicked() {
                    item_action = TableItemAction::Remove(item.item_id);
                }
            });
        };

        tree.show(ui, &is_folder_open, &mut show_folder, &mut show_item);
        if ! matches!(item_action, TableItemAction::None) {
            item_action
        } else {
            folder_action
        }
    }

    fn add_item(
        &mut self,
        folder_id: Option<TreeViewFolderId>,
        store: &mut DataStore,
    ) -> Option<()> {
        let tree = self.trees.get_mut(&self.sel_table)?;
        let name = if let Some(folder_name) = folder_id.and_then(|folder_id| tree.get_node_name(folder_id)) {
            format!("{}/new_item", folder_name)
        } else {
            String::from("new_item")
        };
        if self.sel_table.is_item_table() {
            let sprite_id = store.asset_ids.sprites.get_first()?;
            let table = self.sel_table.get_store_item_table_mut(&mut store.tables)?;
            self.sel_item = Some(table.items.len());
            table.items.push(DataStoreTableItem {
                name,
                sprite_id,
            });
        } else if self.sel_table.is_effect_table() {
            let table = self.sel_table.get_store_effect_table_mut(&mut store.tables)?;
            self.sel_item = Some(table.names.len());
            table.names.push(name);
        } else if self.sel_table.is_string_table() {
            let table = self.sel_table.get_store_string_table_mut(&mut store.tables)?;
            self.sel_item = Some(table.items.len());
            table.items.push(DataStoreStringTableItem {
                name,
                value: String::new(),
            });
        }
        None
    }

    fn show_item_table(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        store: &mut DataStore,
        dialogs: &mut Dialogs
    ) -> Option<()> {
        let tree = self.trees.get_mut(&self.sel_table)?;
        let table = self.sel_table.get_store_item_table(&store.tables)?;
        tree.update_items(&table.items);
        match Self::show_tree(ui, tree, self.sel_item) {
            TableItemAction::Select(index) => {
                self.sel_item = Some(index);
            }
            TableItemAction::Add(folder_id) => {
                self.add_item(folder_id, store);
            }
            TableItemAction::Remove(index) => {
                if let Some(item_name) = self.sel_table.get_item_name(index, &store.tables) {
                    self.confirmation_action = ConfirmationAction::RemoveTableItem {
                        table_ref: self.sel_table,
                        index,
                    };
                    dialogs.confirmation.set_open(
                        wc,
                        "Remove Item",
                        format!("Remove this item?\n\n{}", item_name),
                        "Yes",
                        "No",
                    );
                }
            }
            TableItemAction::None => {}
        }
        None
    }

    fn show_effect_table(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        store: &mut DataStore,
        dialogs: &mut Dialogs
    ) -> Option<()> {
        let tree = self.trees.get_mut(&self.sel_table)?;
        let table = self.sel_table.get_store_effect_table(&store.tables)?;
        tree.update_items(&table.names);
        match Self::show_tree(ui, tree, self.sel_item) {
            TableItemAction::Select(index) => {
                self.sel_item = Some(index);
            }
            TableItemAction::Add(folder_id) => {
                self.add_item(folder_id, store);
            }
            TableItemAction::Remove(index) => {
                if let Some(item_name) = self.sel_table.get_item_name(index, &store.tables) {
                    self.confirmation_action = ConfirmationAction::RemoveTableItem {
                        table_ref: self.sel_table,
                        index,
                    };
                    dialogs.confirmation.set_open(
                        wc,
                        "Remove Item",
                        format!("Remove this item?\n\n{}", item_name),
                        "Yes",
                        "No",
                    );
                }
            }
            TableItemAction::None => {}
        }
        None
    }

    fn show_string_table(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        store: &mut DataStore,
        dialogs: &mut Dialogs
    ) -> Option<()> {
        let tree = self.trees.get_mut(&self.sel_table)?;
        let table = self.sel_table.get_store_string_table(&store.tables)?;
        tree.update_items(&table.items);
        match Self::show_tree(ui, tree, self.sel_item) {
            TableItemAction::Select(index) => {
                self.sel_item = Some(index);
            }
            TableItemAction::Add(folder_id) => {
                self.add_item(folder_id, store);
            }
            TableItemAction::Remove(index) => {
                if let Some(string) = self.sel_table.get_item_name(index, &store.tables) {
                    self.confirmation_action = ConfirmationAction::RemoveTableItem {
                        table_ref: self.sel_table,
                        index,
                    };
                    dialogs.confirmation.set_open(
                        wc,
                        "Remove Item",
                        format!("Remove this item?\n\n{}", string),
                        "Yes",
                        "No",
                    );
                }
            }
            TableItemAction::None => {}
        }
        None
    }

    fn show_item_table_item(
        &mut self,
        ui: &mut egui::Ui,
        _wc: &mut WindowContext,
        store: &mut DataStore,
    ) -> Option<()> {
        let sel_item = self.sel_item?;
        self.sort_asset_ids(store);

        if let Some(item) = self.sel_table.get_store_item_mut(&mut store.tables, sel_item) {
            egui::Grid::new("data_table_item_properties_grid")
                .num_columns(2)
                .spacing([8.0, 2.0])
                .show(ui, |ui| {
                    ui.label(format!("{}:", self.sel_table.id_name()));
                    ui.label(format!("{}", sel_item));
                    ui.end_row();

                    ui.label("Name:");
                    ui.text_edit_singleline(&mut item.name);
                    ui.end_row();

                    ui.label("Sprite:");
                    let sprite_name = if let Some(sprite) = store.assets.sprites.get(&item.sprite_id) {
                        &sprite.asset.name
                    } else {
                        "??"
                    };
                    egui::ComboBox::from_id_salt("data_table_item_sprite_combo")
                        .selected_text(sprite_name)
                        .show_ui(ui, |ui| {
                            for sprite_id in &self.sorted_sprite_ids {
                                if let Some(sprite) = store.assets.sprites.get(sprite_id) {
                                    ui.selectable_value(&mut item.sprite_id, sprite.asset.id, &sprite.asset.name);
                                }
                            }
                        });
                    ui.end_row();
                });
        }
        None
    }

    fn show_effect_table_item(
        &mut self,
        ui: &mut egui::Ui,
        _wc: &mut WindowContext,
        store: &mut DataStore,
    ) -> Option<()> {
        let sel_item = self.sel_item?;
        if let Some(name) = self.sel_table.get_store_effect_mut(&mut store.tables, sel_item) {
            egui::Grid::new("data_table_effect_properties_grid")
                .num_columns(2)
                .spacing([8.0, 2.0])
                .show(ui, |ui| {
                    ui.label(format!("{}:", self.sel_table.id_name()));
                    ui.label(format!("{}", sel_item));
                    ui.end_row();

                    ui.label("Name:");
                    ui.text_edit_singleline(name);
                    ui.end_row();
                });
        }
        None
    }

    fn show_string_table_item(
        &mut self,
        ui: &mut egui::Ui,
        _wc: &mut WindowContext,
        store: &mut DataStore,
    ) -> Option<()> {
        let sel_item = self.sel_item?;
        if let Some(item) = self.sel_table.get_store_string_mut(&mut store.tables, sel_item) {
            egui::Grid::new("data_table_string_properties_grid")
                .num_columns(2)
                .spacing([8.0, 2.0])
                .show(ui, |ui| {
                    ui.label(format!("{}:", self.sel_table.id_name()));
                    ui.label(format!("{}", sel_item));
                    ui.end_row();

                    ui.label("Name:");
                    ui.text_edit_singleline(&mut item.name);
                    ui.end_row();

                    ui.label("Value:");
                    ui.text_edit_singleline(&mut item.value);
                    ui.end_row();
                });
        }
        None
    }

    fn sort_asset_ids(&mut self, store: &DataStore) {
        store.asset_ids.sprites.copy_to(&mut self.sorted_sprite_ids);
        data_store::utils::sort_asset_ids_by_name(&mut self.sorted_sprite_ids, &store.assets.sprites);
    }

    pub fn show(&mut self, ui: &mut egui::Ui, wc: &mut WindowContext, store: &mut DataStore, dialogs: &mut Dialogs) {
        if dialogs.confirmation_result == DialogResult::Yes &&
            let ConfirmationAction::RemoveTableItem { table_ref, index } = self.confirmation_action {
                self.sel_table.remove_item(index, &mut store.tables);
                wc.add_editor_action(EditorAction::DataTableItemRemoved {
                    table_ref,
                    index,
                });
            }
        if dialogs.confirmation_result != DialogResult::None {
            dialogs.confirmation_result = DialogResult::None;
            self.confirmation_action = ConfirmationAction::None;
        }

        egui::Panel::bottom("editor_tables_footer").show(ui, |ui| {
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                ui.label(format!(
                    "[{} bytes] - {} upgrade{} / {} collectable{} / {} pickup{} / {} effect{} / {} flag{} / {} prompt{}",
                    store.tables.data_size(),
                    store.tables.upgrade.items.len(),
                    if store.tables.upgrade.items.len() != 1 { "s" } else { "" },
                    store.tables.collectable.items.len(),
                    if store.tables.collectable.items.len() != 1 { "s" } else { "" },
                    store.tables.pickup.items.len(),
                    if store.tables.pickup.items.len() != 1 { "s" } else { "" },
                    store.tables.effect.names.len(),
                    if store.tables.effect.names.len() != 1 { "s" } else { "" },
                    store.tables.flag.names.len(),
                    if store.tables.flag.names.len() != 1 { "s" } else { "" },
                    store.tables.interact_prompt.items.len(),
                    if store.tables.interact_prompt.items.len() != 1 { "s" } else { "" },
                ));
            });
        });

        egui::Panel::left("project_table_refs")
            .resizable(false)
            .exact_size(Self::TABLES_PANEL_WIDTH)
            .show(ui, |ui| {
                ui.add_space(12.0);
                ui.allocate_ui(egui::Vec2::new(Self::TABLES_PANEL_WIDTH, ui.available_height()), |ui| {
                    egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                        for table_ref in [
                            DataTableReference::Upgrades,
                            DataTableReference::Collectables,
                            DataTableReference::Pickups,
                            DataTableReference::Flags,
                            DataTableReference::Effects,
                            DataTableReference::InteractPrompts,
                        ] {
                            let button = egui::Button::image_and_text(
                                get_table_image(table_ref),
                                table_ref.title(),
                            )
                                .selected(self.sel_table == table_ref)
                                .frame_when_inactive(self.sel_table == table_ref)
                                .gap(8.0);
                            if ui.add(button).clicked() {
                                self.sel_table = table_ref;
                                self.sel_item = None;
                            }
                        }
                        ui.add_space(2.0);
                    });
                });
        });

        egui::Panel::right("project_table_item")
            .resizable(false)
            .exact_size(Self::PROPERTIES_PANEL_WIDTH)
            .show(ui, |ui| {
                ui.add_space(12.0);
                egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                    if self.sel_table.is_item_table() {
                        self.show_item_table_item(ui, wc, store);
                    } else if self.sel_table.is_effect_table() {
                        self.show_effect_table_item(ui, wc, store);
                    } else if self.sel_table.is_string_table() {
                        self.show_string_table_item(ui, wc, store);
                    }
                });
            });

        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                if self.sel_table.is_item_table() {
                    self.show_item_table(ui, wc, store, dialogs);
                } else if self.sel_table.is_effect_table() {
                    self.show_effect_table(ui, wc, store, dialogs);
                } else if self.sel_table.is_string_table() {
                    self.show_string_table(ui, wc, store, dialogs);
                }
            });
        });
    }
}
