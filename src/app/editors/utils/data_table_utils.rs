use crate::data_store::{
    DataStore,
    DataStoreTables,
    DataStoreItemTable,
    DataStoreStringTable,
    DataStoreEffectTable,
    DataStoreTableItem,
    DataStoreStringTableItem,
    Room,
    RoomTriggerType,
    RoomCutsceneActionType,
};
use super::super::{
    WindowContext,
    EditorStore,
};
use super::super::super::widgets::{
    TreeViewItemTrait,
};

impl TreeViewItemTrait for DataStoreTableItem {
    fn name(&self) -> &str {
        &self.name
    }

    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        PartialOrd::partial_cmp(&self.name, &other.name)
    }
}

impl TreeViewItemTrait for DataStoreStringTableItem {
    fn name(&self) -> &str {
        &self.name
    }

    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        PartialOrd::partial_cmp(&self.name, &other.name)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum DataTableReference {
    Upgrades,
    Collectables,
    Pickups,
    Effects,
    Flags,
    InteractPrompts,
}

impl DataTableReference {
    pub fn get_store_item_table(self, store_tables: &DataStoreTables) -> Option<&DataStoreItemTable> {
        match self {
            DataTableReference::Upgrades => { Some(&store_tables.upgrade) }
            DataTableReference::Collectables => { Some(&store_tables.collectable) }
            DataTableReference::Pickups => { Some(&store_tables.pickup) }
            DataTableReference::Effects | DataTableReference::Flags | DataTableReference::InteractPrompts => { None }
        }
    }

    pub fn get_store_item_table_mut(self, store_tables: &mut DataStoreTables) -> Option<&mut DataStoreItemTable> {
        match self {
            DataTableReference::Upgrades => { Some(&mut store_tables.upgrade) }
            DataTableReference::Collectables => { Some(&mut store_tables.collectable) }
            DataTableReference::Pickups => { Some(&mut store_tables.pickup) }
            DataTableReference::Effects | DataTableReference::Flags | DataTableReference::InteractPrompts => { None }
        }
    }

    pub fn get_store_effect_table(self, store_tables: &DataStoreTables) -> Option<&DataStoreEffectTable> {
        match self {
            DataTableReference::Upgrades => { None }
            DataTableReference::Collectables => { None }
            DataTableReference::Pickups => { None }
            DataTableReference::Effects => { Some(&store_tables.effect) }
            DataTableReference::Flags => { Some(&store_tables.flag) }
            DataTableReference::InteractPrompts => { None }
        }
    }

    pub fn get_store_effect_table_mut(self, store_tables: &mut DataStoreTables) -> Option<&mut DataStoreEffectTable> {
        match self {
            DataTableReference::Upgrades => { None }
            DataTableReference::Collectables => { None }
            DataTableReference::Pickups => { None }
            DataTableReference::Effects => { Some(&mut store_tables.effect) }
            DataTableReference::Flags => { Some(&mut store_tables.flag) }
            DataTableReference::InteractPrompts => { None }
        }
    }

    pub fn get_store_string_table(self, store_tables: &DataStoreTables) -> Option<&DataStoreStringTable> {
        match self {
            DataTableReference::Upgrades => { None }
            DataTableReference::Collectables => { None }
            DataTableReference::Pickups => { None }
            DataTableReference::Effects => { None }
            DataTableReference::Flags => { None }
            DataTableReference::InteractPrompts => { Some(&store_tables.interact_prompt) }
        }
    }

    pub fn get_store_string_table_mut(self, store_tables: &mut DataStoreTables) -> Option<&mut DataStoreStringTable> {
        match self {
            DataTableReference::Upgrades => { None }
            DataTableReference::Collectables => { None }
            DataTableReference::Pickups => { None }
            DataTableReference::Effects => { None }
            DataTableReference::Flags => { None }
            DataTableReference::InteractPrompts => { Some(&mut store_tables.interact_prompt) }
        }
    }

    pub fn get_item_name(self, index: usize, store_tables: &DataStoreTables) -> Option<&str> {
        match self {
            DataTableReference::Upgrades => { store_tables.upgrade.items.get(index).map(|item| item.name.as_str()) }
            DataTableReference::Collectables => { store_tables.collectable.items.get(index).map(|item| item.name.as_str()) }
            DataTableReference::Pickups => { store_tables.pickup.items.get(index).map(|item| item.name.as_str()) }
            DataTableReference::Effects => { store_tables.effect.names.get(index).map(|name| name.as_str()) }
            DataTableReference::Flags => { store_tables.flag.names.get(index).map(|name| name.as_str()) }
            DataTableReference::InteractPrompts => { store_tables.interact_prompt.items.get(index).map(|item| item.name.as_str()) }
        }
    }

    pub fn remove_item(self, index: usize, store_tables: &mut DataStoreTables) {
        match self {
            DataTableReference::Upgrades => { store_tables.upgrade.items.remove(index); }
            DataTableReference::Collectables => { store_tables.collectable.items.remove(index); }
            DataTableReference::Pickups => { store_tables.pickup.items.remove(index); }
            DataTableReference::Effects => { store_tables.effect.names.remove(index); }
            DataTableReference::Flags => { store_tables.flag.names.remove(index); }
            DataTableReference::InteractPrompts => { store_tables.interact_prompt.items.remove(index); }
        }
    }

    pub fn is_item_table(self) -> bool {
        match self {
            DataTableReference::Upgrades | DataTableReference::Collectables | DataTableReference::Pickups => { true }
            DataTableReference::Effects | DataTableReference::Flags | DataTableReference::InteractPrompts => { false }
        }
    }

    pub fn is_effect_table(self) -> bool {
        match self {
            DataTableReference::Upgrades | DataTableReference::Collectables | DataTableReference::Pickups => { false }
            DataTableReference::Effects | DataTableReference::Flags => { true }
            DataTableReference::InteractPrompts => { false }
        }
    }

    pub fn is_string_table(self) -> bool {
        match self {
            DataTableReference::InteractPrompts => { true }
            DataTableReference::Upgrades | DataTableReference::Collectables | DataTableReference::Pickups |
            DataTableReference::Effects | DataTableReference::Flags => { false }
        }
    }

    pub fn get_store_item_mut(self, store_tables: &mut DataStoreTables, index: usize) -> Option<&mut DataStoreTableItem> {
        match self {
            DataTableReference::Upgrades => { store_tables.upgrade.items.get_mut(index) }
            DataTableReference::Collectables => { store_tables.collectable.items.get_mut(index) }
            DataTableReference::Pickups => { store_tables.pickup.items.get_mut(index) }
            DataTableReference::Effects | DataTableReference::Flags | DataTableReference::InteractPrompts => { None }
        }
    }

    pub fn get_store_effect_mut(self, store_tables: &mut DataStoreTables, index: usize) -> Option<&mut String> {
        match self {
            DataTableReference::Upgrades => { None }
            DataTableReference::Collectables => { None }
            DataTableReference::Pickups => { None }
            DataTableReference::Effects => { store_tables.effect.names.get_mut(index) }
            DataTableReference::Flags => { store_tables.flag.names.get_mut(index) }
            DataTableReference::InteractPrompts => { None }
        }
    }

    pub fn get_store_string_mut(self, store_tables: &mut DataStoreTables, index: usize) -> Option<&mut DataStoreStringTableItem> {
        match self {
            DataTableReference::Upgrades => { None }
            DataTableReference::Collectables => { None }
            DataTableReference::Pickups => { None }
            DataTableReference::Effects => { None }
            DataTableReference::Flags => { None }
            DataTableReference::InteractPrompts => { store_tables.interact_prompt.items.get_mut(index) }
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            DataTableReference::Upgrades => { "Upgrades" }
            DataTableReference::Collectables => { "Collectables" }
            DataTableReference::Pickups => { "Pickups" }
            DataTableReference::Effects => { "Effects" }
            DataTableReference::Flags => { "Flags" }
            DataTableReference::InteractPrompts => { "Interact Prompts" }
        }
    }

    pub fn id_name(self) -> &'static str {
        match self {
            DataTableReference::Upgrades => { "upgrade_id" }
            DataTableReference::Collectables => { "collectable_id" }
            DataTableReference::Pickups => { "pickup_id" }
            DataTableReference::Effects => { "effect_id" }
            DataTableReference::Flags => { "flag_id" }
            DataTableReference::InteractPrompts => { "prompt_id" }
        }
    }
}

fn fix_global_removed_effect(effect_id: &mut u16, data_table_ref: DataTableReference, index: usize) {
    if data_table_ref != DataTableReference::Effects || *effect_id == u16::MAX { return; }
    if *effect_id == index as u16 { *effect_id = u16::MAX; return; }
    if *effect_id > index as u16 { *effect_id -= 1; }
}

fn fix_room_removed_effect(effect_id: &mut u16, data_table_ref: DataTableReference, index: usize) {
    if data_table_ref != DataTableReference::Effects || *effect_id == u16::MAX { return; }
    if *effect_id == index as u16 { *effect_id = u16::MAX; return; }
    if index < Room::LOCAL_EFFECT_ID_START as usize {
        if *effect_id < Room::LOCAL_EFFECT_ID_START && *effect_id > index as u16 {
            *effect_id -= 1;
        }
    } else if *effect_id > index as u16 {
        *effect_id -= 1;
    }
}

fn fix_removed_flag(flag_id: &mut u16, data_table_ref: DataTableReference, index: usize) {
    if data_table_ref == DataTableReference::Flags {
        if *flag_id > index as u16 && *flag_id != u16::MAX { *flag_id -= 1; }
        else if *flag_id == index as u16 { *flag_id = u16::MAX; }
    }
}

fn fix_removed_upgrade(upgrade_id: &mut u16, data_table_ref: DataTableReference, index: usize) {
    if data_table_ref != DataTableReference::Upgrades || *upgrade_id == u16::MAX { return; }
    if *upgrade_id == index as u16 { *upgrade_id = u16::MAX; return }
    if *upgrade_id > index as u16 { *upgrade_id -= 1; }
}

fn fix_removed_collectable(collectable_id: &mut u16, data_table_ref: DataTableReference, index: usize) {
    if data_table_ref != DataTableReference::Collectables || *collectable_id == u16::MAX { return; }
    if *collectable_id == index as u16 { *collectable_id = u16::MAX; return; }
    if *collectable_id > index as u16 { *collectable_id -= 1; }
}

fn fix_removed_pickup(pickup_id: &mut u16, data_table_ref: DataTableReference, index: usize) {
    if data_table_ref != DataTableReference::Pickups || *pickup_id == u16::MAX { return; }
    if *pickup_id == index as u16 { *pickup_id = u16::MAX; return; }
    if *pickup_id > index as u16 && *pickup_id != u16::MAX { *pickup_id -= 1; }
}

fn fix_removed_interact_prompt(prompt_id: &mut u16, data_table_ref: DataTableReference, index: usize) {
    if data_table_ref != DataTableReference::InteractPrompts || *prompt_id == u16::MAX { return; }
    if *prompt_id == index as u16 { *prompt_id = u16::MAX; return; }
    if *prompt_id > index as u16 && *prompt_id != u16::MAX { *prompt_id -= 1; }
}

pub fn fix_room_after_data_table_item_removed(room: &mut Room, data_table_ref: DataTableReference, index: usize) {
    for cutscene in room.cutscenes.iter_mut() {
        for action in cutscene.actions.iter_mut() {
            match &mut action.action_type {
                RoomCutsceneActionType::ActivateEffect { set_effect_id } => {
                    fix_room_removed_effect(set_effect_id, data_table_ref, index);
                }
                RoomCutsceneActionType::Unknown {..} |
                    RoomCutsceneActionType::SetHudEnabled {..} |
                    RoomCutsceneActionType::SetDarkness {..} |
                    RoomCutsceneActionType::MoveDarkness {..} |
                    RoomCutsceneActionType::ResizeDarkness {..} |
                    RoomCutsceneActionType::SetPlayerState {..} |
                    RoomCutsceneActionType::WaitPlayerAnimationEnd {..} |
                    RoomCutsceneActionType::WaitFrames {..} => {
                        // nothing to fix
                    }
            }
        }
    }
    for trigger in room.triggers.iter_mut() {
        match &mut trigger.trigger_type {
            RoomTriggerType::WallButton {
                interact_prompt_id,
                deny_prompt_id,
                set_effect_id,
                req_effect_id,
                req_flag_id,
                deny_flag_id,
                width: _,
                height: _,
            } => {
                fix_removed_interact_prompt(interact_prompt_id, data_table_ref, index);
                fix_removed_interact_prompt(deny_prompt_id, data_table_ref, index);
                fix_room_removed_effect(set_effect_id, data_table_ref, index);
                fix_room_removed_effect(req_effect_id, data_table_ref, index);
                fix_removed_flag(req_flag_id, data_table_ref, index);
                fix_removed_flag(deny_flag_id, data_table_ref, index);
            }
            RoomTriggerType::DetectorButton {
                set_effect_id,
                req_effect_id,
                req_flag_id,
                deny_flag_id,
                width: _,
                height: _,
            } => {
                fix_room_removed_effect(set_effect_id, data_table_ref, index);
                fix_room_removed_effect(req_effect_id, data_table_ref, index);
                fix_removed_flag(req_flag_id, data_table_ref, index);
                fix_removed_flag(deny_flag_id, data_table_ref, index);
            }
            RoomTriggerType::UnblockTiles {
                on_effect_id,
                width: _,
                height: _,
            } => {
                fix_room_removed_effect(on_effect_id, data_table_ref, index);
            }
            RoomTriggerType::DisableTileAnimation {
                on_effect_id,
                width: _,
                height: _,
            } => {
                fix_room_removed_effect(on_effect_id, data_table_ref, index);
            }
            RoomTriggerType::ChangeTiles {
                on_effect_id,
                map_index: _,
                map_layer: _,
                tile_change_index: _,
            } => {
                fix_room_removed_effect(on_effect_id, data_table_ref, index);
            }
            RoomTriggerType::PlayOneShotAnimation {
                on_effect_id,
                set_effect_id,
                anim_id: _,
                anim_num: _,
                direction: _,
                layer: _,
            } => {
                fix_room_removed_effect(on_effect_id, data_table_ref, index);
                fix_room_removed_effect(set_effect_id, data_table_ref, index);
            }
            RoomTriggerType::StartAnimation {
                on_effect_id,
                anim_id: _,
                anim_num: _,
                direction: _,
                loop_index: _,
                loop_frame: _,
                pause: _,
                layer: _,
            } => {
                fix_room_removed_effect(on_effect_id, data_table_ref, index);
            }
            RoomTriggerType::UpdateAnimation {
                on_effect_id,
                anim_num: _,
                direction: _,
                loop_index: _,
                loop_frame: _,
                pause: _,
                hide: _,
                layer: _,
            } => {
                fix_room_removed_effect(on_effect_id, data_table_ref, index);
            }
            RoomTriggerType::CancelAnimation {
                on_effect_id,
                anim_num: _,
            } => {
                fix_room_removed_effect(on_effect_id, data_table_ref, index);
            }
            RoomTriggerType::PlayCutscene {
                on_effect_id,
                req_flag_id,
                deny_flag_id,
                cutscene_index: _,
            } => {
                fix_room_removed_effect(on_effect_id, data_table_ref, index);
                fix_removed_flag(req_flag_id, data_table_ref, index);
                fix_removed_flag(deny_flag_id, data_table_ref, index);
            }
            RoomTriggerType::PlaySfx {
                on_effect_id,
                sfx_id: _,
                sound_id: _,
                volume: _,
                pitch_shift: _,
                play_loop: _,
            } => {
                fix_room_removed_effect(on_effect_id, data_table_ref, index);
            }
            RoomTriggerType::StopSfx {
                on_effect_id,
                sound_id: _,
            } => {
                fix_room_removed_effect(on_effect_id, data_table_ref, index);
            }
            RoomTriggerType::PlayMod {
                on_effect_id,
                mod_data_id: _,
                volume: _,
                play_loop: _,
                suspend_on_pause: _,
            } => {
                fix_room_removed_effect(on_effect_id, data_table_ref, index);
            }
            RoomTriggerType::UpdateMod {
                on_effect_id,
                volume: _,
                pause: _,
                play_loop: _,
                suspend_on_pause: _,
            } => {
                fix_room_removed_effect(on_effect_id, data_table_ref, index);
            }
            RoomTriggerType::StopMod {
                on_effect_id,
            } => {
                fix_room_removed_effect(on_effect_id, data_table_ref, index);
            }
            RoomTriggerType::GetUpgrade {
                get_upgrade_id,
                set_effect_id,
                req_effect_id,
                req_flag_id,
                deny_flag_id,
            } => {
                fix_removed_upgrade(get_upgrade_id, data_table_ref, index);
                fix_room_removed_effect(set_effect_id, data_table_ref, index);
                fix_room_removed_effect(req_effect_id, data_table_ref, index);
                fix_removed_flag(req_flag_id, data_table_ref, index);
                fix_removed_flag(deny_flag_id, data_table_ref, index);
            }
            RoomTriggerType::GetCollectable {
                get_collectable_id,
                interact_prompt_id,
                set_effect_id,
                req_effect_id,
                req_flag_id,
                deny_flag_id,
            } => {
                fix_removed_collectable(get_collectable_id, data_table_ref, index);
                fix_removed_interact_prompt(interact_prompt_id, data_table_ref, index);
                fix_room_removed_effect(set_effect_id, data_table_ref, index);
                fix_room_removed_effect(req_effect_id, data_table_ref, index);
                fix_removed_flag(req_flag_id, data_table_ref, index);
                fix_removed_flag(deny_flag_id, data_table_ref, index);
            }
            RoomTriggerType::GetPickup {
                get_pickup_id,
                set_effect_id,
                req_effect_id,
                req_flag_id,
                deny_flag_id,
                respawn_delay: _,
                value: _,
            } => {
                fix_removed_pickup(get_pickup_id, data_table_ref, index);
                fix_room_removed_effect(set_effect_id, data_table_ref, index);
                fix_room_removed_effect(req_effect_id, data_table_ref, index);
                fix_removed_flag(req_flag_id, data_table_ref, index);
                fix_removed_flag(deny_flag_id, data_table_ref, index);
            }
            RoomTriggerType::Door {
                req_flag_id,
                deny_flag_id,
                dest_room_id: _,
                dest_trigger_id: _,
            } => {
                fix_removed_flag(req_flag_id, data_table_ref, index);
                fix_removed_flag(deny_flag_id, data_table_ref, index);
            }
            RoomTriggerType::EnemySpawn {
                on_effect_id,
                effect_id_on_death,
                req_flag_id,
                deny_flag_id,
                enemy_id: _,
                enemy_num: _,
                direction: _,
            } => {
                fix_room_removed_effect(on_effect_id, data_table_ref, index);
                fix_room_removed_effect(effect_id_on_death, data_table_ref, index);
                fix_removed_flag(req_flag_id, data_table_ref, index);
                fix_removed_flag(deny_flag_id, data_table_ref, index);
            }
            RoomTriggerType::SetEnemyState {
                on_effect_id,
                enemy_num: _,
                direction: _,
                state: _,
            } => {
                fix_room_removed_effect(on_effect_id, data_table_ref, index);
            }
            RoomTriggerType::RemoveEnemy {
                on_effect_id,
                enemy_num: _,
            } => {
                fix_room_removed_effect(on_effect_id, data_table_ref, index);
            }
            RoomTriggerType::DelayEffect {
                set_effect_id,
                on_effect_id,
                delay_frames: _,
            } => {
                fix_room_removed_effect(set_effect_id, data_table_ref, index);
                fix_room_removed_effect(on_effect_id, data_table_ref, index);
            }
            RoomTriggerType::SetEffect {
                set_effect_id,
                on_effect_id,
                req_flag_id,
                deny_flag_id,
                req_upgrade_id,
                req_collectable_id,
            } => {
                fix_room_removed_effect(set_effect_id, data_table_ref, index);
                fix_room_removed_effect(on_effect_id, data_table_ref, index);
                fix_removed_flag(req_flag_id, data_table_ref, index);
                fix_removed_flag(deny_flag_id, data_table_ref, index);
                fix_removed_upgrade(req_upgrade_id, data_table_ref, index);
                fix_removed_collectable(req_collectable_id, data_table_ref, index);
            }
            RoomTriggerType::SetFlag {
                set_flag_id,
                on_effect_id,
            } => {
                fix_removed_flag(set_flag_id, data_table_ref, index);
                fix_room_removed_effect(on_effect_id, data_table_ref, index);
            }
            RoomTriggerType::SaveGame {
                on_effect_id,
            } => {
                fix_room_removed_effect(on_effect_id, data_table_ref, index);
            }
            RoomTriggerType::PlayerSpawn {
                direction: _,
            } => {
            }
            RoomTriggerType::Unknown {..} => {
            }
        }
    }
}

pub fn fix_after_data_table_item_removed(
    _wc: &mut WindowContext,
    store: &mut DataStore,
    _editors: &mut EditorStore,
    data_table_ref: DataTableReference,
    index: usize,
) {
    fix_global_removed_effect(&mut store.game_info.load_room_effect_id, data_table_ref, index);
    for mod_event_effect_id in store.game_info.mod_event_effect_ids.iter_mut() {
        fix_global_removed_effect(mod_event_effect_id, data_table_ref, index);
    }

    for room in store.assets.rooms.iter_mut() {
        fix_room_after_data_table_item_removed(room, data_table_ref, index);
    }
}

pub struct DataTableItemEditor {
    sorted_upgrades_table_indices: Vec<usize>,
    sorted_collectables_table_indices: Vec<usize>,
    sorted_pickups_table_indices: Vec<usize>,
    sorted_effects_table_indices: Vec<usize>,
    sorted_flags_table_indices: Vec<usize>,
    sorted_prompts_table_indices: Vec<usize>,
}

impl DataTableItemEditor {
    pub fn new() -> Self {
        DataTableItemEditor {
            sorted_upgrades_table_indices: Vec::new(),
            sorted_collectables_table_indices: Vec::new(),
            sorted_pickups_table_indices: Vec::new(),
            sorted_effects_table_indices: Vec::new(),
            sorted_flags_table_indices: Vec::new(),
            sorted_prompts_table_indices: Vec::new(),
        }
    }

    fn sort_item_table(indices: &mut Vec<usize>, items: &[DataStoreTableItem]) {
        indices.splice(.., 0..items.len());
        indices.sort_by_key(|&index| &items[index].name);
    }

    fn sort_effect_table(indices: &mut Vec<usize>, names: &[String]) {
        indices.splice(.., 0..names.len());
        indices.sort_by_key(|&index| &names[index]);
    }

    fn sort_string_table(indices: &mut Vec<usize>, items: &[DataStoreStringTableItem]) {
        indices.splice(.., 0..items.len());
        indices.sort_by_key(|&index| &items[index].name);
    }

    pub fn sort_indices(&mut self, tables: &DataStoreTables) {
        Self::sort_item_table(&mut self.sorted_upgrades_table_indices, &tables.upgrade.items);
        Self::sort_item_table(&mut self.sorted_collectables_table_indices, &tables.collectable.items);
        Self::sort_item_table(&mut self.sorted_pickups_table_indices, &tables.pickup.items);
        Self::sort_effect_table(&mut self.sorted_effects_table_indices, &tables.effect.names);
        Self::sort_effect_table(&mut self.sorted_flags_table_indices, &tables.flag.names);
        Self::sort_string_table(&mut self.sorted_prompts_table_indices, &tables.interact_prompt.items);
    }

    pub fn get_sorted_table_indices(&self, table: DataTableReference) -> &[usize] {
        match table {
            DataTableReference::Upgrades => { &self.sorted_upgrades_table_indices }
            DataTableReference::Collectables => { &self.sorted_collectables_table_indices }
            DataTableReference::Pickups => { &self.sorted_pickups_table_indices }
            DataTableReference::Effects => { &self.sorted_effects_table_indices }
            DataTableReference::Flags => { &self.sorted_flags_table_indices }
            DataTableReference::InteractPrompts => { &self.sorted_prompts_table_indices }
        }
    }

    fn show_table_item_id_editor(
        &self,
        ui: &mut egui::Ui,
        combo_id: &str,
        item_id: &mut u16,
        table_ref: DataTableReference,
        item_table: &DataStoreItemTable,
    ) {
        let mut show_other = false;
        let item_name = item_table.items.get(*item_id as usize).map(|item| item.name.as_str()).unwrap_or_else(|| {
            if *item_id == u16::MAX {
                "(none)"
            } else {
                show_other = true;
                "other..."
            }
        });
        egui::ComboBox::from_id_salt(combo_id)
            .selected_text(item_name)
            .show_ui(ui, |ui| {
                ui.selectable_value(item_id, u16::MAX, "(none)");
                for &index in self.get_sorted_table_indices(table_ref) {
                    if let Some(item) = item_table.items.get(index) {
                        ui.selectable_value(item_id, index as u16, &item.name);
                    }
                }
                ui.selectable_value(item_id, item_table.items.len() as u16, "other...");
            });

        if show_other || (*item_id != u16::MAX && *item_id as usize >= item_table.items.len()) {
            ui.end_row();
            ui.label("   other:");
            ui.add(egui::DragValue::new(item_id).speed(1.0).range(0..=u16::MAX));
        }
    }

    fn show_table_effect_id_editor(
        &self,
        ui: &mut egui::Ui,
        combo_id: &str,
        effect_id: &mut u16,
        table_ref: DataTableReference,
        effect_table: &DataStoreEffectTable,
    ) {
        let mut show_other = false;
        let cur_name = effect_table.names.get(*effect_id as usize).map(|name| name.as_str()).unwrap_or_else(|| {
            if *effect_id == u16::MAX {
                "(none)"
            } else {
                show_other = true;
                "other..."
            }
        });
        egui::ComboBox::from_id_salt(combo_id)
            .selected_text(cur_name)
            .show_ui(ui, |ui| {
                ui.selectable_value(effect_id, u16::MAX, "(none)");
                for &index in self.get_sorted_table_indices(table_ref) {
                    if let Some(name) = effect_table.names.get(index) {
                        ui.selectable_value(effect_id, index as u16, name);
                    }
                }
                ui.selectable_value(effect_id, effect_table.names.len() as u16, "other...");
            });

        if show_other || (*effect_id != u16::MAX && *effect_id as usize >= effect_table.names.len()) {
            ui.end_row();
            ui.label("   other:");
            ui.add(egui::DragValue::new(effect_id).speed(1.0).range(0..=u16::MAX));
        }
    }

    fn show_string_table_id_editor(
        &self,
        ui: &mut egui::Ui,
        combo_id: &str,
        item_id: &mut u16,
        table_ref: DataTableReference,
        string_table: &DataStoreStringTable,
    ) {
        let mut show_other = false;
        let item_name = string_table.items.get(*item_id as usize).map(|item| item.name.as_str()).unwrap_or_else(|| {
            if *item_id == u16::MAX {
                "(none)"
            } else {
                show_other = true;
                "other..."
            }
        });
        egui::ComboBox::from_id_salt(combo_id)
            .selected_text(item_name)
            .show_ui(ui, |ui| {
                ui.selectable_value(item_id, u16::MAX, "(none)");
                for &index in self.get_sorted_table_indices(table_ref) {
                    if let Some(item) = string_table.items.get(index) {
                        ui.selectable_value(item_id, index as u16, &item.name);
                    }
                }
                ui.selectable_value(item_id, string_table.items.len() as u16, "other...");
            });

        if show_other || (*item_id != u16::MAX && *item_id as usize >= string_table.items.len()) {
            ui.end_row();
            ui.label("   other:");
            ui.add(egui::DragValue::new(item_id).speed(1.0).range(0..=u16::MAX));
        }
    }

    pub fn show_upgrade_id_editor(
        &self,
        ui: &mut egui::Ui,
        combo_id: &str,
        upgrade_id: &mut u16,
        tables: &DataStoreTables,
    ) {
        self.show_table_item_id_editor(
            ui,
            combo_id,
            upgrade_id,
            DataTableReference::Upgrades,
            &tables.upgrade,
        );
    }

    pub fn show_collectable_id_editor(
        &self,
        ui: &mut egui::Ui,
        combo_id: &str,
        collectable_id: &mut u16,
        tables: &DataStoreTables,
    ) {
        self.show_table_item_id_editor(
            ui,
            combo_id,
            collectable_id,
            DataTableReference::Collectables,
            &tables.collectable,
        );
    }

    pub fn show_pickup_id_editor(
        &self,
        ui: &mut egui::Ui,
        combo_id: &str,
        pickup_id: &mut u16,
        tables: &DataStoreTables,
    ) {
        self.show_table_item_id_editor(
            ui,
            combo_id,
            pickup_id,
            DataTableReference::Pickups,
            &tables.pickup,
        );
    }

    pub fn show_effect_id_editor(
        &self,
        ui: &mut egui::Ui,
        combo_id: &str,
        effect_id: &mut u16,
        tables: &DataStoreTables,
    ) {
        self.show_table_effect_id_editor(
            ui,
            combo_id,
            effect_id,
            DataTableReference::Effects,
            &tables.effect,
        );
    }

    pub fn show_flag_id_editor(
        &self,
        ui: &mut egui::Ui,
        combo_id: &str,
        flag_id: &mut u16,
        tables: &DataStoreTables,
    ) {
        self.show_table_effect_id_editor(ui, combo_id, flag_id, DataTableReference::Flags, &tables.flag);
    }

    pub fn show_prompt_id_editor(
        &self,
        ui: &mut egui::Ui,
        combo_id: &str,
        prompt_id: &mut u16,
        tables: &DataStoreTables,
    ) {
        self.show_string_table_id_editor(
            ui,
            combo_id,
            prompt_id,
            DataTableReference::InteractPrompts,
            &tables.interact_prompt,
        );
    }
}
