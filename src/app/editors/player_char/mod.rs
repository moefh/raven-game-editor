mod properties;

use crate::misc::IMAGES;
use crate::data_store::{
    self,
    DataAssetId,
    DataAssetList,
    FontDataAssetId,
    DataAssetIdCollection,
    GenericAsset,
    DataStoreTables,
    PlayerChar,
    PlayerCharSuit,
    PlayerCharWeapon,
    PlayerCharMoveset,
    SpriteAnimation,
    Sfx,
    Font,
    Sprite,
    PropFont,
};

use super::{
    AssetEditorBase,
    WindowContext,
    DialogResult,
    DataTableItemEditor,
};
use super::dialogs::ConfirmationDialog;
use super::fixpoint::FixpointHexFormatter;
use super::super::{
    menu_item,
    menu_item_no_image,
};

use properties::PropertiesDialog;

pub struct PlayerCharEditorAssetLists<'a> {
    pub animations: &'a DataAssetList<SpriteAnimation>,
    pub sfxs: &'a DataAssetList<Sfx>,
    pub fonts: &'a DataAssetList<Font>,
    pub prop_fonts: &'a DataAssetList<PropFont>,
    pub sprites: &'a DataAssetList<Sprite>,
    pub asset_ids: &'a DataAssetIdCollection,
    pub tables: &'a DataStoreTables,
}

pub enum ItemAction {
    None,
    SelectCharacter,
    AddSuit,
    SelectSuit(usize),
    RemoveSuit(usize),
    AddWeapon,
    SelectWeapon(usize),
    RemoveWeapon(usize),
    AddMoveset,
    SelectMoveset(usize),
    RemoveMoveset(usize),
}

#[derive(Clone, Copy)]
pub enum ItemRef {
    Character,
    Suit(usize),
    Weapon(usize),
    Moveset(usize),
}

impl ItemRef {
    pub fn is_character(&self) -> bool {
        matches!(self, ItemRef::Character)
    }

    pub fn is_suit(&self, suit_index: usize) -> bool {
        if let ItemRef::Suit(index) = self && *index == suit_index {
            true
        } else {
            false
        }
    }

    pub fn is_weapon(&self, weapon_index: usize) -> bool {
        if let ItemRef::Weapon(index) = self && *index == weapon_index {
            true
        } else {
            false
        }
    }

    pub fn is_moveset(&self, moveset_index: usize) -> bool {
        if let ItemRef::Moveset(index) = self && *index == moveset_index {
            true
        } else {
            false
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum FontAssetTypeSel {
    Fixed,
    Prop,
}

impl FontAssetTypeSel {
    fn from_font_asset_id(font_asset_id: FontDataAssetId) -> Self {
        match font_asset_id {
            FontDataAssetId::Fixed(_) => FontAssetTypeSel::Fixed,
            FontDataAssetId::Prop(_) => FontAssetTypeSel::Prop,
        }
    }

    fn text(self) -> &'static str {
        match self {
            FontAssetTypeSel::Fixed => { "fixed" }
            FontAssetTypeSel::Prop => { "proportional" }
        }
    }
}

pub struct PlayerCharEditor {
    pub base: AssetEditorBase,
    editor: Editor,
    dialogs: Dialogs,
}

impl PlayerCharEditor {
    pub fn new(id: DataAssetId, open: bool) -> Self {
        PlayerCharEditor {
            base: AssetEditorBase::new(id, open),
            editor: Editor::new(id),
            dialogs: Dialogs::new(id),
        }
    }

    pub fn prepare_for_saving(&mut self, player_char: &mut PlayerChar) {
        self.editor.prepare_for_saving(player_char);
    }

    fn show_footer(ui: &mut egui::Ui, wc: &WindowContext, _editor: &Editor, base: &AssetEditorBase, player_char: &PlayerChar) {
        let margin = egui::Margin { left: 5, right: 5, top: 4, bottom: 0 };
        let bottom_frame = egui::Frame::NONE.inner_margin(margin).fill(base.footer_bg_color(wc, player_char.asset.id));
        egui::Panel::bottom(format!("editor_panel_{}_bottom", player_char.asset.id)).frame(bottom_frame).show(ui, |ui| {
            ui.horizontal(|ui| {
                let dirty = if base.is_dirty() { " (modified)" } else { "" };
                ui.add(egui::Label::new(format!(
                    "{} bytes{}",
                    player_char.data_size(),
                    dirty
                )).truncate());
            });
        });
    }

    pub fn show(&mut self, wc: &mut WindowContext, player_char: &mut PlayerChar, assets: &PlayerCharEditorAssetLists) {
        self.dialogs.show(wc, &mut self.editor, player_char);

        self.base.show_window(wc, player_char, [500.0, 350.0], [600.0, 450.0], |ui, wc, player_char, base| {
            Self::show_footer(ui, wc, &self.editor, base, player_char);
            self.editor.show(ui, wc, &mut self.dialogs, player_char, assets);
        });
    }
}

struct Dialogs {
    properties_dialog: PropertiesDialog,
    confirmation_dialog: ConfirmationDialog,
}

impl Dialogs {
    fn new(id: DataAssetId) -> Self {
        Dialogs {
            properties_dialog: PropertiesDialog::new(),
            confirmation_dialog: ConfirmationDialog::new(id),
       }
    }

    fn show(&mut self, wc: &mut WindowContext, _editor: &mut Editor, player_char: &mut PlayerChar) {
        if self.properties_dialog.open {
            self.properties_dialog.show(wc, player_char);
        }
    }
}

struct Editor {
    asset_id: DataAssetId,
    id_trees_panel: egui::Id,
    id_suits_tree: egui::Id,
    id_weapons_tree: egui::Id,
    id_movesets_tree: egui::Id,
    id_grid_char: String,
    id_grid_suit: String,
    id_grid_weapon: String,
    id_grid_moveset: String,
    selected_item: ItemRef,
    remove_item: ItemRef,
    data_table_item_editor: DataTableItemEditor,
    sorted_animation_ids: Vec<DataAssetId>,
    sorted_sfx_ids: Vec<DataAssetId>,
    sorted_font_ids: Vec<DataAssetId>,
    sorted_prop_font_ids: Vec<DataAssetId>,
    sorted_sprite_ids: Vec<DataAssetId>,
}

impl Editor {
    fn new(asset_id: DataAssetId) -> Self {
        Editor {
            asset_id,
            id_trees_panel: egui::Id::unique(format!("editor_{}_trees_panel", asset_id)),
            id_suits_tree: egui::Id::unique(format!("editor_{}_suits_tree", asset_id)),
            id_weapons_tree: egui::Id::unique(format!("editor_{}_weapons_tree", asset_id)),
            id_movesets_tree: egui::Id::unique(format!("editor_{}_movesets_tree", asset_id)),
            id_grid_char: format!("editor_panel_{}_char_grid", asset_id),
            id_grid_suit: format!("editor_panel_{}_suit_grid", asset_id),
            id_grid_weapon: format!("editor_panel_{}_weapon_grid", asset_id),
            id_grid_moveset: format!("editor_panel_{}_moveset_grid", asset_id),
            selected_item: ItemRef::Character,
            remove_item: ItemRef::Character,
            data_table_item_editor: DataTableItemEditor::new(),
            sorted_animation_ids: Vec::new(),
            sorted_sfx_ids: Vec::new(),
            sorted_font_ids: Vec::new(),
            sorted_prop_font_ids: Vec::new(),
            sorted_sprite_ids: Vec::new(),
        }
    }

    fn prepare_for_saving(&mut self, _player_char: &mut PlayerChar) {
    }

    fn ensure_valid_selection(&mut self, player_char: &PlayerChar) {
        match self.selected_item {
            ItemRef::Character => {
                // nothing to do; selection is always valid
            }
            ItemRef::Suit(index) => {
                if player_char.suits.get(index).is_none() {
                    self.selected_item = ItemRef::Character;
                }
            }
            ItemRef::Weapon(index) => {
                if player_char.weapons.get(index).is_none() {
                    self.selected_item = ItemRef::Character;
                }
            }
            ItemRef::Moveset(index) => {
                if player_char.movesets.get(index).is_none() {
                    self.selected_item = ItemRef::Character;
                }
            }
        }
    }

    fn remove_item(&mut self, player_char: &mut PlayerChar, item: ItemRef) {
        match item {
            ItemRef::Suit(index) => {
                if index < player_char.suits.len() {
                    player_char.suits.remove(index);
                    self.ensure_valid_selection(player_char);
                }
            }
            ItemRef::Weapon(index) => {
                if index < player_char.weapons.len() {
                    player_char.weapons.remove(index);
                    self.ensure_valid_selection(player_char);
                }
            }
            ItemRef::Moveset(index) => {
                if index < player_char.movesets.len() {
                    player_char.movesets.remove(index);
                    self.ensure_valid_selection(player_char);
                }
            }
            ItemRef::Character => {}
        }
    }

    fn request_remove_item(
        &mut self,
        wc: &mut WindowContext,
        dialogs: &mut Dialogs,
        player_char: &PlayerChar,
        remove_item: ItemRef,
    ) {
        self.remove_item = remove_item;
        match remove_item {
            ItemRef::Suit(index) => {
                if let Some(suit) = player_char.suits.get(index) {
                    dialogs.confirmation_dialog.set_open(
                        wc,
                        "Remove Suit",
                        format!("Remove suit '{}'?", suit.name),
                        "Yes",
                        "No"
                    );
                }
            }
            ItemRef::Weapon(index) => {
                if let Some(weapon) = player_char.weapons.get(index) {
                    dialogs.confirmation_dialog.set_open(
                        wc,
                        "Remove Weapon",
                        format!("Remove weapon '{}'?", weapon.name),
                        "Yes",
                        "No"
                    );
                }
            }
            ItemRef::Moveset(index) => {
                if let Some(moveset) = player_char.movesets.get(index) {
                    dialogs.confirmation_dialog.set_open(
                        wc,
                        "Remove Moveset",
                        format!("Remove moveset '{}'?", moveset.name),
                        "Yes",
                        "No"
                    );
                }
            }
            ItemRef::Character => {}
        }
    }

    fn run_action(
        &mut self,
        wc: &mut WindowContext,
        dialogs: &mut Dialogs,
        player_char: &mut PlayerChar,
        action: ItemAction,
        assets: &PlayerCharEditorAssetLists,
    ) {
        match action {
            ItemAction::SelectCharacter => {
                self.selected_item = ItemRef::Character;
            }
            ItemAction::SelectSuit(index) => {
                self.selected_item = ItemRef::Suit(index);
            }
            ItemAction::SelectWeapon(index) => {
                self.selected_item = ItemRef::Weapon(index);
            }
            ItemAction::SelectMoveset(index) => {
                self.selected_item = ItemRef::Moveset(index);
            }
            ItemAction::AddSuit => {
                if let Some(anim_id) = assets.asset_ids.animations.get_first() {
                    let index = player_char.suits.len();
                    player_char.suits.push(PlayerCharSuit::new("new_suit", anim_id));
                    self.selected_item = ItemRef::Suit(index);
                } else {
                    wc.open_message_box("No Sprite Animation Available", "You must create a sprite animation first!");
                }
            }
            ItemAction::AddWeapon => {
                if let Some(anim_id) = assets.asset_ids.animations.get_first() {
                    let index = player_char.weapons.len();
                    player_char.weapons.push(PlayerCharWeapon::new("new_weapon", anim_id, anim_id));
                    self.selected_item = ItemRef::Weapon(index);
                } else {
                    wc.open_message_box("No Sprite Animation Available", "You must create a sprite animation first!");
                }
            }
            ItemAction::AddMoveset => {
                let index = player_char.movesets.len();
                player_char.movesets.push(PlayerCharMoveset::new("new_moveset"));
                self.selected_item = ItemRef::Moveset(index);
            }
            ItemAction::RemoveSuit(index) => {
                self.request_remove_item(wc, dialogs, player_char, ItemRef::Suit(index));
            }
            ItemAction::RemoveWeapon(index) => {
                self.request_remove_item(wc, dialogs, player_char, ItemRef::Weapon(index));
            }
            ItemAction::RemoveMoveset(index) => {
                self.request_remove_item(wc, dialogs, player_char, ItemRef::Moveset(index));
            }
            ItemAction::None => {}
        }
    }

    fn show_menu_bar(&mut self, ui: &mut egui::Ui, wc: &mut WindowContext, dialogs: &mut Dialogs, player_char: &mut PlayerChar) {
        egui::Panel::top(format!("editor_panel_{}_top", self.asset_id)).show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.menu_button("Character", |ui| {
                    if ui.add(menu_item(IMAGES.properties, " Properties...")).clicked() {
                        dialogs.properties_dialog.set_open(wc, player_char);
                    }
                });
            });
        });
    }

    fn show_char_item(&self, ui: &mut egui::Ui) -> ItemAction {
        let mut selected = self.selected_item.is_character();
        let resp = ui.toggle_value(&mut selected, "Basic Info");
        if resp.clicked() || resp.secondary_clicked() {
            ItemAction::SelectCharacter
        } else {
            ItemAction::None
        }
    }

    fn show_suits_tree(
        &mut self,
        ui: &mut egui::Ui,
        _wc: &mut WindowContext,
        _dialogs: &mut Dialogs,
        player_char: &mut PlayerChar
    ) -> ItemAction {
        let mut action = ItemAction::None;
        let node = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), self.id_suits_tree, true);
        let mut toggle_node_open = false;
        let mut node_resp = node.show_header(ui, |ui| {
            let resp = ui.add(egui::Label::new("Suits").selectable(false).sense(egui::Sense::click()));
            egui::Popup::context_menu(&resp).show(|ui| {
                if ui.add(menu_item_no_image(" Add suit")).clicked() {
                    action = ItemAction::AddSuit;
                }
            });
            toggle_node_open = resp.clicked();
        });
        if toggle_node_open {
            node_resp.toggle();
        }
        node_resp.body(|ui| {
            for (suit_index, suit) in player_char.suits.iter().enumerate() {
                let mut selected = self.selected_item.is_suit(suit_index);
                let resp = ui.toggle_value(&mut selected, &suit.name);
                if resp.clicked() || resp.secondary_clicked() {
                    action = ItemAction::SelectSuit(suit_index);
                }
                egui::Popup::context_menu(&resp).show(|ui| {
                    if ui.add(menu_item_no_image(" Remove suit")).clicked() {
                        action = ItemAction::RemoveSuit(suit_index);
                    }
                });
            }
        });
        action
    }

    fn show_weapons_tree(
        &mut self,
        ui: &mut egui::Ui,
        _wc: &mut WindowContext,
        _dialogs: &mut Dialogs,
        player_char: &mut PlayerChar
    ) -> ItemAction {
        let mut action = ItemAction::None;
        let node = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), self.id_weapons_tree, true);
        let mut toggle_node_open = false;
        let mut node_resp = node.show_header(ui, |ui| {
            let resp = ui.add(egui::Label::new("Weapons").selectable(false).sense(egui::Sense::click()));
            egui::Popup::context_menu(&resp).show(|ui| {
                if ui.add(menu_item_no_image(" Add weapon")).clicked() {
                    action = ItemAction::AddWeapon;
                }
            });
            toggle_node_open = resp.clicked();
        });
        if toggle_node_open {
            node_resp.toggle();
        }
        node_resp.body(|ui| {
            for (weapon_index, weapon) in player_char.weapons.iter().enumerate() {
                let mut selected = self.selected_item.is_weapon(weapon_index);
                let resp = ui.toggle_value(&mut selected, &weapon.name);
                if resp.clicked() || resp.secondary_clicked() {
                    action = ItemAction::SelectWeapon(weapon_index);
                }
                egui::Popup::context_menu(&resp).show(|ui| {
                    if ui.add(menu_item_no_image(" Remove weapon")).clicked() {
                        action = ItemAction::RemoveWeapon(weapon_index);
                    }
                });
            }
        });
        action
    }

    fn show_movesets_tree(
        &mut self,
        ui: &mut egui::Ui,
        _wc: &mut WindowContext,
        _dialogs: &mut Dialogs,
        player_char: &mut PlayerChar
    ) -> ItemAction {
        let mut action = ItemAction::None;
        let node = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), self.id_movesets_tree, true);
        let mut toggle_node_open = false;
        let mut node_resp = node.show_header(ui, |ui| {
            let resp = ui.add(egui::Label::new("Movesets").selectable(false).sense(egui::Sense::click()));
            egui::Popup::context_menu(&resp).show(|ui| {
                if ui.add(menu_item_no_image(" Add moveset")).clicked() {
                    action = ItemAction::AddMoveset;
                }
            });
            toggle_node_open = resp.clicked();
        });
        if toggle_node_open {
            node_resp.toggle();
        }
        node_resp.body(|ui| {
            for (moveset_index, moveset) in player_char.movesets.iter().enumerate() {
                let mut selected = self.selected_item.is_moveset(moveset_index);
                let resp = ui.toggle_value(&mut selected, &moveset.name);
                if resp.clicked() || resp.secondary_clicked() {
                    action = ItemAction::SelectMoveset(moveset_index);
                }
                egui::Popup::context_menu(&resp).show(|ui| {
                    if ui.add(menu_item_no_image(" Remove moveset")).clicked() {
                        action = ItemAction::RemoveMoveset(moveset_index);
                    }
                });
            }
        });
        action
    }

    fn show_number_editor<N: egui::emath::Numeric>(
        ui: &mut egui::Ui,
        val: &mut N,
        range: core::ops::RangeInclusive<N>,
    ) {
        ui.add(egui::DragValue::new(val).range(range).min_size(egui::Vec2::new(60.0, 0.0)));
    }

    fn show_fixpoint_hex_editor<N: egui::emath::Numeric>(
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

    fn show_asset_id_editor<A: GenericAsset>(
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

    fn show_moveset_index_editor(
        ui: &mut egui::Ui,
        combo_id: &str,
        moveset_index: &mut u8,
        movesets: &[PlayerCharMoveset],
    ) {
        let moveset_name = movesets.get(*moveset_index as usize).map(|m| m.name.as_str()).unwrap_or_else(|| {
            if *moveset_index == u8::MAX {
                "(none)"
            } else {
                "??"
            }
        });
        egui::ComboBox::from_id_salt(combo_id)
            .selected_text(moveset_name)
            .show_ui(ui, |ui| {
                ui.selectable_value(moveset_index, u8::MAX, "(none)");
                for (index, moveset) in movesets.iter().enumerate() {
                    ui.selectable_value(moveset_index, index as u8, &moveset.name);
                }
            });
    }

    fn show_char_editor_tab(
        &mut self,
        ui: &mut egui::Ui,
        _wc: &mut WindowContext,
        _dialogs: &mut Dialogs,
        player_char: &mut PlayerChar,
        assets: &PlayerCharEditorAssetLists,
    ) {
        egui::Panel::top(format!("editor_{}_char_top", self.asset_id)).show(ui, |ui| {
            ui.add_space(4.0);
            ui.heading("Character");
            ui.add_space(1.0);
        });
        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_space(5.0);
            egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                egui::Grid::new(&self.id_grid_char)
                    .num_columns(2)
                    .spacing([8.0, 4.0])
                    .show(ui, |ui| {
                        ui.label("Font Type:");
                        let mut font_type_sel = FontAssetTypeSel::from_font_asset_id(player_char.msg_font_id);
                        egui::ComboBox::from_id_salt("char_font_type")
                            .selected_text(font_type_sel.text())
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut font_type_sel,
                                    FontAssetTypeSel::Fixed,
                                    FontAssetTypeSel::Fixed.text(),
                                );
                                ui.selectable_value(
                                    &mut font_type_sel,
                                    FontAssetTypeSel::Prop,
                                    FontAssetTypeSel::Prop.text(),
                                );
                            });
                        ui.end_row();
                        if FontAssetTypeSel::from_font_asset_id(player_char.msg_font_id) != font_type_sel {
                            match font_type_sel {
                                FontAssetTypeSel::Fixed if let Some(font_id) = self.sorted_font_ids.first() => {
                                    player_char.msg_font_id = FontDataAssetId::Fixed(*font_id);
                                }
                                FontAssetTypeSel::Prop if let Some(font_id) = self.sorted_prop_font_ids.first() => {
                                    player_char.msg_font_id = FontDataAssetId::Prop(*font_id);
                                }
                                _ => {}
                            }
                        }

                        ui.label("Font:");
                        match &mut player_char.msg_font_id {
                            FontDataAssetId::Fixed(font_id) => {
                                Self::show_asset_id_editor(
                                    ui,
                                    "char_font_id",
                                    assets.fonts,
                                    &self.sorted_font_ids,
                                    font_id
                                );
                            }
                            FontDataAssetId::Prop(prop_font_id) => {
                                Self::show_asset_id_editor(
                                    ui,
                                    "char_prop_font_id",
                                    assets.prop_fonts,
                                    &self.sorted_prop_font_ids,
                                    prop_font_id
                                );
                            }
                        }
                        ui.end_row();

                        ui.label("Suits HUD:");
                        Self::show_asset_id_editor(
                            ui,
                            "char_suits_sprite_id",
                            assets.sprites,
                            &self.sorted_sprite_ids,
                            &mut player_char.hud_suits_sprite_id
                        );
                        ui.end_row();

                        ui.label("Weapons HUD:");
                        Self::show_asset_id_editor(
                            ui,
                            "char_weapons_sprite_id",
                            assets.sprites,
                            &self.sorted_sprite_ids,
                            &mut player_char.hud_weapons_sprite_id
                        );
                        ui.end_row();

                        ui.label("Health meter HUD:");
                        Self::show_asset_id_editor(
                            ui,
                            "char_health_meter_sprite_id",
                            assets.sprites,
                            &self.sorted_sprite_ids,
                            &mut player_char.hud_health_meter_sprite_id,
                        );
                        ui.end_row();

                        ui.label("Health tanks HUD:");
                        Self::show_asset_id_editor(
                            ui,
                            "char_health_tanks_sprite_id",
                            assets.sprites,
                            &self.sorted_sprite_ids,
                            &mut player_char.hud_health_tanks_sprite_id,
                        );
                        ui.end_row();

                        ui.label("Nintendo Gamepad Buttons:");
                        Self::show_asset_id_editor(
                            ui,
                            "char_nintendo_gamepad_sprite_id",
                            assets.sprites,
                            &self.sorted_sprite_ids,
                            &mut player_char.msg_nintendo_gamepad_sprite_id
                        );
                        ui.end_row();

                        ui.label("Keyboard Gamepad Buttons:");
                        Self::show_asset_id_editor(
                            ui,
                            "char_keyboard_gamepad_sprite_id",
                            assets.sprites,
                            &self.sorted_sprite_ids,
                            &mut player_char.msg_keyboard_gamepad_sprite_id
                        );
                        ui.end_row();

                        ui.label("PSX Gamepad Buttons:");
                        Self::show_asset_id_editor(
                            ui,
                            "char_psx_gamepad_sprite_id",
                            assets.sprites,
                            &self.sorted_sprite_ids,
                            &mut player_char.msg_psx_gamepad_sprite_id
                        );
                        ui.end_row();

                        ui.label("XBOX Gamepad Buttons:");
                        Self::show_asset_id_editor(
                            ui,
                            "char_xbox_gamepad_sprite_id",
                            assets.sprites,
                            &self.sorted_sprite_ids,
                            &mut player_char.msg_xbox_gamepad_sprite_id
                        );
                        ui.end_row();

                        ui.label("Health pickup:");
                        self.data_table_item_editor.show_pickup_id_editor(
                            ui,
                            "weapon_ammo_pickup",
                            &mut player_char.health_pickup_id,
                            assets.tables,
                        );
                        ui.end_row();
                    });
            });
        });
    }

    fn show_suit_editor_tab(
        &mut self,
        ui: &mut egui::Ui,
        _wc: &mut WindowContext,
        _dialogs: &mut Dialogs,
        player_char: &mut PlayerChar,
        suit_index: usize,
        assets: &PlayerCharEditorAssetLists,
    ) {
        egui::Panel::top(format!("editor_{}_suit_top", self.asset_id)).show(ui, |ui| {
            ui.add_space(4.0);
            ui.heading("Suit");
            ui.add_space(1.0);
        });
        if let Some(suit) = player_char.suits.get_mut(suit_index) {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.add_space(5.0);
                egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                    egui::Grid::new(&self.id_grid_suit)
                        .num_columns(2)
                        .spacing([8.0, 4.0])
                        .show(ui, |ui| {
                            ui.label("Name:");
                            ui.text_edit_singleline(&mut suit.name);
                            ui.end_row();

                            ui.label("Animation:");
                            Self::show_asset_id_editor(
                                ui,
                                "suit_animation_id",
                                assets.animations,
                                &self.sorted_animation_ids,
                                &mut suit.anim_id
                            );
                            ui.end_row();

                            ui.label("Req Upgrade:");
                            self.data_table_item_editor.show_upgrade_id_editor(
                                ui,
                                "suit_req_upgrade_id",
                                &mut suit.req_upgrade_id,
                                assets.tables,
                            );
                            ui.end_row();

                            // === weapons =================================
                            ui.end_row();
                            ui.label("Weapons");
                            ui.separator();
                            ui.end_row();

                            for (weapon_index, weapon) in player_char.weapons.iter().enumerate() {
                                ui.label("");
                                let orig_checked = suit.weapon_indices.contains(&((weapon_index & 0xff) as u8));
                                let mut checked = orig_checked;
                                ui.add(egui::Checkbox::new(&mut checked, &weapon.name));
                                if checked != orig_checked {
                                    if checked {
                                        suit.weapon_indices.push((weapon_index & 0xff) as u8);
                                    } else {
                                        suit.weapon_indices.retain(|&idx| idx as usize != weapon_index);
                                    }
                                }
                                ui.end_row();
                            }

                            // === movesets =================================
                            ui.end_row();
                            ui.label("Movesets");
                            ui.separator();
                            ui.end_row();

                            ui.label("   Moveset 1:");
                            Self::show_moveset_index_editor(
                                ui,
                                "suit_moveset1",
                                &mut suit.moveset1_index,
                                &player_char.movesets,
                            );
                            ui.end_row();

                            ui.label("   Moveset 2:");
                            Self::show_moveset_index_editor(
                                ui,
                                "suit_moveset2",
                                &mut suit.moveset2_index,
                                &player_char.movesets,
                            );
                            ui.end_row();

                            ui.label("   Moveset 3:");
                            Self::show_moveset_index_editor(
                                ui,
                                "suit_moveset3",
                                &mut suit.moveset3_index,
                                &player_char.movesets,
                            );
                            ui.end_row();
                        });
                });
            });
        } else {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.label("Invalid suit selection!");
            });
        }
    }

    fn show_weapon_editor_tab(
        &mut self,
        ui: &mut egui::Ui,
        _wc: &mut WindowContext,
        _dialogs: &mut Dialogs,
        player_char: &mut PlayerChar,
        weapon_index: usize,
        assets: &PlayerCharEditorAssetLists,
    ) {
        egui::Panel::top(format!("editor_{}_weapon_top", self.asset_id)).show(ui, |ui| {
            ui.add_space(4.0);
            ui.heading("Weapon");
            ui.add_space(1.0);
        });
        if let Some(weapon) = player_char.weapons.get_mut(weapon_index) {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.add_space(5.0);
                egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                    egui::Grid::new(&self.id_grid_weapon)
                        .num_columns(2)
                        .spacing([8.0, 4.0])
                        .show(ui, |ui| {
                            ui.label("Name:");
                            ui.text_edit_singleline(&mut weapon.name);
                            ui.end_row();

                            ui.label("Req collectable:");
                            self.data_table_item_editor.show_collectable_id_editor(
                                ui,
                                "weapon_req_collectable_id",
                                &mut weapon.req_collectable_id,
                                assets.tables,
                            );
                            ui.end_row();

                            // === shooting =================================
                            ui.end_row();
                            ui.label("Shooting");
                            ui.separator();
                            ui.end_row();

                            ui.label("   Animation:");
                            Self::show_asset_id_editor(
                                ui,
                                "weapon_shoot_animation_id",
                                assets.animations,
                                &self.sorted_animation_ids,
                                &mut weapon.shoot.anim_id
                            );
                            ui.end_row();

                            ui.label("   Shoot SFX:");
                            Self::show_optional_asset_id_editor(
                                ui,
                                "weapon_shoot_sfx_id",
                                assets.sfxs,
                                &self.sorted_sfx_ids,
                                &mut weapon.shoot.sfx_id
                            );
                            ui.end_row();

                            if weapon.shoot.sfx_id.is_some() {
                                ui.label("       Volume:");
                                Self::show_fixpoint_hex_editor(
                                    ui,
                                    &mut weapon.shoot.sfx_volume,
                                    1, 2, 0..=u16::MAX,
                                    ""
                                );
                                ui.end_row();

                                ui.label("       Pitch shift:");
                                Self::show_fixpoint_hex_editor(
                                    ui,
                                    &mut weapon.shoot.sfx_pitch_shift,
                                    1, 3, 0..=u16::MAX,
                                    ""
                                );
                                ui.end_row();
                            }

                            ui.label("   Duration:");
                            ui.horizontal(|ui| {
                                Self::show_number_editor(ui, &mut weapon.shoot.anim_len, 0..=u8::MAX);
                                ui.label("frames");
                            });
                            ui.end_row();

                            ui.label("   Crouch X:");
                            ui.horizontal(|ui| {
                                Self::show_number_editor(ui, &mut weapon.shoot.crouch_x, i8::MIN..=i8::MAX);
                                ui.label("px");
                            });
                            ui.end_row();

                            ui.label("   Crouch Y:");
                            ui.horizontal(|ui| {
                                Self::show_number_editor(ui, &mut weapon.shoot.crouch_y, i8::MIN..=i8::MAX);
                                ui.label("px");
                            });
                            ui.end_row();

                            // === bullets ==================================
                            ui.end_row();
                            ui.label("Bullets");
                            ui.separator();
                            ui.end_row();

                            ui.label("   Animation:");
                            Self::show_asset_id_editor(
                                ui,
                                "weapon_bullet_animation_id",
                                assets.animations,
                                &self.sorted_animation_ids,
                                &mut weapon.bullet.anim_id
                            );
                            ui.end_row();

                            ui.label("   Hit Animation:");
                            Self::show_optional_asset_id_editor(
                                ui,
                                "weapon_bullet_hit_anim_id",
                                assets.animations,
                                &self.sorted_animation_ids,
                                &mut weapon.bullet.hit_anim_id
                            );
                            ui.end_row();

                            ui.label("   Hit SFX:");
                            Self::show_optional_asset_id_editor(
                                ui,
                                "weapon_bullet_hit_sfx_id",
                                assets.sfxs,
                                &self.sorted_sfx_ids,
                                &mut weapon.bullet.hit_sfx_id
                            );
                            ui.end_row();

                            if weapon.bullet.hit_sfx_id.is_some() {
                                ui.label("       Volume:");
                                Self::show_fixpoint_hex_editor(
                                    ui,
                                    &mut weapon.bullet.hit_sfx_volume,
                                    1, 2, 0..=u16::MAX,
                                    ""
                                );
                                ui.end_row();

                                ui.label("       Pitch shift:");
                                Self::show_fixpoint_hex_editor(
                                    ui,
                                    &mut weapon.bullet.hit_sfx_pitch_shift,
                                    1, 3, 0..=u16::MAX,
                                    ""
                                );
                                ui.end_row();
                            }

                            ui.label("   Ammo pickup:");
                            self.data_table_item_editor.show_pickup_id_editor(
                                ui,
                                "weapon_ammo_pickup",
                                &mut weapon.bullet.ammo_pickup_id,
                                assets.tables,
                            );
                            ui.end_row();

                            ui.label("   Initial delay:");
                            ui.horizontal(|ui| {
                                Self::show_number_editor(
                                    ui,
                                    &mut weapon.bullet.initial_delay,
                                    0..=u8::MAX
                                );
                                ui.label("frames");
                            });
                            ui.end_row();

                            ui.label("   Repeat interval:");
                            ui.horizontal(|ui| {
                                Self::show_number_editor(ui, &mut weapon.bullet.interval, 0..=u8::MAX);
                                ui.label("frames");
                            });
                            ui.end_row();

                            ui.label("   Damage:");
                            ui.horizontal(|ui| {
                                Self::show_number_editor(ui, &mut weapon.bullet.damage, 0..=u16::MAX);
                            });
                            ui.end_row();

                            ui.label("   Spawn X:");
                            ui.horizontal(|ui| {
                                Self::show_number_editor(ui, &mut weapon.bullet.x, i8::MIN..=i8::MAX);
                                ui.label("px");
                            });
                            ui.end_row();

                            ui.label("   Spawn Y:");
                            ui.horizontal(|ui| {
                                Self::show_number_editor(ui, &mut weapon.bullet.y, i8::MIN..=i8::MAX);
                                ui.label("px");
                            });
                            ui.end_row();

                            ui.label("   Move Dx:");
                            Self::show_fixpoint_hex_editor(
                                ui,
                                &mut weapon.bullet.dx,
                                1, 2, i16::MIN..=i16::MAX,
                                "px/frame"
                            );
                            ui.end_row();

                            ui.label("   Move Dy:");
                            Self::show_fixpoint_hex_editor(
                                ui,
                                &mut weapon.bullet.dy,
                                1, 2, i16::MIN..=i16::MAX,
                                "px/frame"
                            );
                            ui.end_row();
                        });
                });
            });
        } else {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.label("Invalid weapon selection!");
            });
        }
    }

    fn show_moveset_editor_tab(
        &mut self,
        ui: &mut egui::Ui,
        _wc: &mut WindowContext,
        _dialogs: &mut Dialogs,
        player_char: &mut PlayerChar,
        moveset_index: usize,
        _assets: &PlayerCharEditorAssetLists,
    ) {
        egui::Panel::top(format!("editor_{}_moveset_top", self.asset_id)).show(ui, |ui| {
            ui.add_space(4.0);
            ui.heading("Moveset");
            ui.add_space(1.0);
        });
        if let Some(moveset) = player_char.movesets.get_mut(moveset_index) {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.add_space(5.0);
                egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                    egui::Grid::new(&self.id_grid_moveset)
                        .num_columns(2)
                        .spacing([8.0, 4.0])
                        .show(ui, |ui| {
                            ui.label("Name:");
                            ui.text_edit_singleline(&mut moveset.name);
                            ui.end_row();


                            ui.label("Floor friction:");
                            Self::show_fixpoint_hex_editor(
                                ui,
                                &mut moveset.dx_floor_friction,
                                1, 2, i16::MIN..=i16::MAX,
                                "px/frame^2"
                            );
                            ui.end_row();

                            ui.label("Air friction:");
                            Self::show_fixpoint_hex_editor(
                                ui,
                                &mut moveset.dx_air_friction,
                                1, 2, i16::MIN..=i16::MAX,
                                "px/frame^2"
                            );
                            ui.end_row();

                            ui.label("DX accel:");
                            Self::show_fixpoint_hex_editor(
                                ui,
                                &mut moveset.dx_accel,
                                1, 2, i16::MIN..=i16::MAX,
                                "px/frame^2"
                            );
                            ui.end_row();

                            ui.label("DX max:");
                            Self::show_fixpoint_hex_editor(
                                ui,
                                &mut moveset.dx_max,
                                1, 2, i16::MIN..=i16::MAX,
                                "px/frame"
                            );
                            ui.end_row();

                            ui.label("Gravity:");
                            Self::show_fixpoint_hex_editor(
                                ui,
                                &mut moveset.dy_gravity,
                                1, 2, i16::MIN..=i16::MAX,
                                "px/frame^2"
                            );
                            ui.end_row();

                            ui.label("Jump start:");
                            Self::show_fixpoint_hex_editor(
                                ui,
                                &mut moveset.dy_jump_start,
                                1, 2, i16::MIN..=i16::MAX,
                                "px/frame^2"
                            );
                            ui.end_row();

                            ui.label("Jump hold:");
                            Self::show_fixpoint_hex_editor(
                                ui,
                                &mut moveset.dy_jump_hold,
                                1, 2, i16::MIN..=i16::MAX,
                                "px/frame^2"
                            );
                            ui.end_row();

                            ui.label("DY max:");
                            Self::show_fixpoint_hex_editor(
                                ui,
                                &mut moveset.dy_max,
                                1, 2, i16::MIN..=i16::MAX,
                                "px/frame"
                            );
                            ui.end_row();
                        });
                });
            });
        } else {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.label("Invalid moveset selection!");
            });
        }
    }

    fn clear_sorted_ids(&mut self) {
        self.sorted_animation_ids.clear();
        self.sorted_sfx_ids.clear();
        self.sorted_font_ids.clear();
        self.sorted_prop_font_ids.clear();
        self.sorted_sprite_ids.clear();
    }

    fn sort_ids(&mut self, assets: &PlayerCharEditorAssetLists) {
        self.data_table_item_editor.sort_indices(assets.tables);

        if self.sorted_animation_ids.len() != assets.asset_ids.animations.len() ||
            self.sorted_sfx_ids.len() != assets.asset_ids.sfxs.len() ||
            self.sorted_font_ids.len() != assets.asset_ids.fonts.len() ||
            self.sorted_prop_font_ids.len() != assets.asset_ids.prop_fonts.len() ||
            self.sorted_sprite_ids.len() != assets.asset_ids.sprites.len() {
            self.clear_sorted_ids();
        }

        if self.sorted_animation_ids.is_empty() {
            assets.asset_ids.animations.copy_to(&mut self.sorted_animation_ids);
            data_store::utils::sort_asset_ids_by_name(&mut self.sorted_animation_ids, assets.animations);
        }
        if self.sorted_sfx_ids.is_empty() {
            assets.asset_ids.sfxs.copy_to(&mut self.sorted_sfx_ids);
            data_store::utils::sort_asset_ids_by_name(&mut self.sorted_sfx_ids, assets.sfxs);
        }
        if self.sorted_font_ids.is_empty() {
            assets.asset_ids.fonts.copy_to(&mut self.sorted_font_ids);
            data_store::utils::sort_asset_ids_by_name(&mut self.sorted_font_ids, assets.fonts);
        }
        if self.sorted_prop_font_ids.is_empty() {
            assets.asset_ids.prop_fonts.copy_to(&mut self.sorted_prop_font_ids);
            data_store::utils::sort_asset_ids_by_name(&mut self.sorted_prop_font_ids, assets.prop_fonts);
        }
        if self.sorted_sprite_ids.is_empty() {
            assets.asset_ids.sprites.copy_to(&mut self.sorted_sprite_ids);
            data_store::utils::sort_asset_ids_by_name(&mut self.sorted_sprite_ids, assets.sprites);
        }
    }

    fn show(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        dialogs: &mut Dialogs,
        player_char: &mut PlayerChar,
        assets: &PlayerCharEditorAssetLists,
    ) {
        self.sort_ids(assets);
        self.ensure_valid_selection(player_char);
        if dialogs.confirmation_dialog.open && dialogs.confirmation_dialog.show(wc) == DialogResult::Yes {
            self.remove_item(player_char, self.remove_item);
            self.remove_item = ItemRef::Character;
        }

        self.show_menu_bar(ui, wc, dialogs, player_char);

        egui::Panel::left(self.id_trees_panel).resizable(false).exact_size(200.0).show(ui, |ui| {
            ui.add_space(5.0);
            egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                let action = self.show_char_item(ui);
                self.run_action(wc, dialogs, player_char, action, assets);
                let action = self.show_suits_tree(ui, wc, dialogs, player_char);
                self.run_action(wc, dialogs, player_char, action, assets);
                let action = self.show_weapons_tree(ui, wc, dialogs, player_char);
                self.run_action(wc, dialogs, player_char, action, assets);
                let action = self.show_movesets_tree(ui, wc, dialogs, player_char);
                self.run_action(wc, dialogs, player_char, action, assets);
            });
        });

        match self.selected_item {
            ItemRef::Character => { self.show_char_editor_tab(ui, wc, dialogs, player_char, assets); }
            ItemRef::Suit(index) => { self.show_suit_editor_tab(ui, wc, dialogs, player_char, index, assets); }
            ItemRef::Weapon(index) => { self.show_weapon_editor_tab(ui, wc, dialogs, player_char, index, assets); }
            ItemRef::Moveset(index) => { self.show_moveset_editor_tab(ui, wc, dialogs, player_char, index, assets); }
        }
    }
}
