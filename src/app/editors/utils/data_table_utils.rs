use crate::data_store::{
    DataStore,
    DataStoreTables,
    DataStoreItemTable,
    DataStoreStringTable,
    DataStoreEffectTable,
    DataStoreTableItem,
    DataStoreStringTableItem,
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
}

fn fix_removed_effect(effect_id: &mut u16, data_table_ref: DataTableReference, index: usize) {
    if data_table_ref == DataTableReference::Effects {
        if *effect_id > index as u16 && *effect_id != u16::MAX { *effect_id -= 1; }
        else if *effect_id == index as u16 { *effect_id = u16::MAX; }
    }
}

fn fix_removed_flag(flag_id: &mut u16, data_table_ref: DataTableReference, index: usize) {
    if data_table_ref == DataTableReference::Flags {
        if *flag_id > index as u16 && *flag_id != u16::MAX { *flag_id -= 1; }
        else if *flag_id == index as u16 { *flag_id = u16::MAX; }
    }
}

fn fix_removed_upgrade(upgrade_id: &mut u16, data_table_ref: DataTableReference, index: usize) {
    if data_table_ref == DataTableReference::Upgrades {
        if *upgrade_id > index as u16 && *upgrade_id != u16::MAX { *upgrade_id -= 1; }
        else if *upgrade_id == index as u16 { *upgrade_id = u16::MAX; }
    }
}

fn fix_removed_collectable(collectable_id: &mut u16, data_table_ref: DataTableReference, index: usize) {
    if data_table_ref == DataTableReference::Collectables {
        if *collectable_id > index as u16 && *collectable_id != u16::MAX { *collectable_id -= 1; }
        else if *collectable_id == index as u16 { *collectable_id = u16::MAX; }
    }
}

fn fix_removed_pickup(pickup_id: &mut u16, data_table_ref: DataTableReference, index: usize) {
    if data_table_ref == DataTableReference::Pickups {
        if *pickup_id > index as u16 && *pickup_id != u16::MAX { *pickup_id -= 1; }
        else if *pickup_id == index as u16 { *pickup_id = u16::MAX; }
    }
}

fn fix_removed_interact_prompt(prompt_id: &mut u16, data_table_ref: DataTableReference, index: usize) {
    if data_table_ref == DataTableReference::InteractPrompts {
        if *prompt_id > index as u16 && *prompt_id != u16::MAX { *prompt_id -= 1; }
        else if *prompt_id == index as u16 { *prompt_id = u16::MAX; }
    }
}

pub fn fix_after_data_table_item_removed(
    _wc: &mut WindowContext,
    store: &mut DataStore,
    _editors: &mut EditorStore,
    data_table_ref: DataTableReference,
    index: usize
) {
    for room in store.assets.rooms.iter_mut() {
        for cutscene in room.cutscenes.iter_mut() {
            for action in cutscene.actions.iter_mut() {
                match &mut action.action_type {
                    RoomCutsceneActionType::ActivateEffect { set_effect_id } => {
                        fix_removed_effect(set_effect_id, data_table_ref, index);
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
                    fix_removed_effect(set_effect_id, data_table_ref, index);
                    fix_removed_effect(req_effect_id, data_table_ref, index);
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
                    fix_removed_effect(set_effect_id, data_table_ref, index);
                    fix_removed_effect(req_effect_id, data_table_ref, index);
                    fix_removed_flag(req_flag_id, data_table_ref, index);
                    fix_removed_flag(deny_flag_id, data_table_ref, index);
                }
                RoomTriggerType::UnblockTiles {
                    on_effect_id,
                    width: _,
                    height: _,
                } => {
                    fix_removed_effect(on_effect_id, data_table_ref, index);
                }
                RoomTriggerType::DisableAnimation {
                    on_effect_id,
                    width: _,
                    height: _,
                } => {
                    fix_removed_effect(on_effect_id, data_table_ref, index);
                }
                RoomTriggerType::ChangeTiles {
                    on_effect_id,
                    map_index: _,
                    map_layer: _,
                    tile_change_index: _,
                } => {
                    fix_removed_effect(on_effect_id, data_table_ref, index);
                }
                RoomTriggerType::RemoveEnemy {
                    on_effect_id,
                    enemy_num: _,
                } => {
                    fix_removed_effect(on_effect_id, data_table_ref, index);
                }
                RoomTriggerType::PlayAnimation {
                    on_effect_id,
                    set_effect_id,
                    anim_id: _,
                    anim_num: _,
                    direction: _,
                    layer: _,
                } => {
                    fix_removed_effect(on_effect_id, data_table_ref, index);
                    fix_removed_effect(set_effect_id, data_table_ref, index);
                }
                RoomTriggerType::StopAnimation {
                    on_effect_id,
                    anim_num: _,
                } => {
                    fix_removed_effect(on_effect_id, data_table_ref, index);
                }
                RoomTriggerType::PlayCutscene {
                    on_effect_id,
                    req_flag_id,
                    deny_flag_id,
                    cutscene_index: _,
                } => {
                    fix_removed_effect(on_effect_id, data_table_ref, index);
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
                    fix_removed_effect(on_effect_id, data_table_ref, index);
                }
                RoomTriggerType::StopSfx {
                    on_effect_id,
                    sound_id: _,
                } => {
                    fix_removed_effect(on_effect_id, data_table_ref, index);
                }
                RoomTriggerType::GetUpgrade {
                    get_upgrade_id,
                    set_effect_id,
                    req_effect_id,
                    req_flag_id,
                    deny_flag_id,
                } => {
                    fix_removed_upgrade(get_upgrade_id, data_table_ref, index);
                    fix_removed_effect(set_effect_id, data_table_ref, index);
                    fix_removed_effect(req_effect_id, data_table_ref, index);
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
                    fix_removed_effect(set_effect_id, data_table_ref, index);
                    fix_removed_effect(req_effect_id, data_table_ref, index);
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
                    fix_removed_effect(set_effect_id, data_table_ref, index);
                    fix_removed_effect(req_effect_id, data_table_ref, index);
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
                    req_flag_id,
                    deny_flag_id,
                    enemy_id: _,
                    enemy_num: _,
                    direction: _,
                } => {
                    fix_removed_effect(on_effect_id, data_table_ref, index);
                    fix_removed_flag(req_flag_id, data_table_ref, index);
                    fix_removed_flag(deny_flag_id, data_table_ref, index);
                }
                RoomTriggerType::OnLoadRoom {
                    set_effect_id,
                    req_flag_id,
                    deny_flag_id,
                } => {
                    fix_removed_effect(set_effect_id, data_table_ref, index);
                    fix_removed_flag(req_flag_id, data_table_ref, index);
                    fix_removed_flag(deny_flag_id, data_table_ref, index);
                }
                RoomTriggerType::SetEffect {
                    set_effect_id,
                    on_effect_id,
                    req_flag_id,
                    deny_flag_id,
                    req_upgrade_id,
                    req_collectable_id,
                } => {
                    fix_removed_effect(set_effect_id, data_table_ref, index);
                    fix_removed_effect(on_effect_id, data_table_ref, index);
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
                    fix_removed_effect(on_effect_id, data_table_ref, index);
                }
                RoomTriggerType::SaveGame {
                    on_effect_id,
                } => {
                    fix_removed_effect(on_effect_id, data_table_ref, index);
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
}
