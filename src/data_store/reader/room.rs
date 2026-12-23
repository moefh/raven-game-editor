use std::io::Result;
use std::collections::HashMap;
use std::sync::LazyLock;

use super::{
    error,
    Value,
    ValueDef,
    ValueDefStruct,
    ValueStruct,
    ProjectData,
    ProjectDataReader,
};
use super::super::{
    DataAsset,
    DataAssetId,
    DataAssetType,
    Room,
    RoomMap,
    RoomTrigger,
    RoomCutscene,
    RoomParallax,
    RoomTriggerType,
    RoomTriggerTypeIdent,
    RoomTriggerMapLayer,
    RoomTriggerAnimationLayer,
    RoomEntityDirection,
    RoomCutsceneAction,
    RoomCutsceneActionType,
    RoomCutsceneActionTypeIdent,
};

pub fn get_asset_def() -> ValueDefStruct {
    ValueDefStruct::new(vec![
        (String::from("num_maps"), ValueDef::U16),
        (String::from("num_triggers"), ValueDef::U16),
        (String::from("num_cutscenes"), ValueDef::U16),
        (String::from("maps"), ValueDef::ArrayRef),      // ROOM_MAP_INFO
        (String::from("triggers"), ValueDef::ArrayRef),  // ROOM_TRIGGER_INFO
        (String::from("cutscenes"), ValueDef::ArrayRef), // ROOM_CUTSCENE
        (String::from("parallax"), ValueDef::Struct(ValueDefStruct::new(vec![
            (String::from("tileset_id"), ValueDef::AssetRef),
            (String::from("width"), ValueDef::U16),
            (String::from("height"), ValueDef::U16),
            (String::from("tiles"), ValueDef::ArrayRef),
        ]))),
    ])
}

pub fn get_global_struct_defs() -> Vec<(String, ValueDefStruct)> {
    vec![
        (String::from("ROOM_MAP_INFO"), ValueDefStruct::new(vec![
            (String::from("x"), ValueDef::U16),
            (String::from("y"), ValueDef::U16),
            (String::from("map"), ValueDef::AssetRef),
        ])),
        (String::from("ROOM_TRIGGER_INFO"), ValueDefStruct::new(vec![
            (String::from("type"), ValueDef::Identifier),
            (String::from("trigger_id"), ValueDef::U16),
            (String::from("x"), ValueDef::I16),
            (String::from("y"), ValueDef::I16),
            (String::from("trigger"), ValueDef::Custom(custom_read_room_trigger_info)),    // ValueStruct
        ])),
        (String::from("ROOM_CUTSCENE"), ValueDefStruct::new(vec![
            (String::from("num_actions"), ValueDef::U16),
            (String::from("actions"), ValueDef::ArrayRef), // ROOM_CUTSCENE_ACTION
        ])),
        (String::from("ROOM_CUTSCENE_ACTION"), ValueDefStruct::new(vec![
            (String::from("type"), ValueDef::Identifier),
            (String::from("action"), ValueDef::Custom(custom_read_room_cutscene_action)),  // ValueStruct
        ])),
    ]
}

// structs inside the room trigger data union
static TRIGGER_VALUE_TYPES: LazyLock<HashMap<String,ValueDefStruct>> = LazyLock::new(|| {
    HashMap::from([
        (String::from("any"), ValueDefStruct::new(vec![
            (String::from("data0"), ValueDef::U16),
            (String::from("data1"), ValueDef::U16),
            (String::from("data2"), ValueDef::U16),
            (String::from("data3"), ValueDef::U16),
            (String::from("data4"), ValueDef::U16),
            (String::from("data5"), ValueDef::U16),
            (String::from("data6"), ValueDef::U16),
            (String::from("data7"), ValueDef::U16),
        ])),

        (String::from("door"), ValueDefStruct::new(vec![
            (String::from("dest_room"), ValueDef::AssetRef),
            (String::from("dest_trigger_id"), ValueDef::U16),
            (String::from("req_flag_id"), ValueDef::U16),
            (String::from("deny_flag_id"), ValueDef::U16),
        ])),

        (String::from("player_spawn"), ValueDefStruct::new(vec![
            (String::from("direction"), ValueDef::U8),
        ])),

        (String::from("enemy_spawn"), ValueDefStruct::new(vec![
            (String::from("enemy_num"), ValueDef::U16),
            (String::from("enemy"), ValueDef::AssetRef),
            (String::from("direction"), ValueDef::U8),
            (String::from("effect_id_on_death"), ValueDef::U16),
            (String::from("on_effect_id"), ValueDef::U16),
            (String::from("req_flag_id"), ValueDef::U16),
            (String::from("deny_flag_id"), ValueDef::U16),
        ])),

        (String::from("set_enemy_state"), ValueDefStruct::new(vec![
            (String::from("enemy_num"), ValueDef::U16),
            (String::from("direction"), ValueDef::U8),
            (String::from("state"), ValueDef::U8),
            (String::from("on_effect_id"), ValueDef::U16),
        ])),

        (String::from("remove_enemy"), ValueDefStruct::new(vec![
            (String::from("enemy_num"), ValueDef::U16),
            (String::from("on_effect_id"), ValueDef::U16),
        ])),

        (String::from("wall_button"), ValueDefStruct::new(vec![
            (String::from("width"), ValueDef::U16),
            (String::from("height"), ValueDef::U16),
            (String::from("interact_prompt_id"), ValueDef::U16),
            (String::from("deny_prompt_id"), ValueDef::U16),
            (String::from("set_effect_id"), ValueDef::U16),
            (String::from("req_effect_id"), ValueDef::U16),
            (String::from("req_flag_id"), ValueDef::U16),
            (String::from("deny_flag_id"), ValueDef::U16),
        ])),

        (String::from("detector_button"), ValueDefStruct::new(vec![
            (String::from("width"), ValueDef::U16),
            (String::from("height"), ValueDef::U16),
            (String::from("set_effect_id"), ValueDef::U16),
            (String::from("req_effect_id"), ValueDef::U16),
            (String::from("req_flag_id"), ValueDef::U16),
            (String::from("deny_flag_id"), ValueDef::U16),
        ])),

        (String::from("unblock_tiles"), ValueDefStruct::new(vec![
            (String::from("width"), ValueDef::U16),
            (String::from("height"), ValueDef::U16),
            (String::from("on_effect_id"), ValueDef::U16),
        ])),

        (String::from("disable_tile_animation"), ValueDefStruct::new(vec![
            (String::from("width"), ValueDef::U16),
            (String::from("height"), ValueDef::U16),
            (String::from("on_effect_id"), ValueDef::U16),
        ])),

        (String::from("change_tiles"), ValueDefStruct::new(vec![
            (String::from("map_index"), ValueDef::U16),
            (String::from("tile_change_index"), ValueDef::U16),
            (String::from("map_layer"), ValueDef::U8),
            (String::from("on_effect_id"), ValueDef::U16),
        ])),

        (String::from("play_one_shot_animation"), ValueDefStruct::new(vec![
            (String::from("animation"), ValueDef::AssetRef),
            (String::from("anim_num"), ValueDef::U16),
            (String::from("direction"), ValueDef::U8),
            (String::from("layer"), ValueDef::U8),
            (String::from("on_effect_id"), ValueDef::U16),
            (String::from("set_effect_id"), ValueDef::U16),
        ])),

        (String::from("start_animation"), ValueDefStruct::new(vec![
            (String::from("animation"), ValueDef::AssetRef),
            (String::from("anim_num"), ValueDef::U16),
            (String::from("direction"), ValueDef::U8),
            (String::from("layer"), ValueDef::U8),
            (String::from("loop_index"), ValueDef::U8),
            (String::from("loop_frame"), ValueDef::U8),
            (String::from("pause"), ValueDef::U8),
            (String::from("on_effect_id"), ValueDef::U16),
        ])),

        (String::from("update_animation"), ValueDefStruct::new(vec![
            (String::from("anim_num"), ValueDef::U16),
            (String::from("direction"), ValueDef::U8),
            (String::from("layer"), ValueDef::U8),
            (String::from("loop_index"), ValueDef::U8),
            (String::from("loop_frame"), ValueDef::U8),
            (String::from("pause"), ValueDef::U8),
            (String::from("hide"), ValueDef::U8),
            (String::from("on_effect_id"), ValueDef::U16),
        ])),

        (String::from("cancel_animation"), ValueDefStruct::new(vec![
            (String::from("anim_num"), ValueDef::U16),
            (String::from("on_effect_id"), ValueDef::U16),
        ])),

        (String::from("play_cutscene"), ValueDefStruct::new(vec![
            (String::from("cutscene_index"), ValueDef::U16),
            (String::from("on_effect_id"), ValueDef::U16),
            (String::from("req_flag_id"), ValueDef::U16),
            (String::from("deny_flag_id"), ValueDef::U16),
        ])),

        (String::from("play_sfx"), ValueDefStruct::new(vec![
            (String::from("sfx"), ValueDef::AssetRef),
            (String::from("sound_id"), ValueDef::U16),
            (String::from("volume"), ValueDef::U16),
            (String::from("pitch_shift"), ValueDef::U16),
            (String::from("play_loop"), ValueDef::U8),
            (String::from("on_effect_id"), ValueDef::U16),
        ])),

        (String::from("stop_sfx"), ValueDefStruct::new(vec![
            (String::from("sound_id"), ValueDef::U16),
            (String::from("on_effect_id"), ValueDef::U16),
        ])),

        (String::from("play_mod"), ValueDefStruct::new(vec![
            (String::from("mod"), ValueDef::AssetRef),
            (String::from("volume"), ValueDef::U16),
            (String::from("loop"), ValueDef::U8),
            (String::from("suspend_on_pause"), ValueDef::U8),
            (String::from("on_effect_id"), ValueDef::U16),
        ])),

        (String::from("update_mod"), ValueDefStruct::new(vec![
            (String::from("volume"), ValueDef::U16),
            (String::from("pause"), ValueDef::U8),
            (String::from("loop"), ValueDef::U8),
            (String::from("suspend_on_pause"), ValueDef::U8),
            (String::from("on_effect_id"), ValueDef::U16),
        ])),

        (String::from("stop_mod"), ValueDefStruct::new(vec![
            (String::from("on_effect_id"), ValueDef::U16),
        ])),

        (String::from("get_upgrade"), ValueDefStruct::new(vec![
            (String::from("get_upgrade_id"), ValueDef::U16),
            (String::from("set_effect_id"), ValueDef::U16),
            (String::from("req_effect_id"), ValueDef::U16),
            (String::from("req_flag_id"), ValueDef::U16),
            (String::from("deny_flag_id"), ValueDef::U16),
        ])),

        (String::from("get_collectable"), ValueDefStruct::new(vec![
            (String::from("get_collectable_id"), ValueDef::U16),
            (String::from("interact_prompt_id"), ValueDef::U16),
            (String::from("set_effect_id"), ValueDef::U16),
            (String::from("req_effect_id"), ValueDef::U16),
            (String::from("req_flag_id"), ValueDef::U16),
            (String::from("deny_flag_id"), ValueDef::U16),
        ])),

        (String::from("get_pickup"), ValueDefStruct::new(vec![
            (String::from("get_pickup_id"), ValueDef::U16),
            (String::from("respawn_delay"), ValueDef::U16),
            (String::from("value"), ValueDef::U16),
            (String::from("set_effect_id"), ValueDef::U16),
            (String::from("req_effect_id"), ValueDef::U16),
            (String::from("req_flag_id"), ValueDef::U16),
            (String::from("deny_flag_id"), ValueDef::U16),
        ])),

        (String::from("delay_effect"), ValueDefStruct::new(vec![
            (String::from("set_effect_id"), ValueDef::U16),
            (String::from("delay_frames"), ValueDef::U16),
            (String::from("on_effect_id"), ValueDef::U16),
        ])),

        (String::from("set_effect"), ValueDefStruct::new(vec![
            (String::from("set_effect_id"), ValueDef::U16),
            (String::from("on_effect_id"), ValueDef::U16),
            (String::from("req_flag_id"), ValueDef::U16),
            (String::from("deny_flag_id"), ValueDef::U16),
            (String::from("req_upgrade_id"), ValueDef::U16),
            (String::from("req_collectable_id"), ValueDef::U16),
        ])),

        (String::from("set_flag"), ValueDefStruct::new(vec![
            (String::from("set_flag_id"), ValueDef::U16),
            (String::from("on_effect_id"), ValueDef::U16),
        ])),

        (String::from("save_game"), ValueDefStruct::new(vec![
            (String::from("on_effect_id"), ValueDef::U16),
        ])),
    ])
});

// structs inside the room cutscene action data union
static CUTSCENE_ACTION_VALUE_TYPES: LazyLock<HashMap<String,ValueDefStruct>> = LazyLock::new(|| {
    HashMap::from([
        (String::from("any"), ValueDefStruct::new(vec![
            (String::from("data0"), ValueDef::U16),
            (String::from("data1"), ValueDef::U16),
            (String::from("data2"), ValueDef::U16),
            (String::from("data3"), ValueDef::U16),
            (String::from("data4"), ValueDef::U16),
            (String::from("data5"), ValueDef::U16),
        ])),
        (String::from("wait_frames"), ValueDefStruct::new(vec![
            (String::from("num_frames"), ValueDef::U16),
        ])),
        (String::from("wait_player_anim_end"), ValueDefStruct::new(vec![
        ])),
        (String::from("set_darkness"), ValueDefStruct::new(vec![
            (String::from("enemy_num"), ValueDef::U16),
            (String::from("radius"), ValueDef::U16),
            (String::from("fall_off"), ValueDef::U8),
            (String::from("off_x"), ValueDef::I8),
            (String::from("off_y"), ValueDef::I8),
        ])),
        (String::from("move_darkness"), ValueDefStruct::new(vec![
            (String::from("off_x"), ValueDef::I8),
            (String::from("off_y"), ValueDef::I8),
            (String::from("speed"), ValueDef::U16),
        ])),
        (String::from("resize_darkness"), ValueDefStruct::new(vec![
            (String::from("radius"), ValueDef::U16),
            (String::from("speed"), ValueDef::U16),
        ])),
        (String::from("set_player_state"), ValueDefStruct::new(vec![
            (String::from("state"), ValueDef::U8),
            (String::from("stop_movement"), ValueDef::U8),
        ])),
        (String::from("activate_effect"), ValueDefStruct::new(vec![
            (String::from("set_effect_id"), ValueDef::U16),
        ])),
        (String::from("set_hud_enabled"), ValueDefStruct::new(vec![
            (String::from("enabled"), ValueDef::U8),
        ])),
    ])
});

pub fn read_custom_global_struct(reader: &mut ProjectDataReader, struct_tag: &str) -> Result<bool> {
    if struct_tag == "ROOM_SCRIPT" {   // read room script table
        reader.expect_punct('*')?;
        reader.expect_any_ident("room script table identifier")?;
        reader.expect_punct('[')?;
        reader.expect_punct(']')?;
        reader.expect_punct('=')?;
        reader.expect_punct('{')?;
        while let Some(t) = reader.read_loop()? {
            if let Some(ident) = t.get_ident() {
                if ident != "NULL" {
                    return error(format!("expected 'NULL' or '&', found '{}'", ident), t.pos);
                }
                // room has no script; do nothing
                continue;
            }
            if ! t.is_punct('&') {
                return error(format!("expected 'NULL' or '&', found '{}'", t), t.pos);
            }
            let mut ident_token = reader.expect_any_ident("room script table")?;
            if let Some(ident) = ident_token.drain_ident() &&
                let Some(no_prefix) = ident.strip_prefix(&reader.data.prefix_lower) &&
                let Some(no_table_prefix) = no_prefix.strip_prefix("room_script_table_") {
                    reader.data.room_names_with_scripts.insert(no_table_prefix.to_owned());
                }
        }
        reader.expect_punct(';')?;
        Ok(true)
    } else {
        Ok(false)
    }
}

fn custom_read_room_trigger_info(reader: &mut ProjectDataReader) -> Result<Value> {
    reader.expect_punct('.')?;
    let mut trigger_type_token = reader.expect_any_ident("trigger union member name")?;
    reader.expect_punct('=')?;
    if let Some(trigger_type) = trigger_type_token.drain_ident() {
        if let Some(struct_def) = TRIGGER_VALUE_TYPES.get(&trigger_type) {
            Ok(Value::Struct(reader.read_struct(struct_def)?))
        } else {
            error(format!("unknown trigger type: {}", trigger_type), trigger_type_token.pos)
        }
    } else {
        error(format!("unexpected {}", trigger_type_token), trigger_type_token.pos)
    }
}

fn custom_read_room_cutscene_action(reader: &mut ProjectDataReader) -> Result<Value> {
    reader.expect_punct('.')?;
    let mut action_type_token = reader.expect_any_ident("cutscene action union member name")?;
    reader.expect_punct('=')?;
    if let Some(action_type) = action_type_token.drain_ident() {
        if let Some(struct_def) = CUTSCENE_ACTION_VALUE_TYPES.get(&action_type) {
            Ok(Value::Struct(reader.read_struct(struct_def)?))
        } else {
            error(format!("unknown cutscene action type: {}", action_type), action_type_token.pos)
        }
    } else {
        error(format!("unexpected {}", action_type_token), action_type_token.pos)
    }
}

fn conv_map(map: &ValueStruct, project_data: &ProjectData) -> Result<RoomMap> {
    let x = map.get_u16("x")?;
    let y = map.get_u16("y")?;
    let map_ref = map.get_asset_ref("map")?;
    Ok(RoomMap {
        x,
        y,
        map_id: map_ref.get_asset_id(project_data)?,
    })
}

fn conv_trigger_any(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomTriggerType> {
    Ok(RoomTriggerType::Unknown {
        data0: data.get_u16("data0")?,
        data1: data.get_u16("data1")?,
        data2: data.get_u16("data2")?,
        data3: data.get_u16("data3")?,
        data4: data.get_u16("data4")?,
        data5: data.get_u16("data5")?,
        data6: data.get_u16("data6")?,
        data7: data.get_u16("data7")?,
    })
}

fn conv_trigger_door(data: &ValueStruct, project_data: &ProjectData) -> Result<RoomTriggerType> {
    let dest_room_ref = data.get_asset_ref("dest_room")?;
    Ok(RoomTriggerType::Door {
        dest_room_id: dest_room_ref.get_asset_id(project_data)?,
        dest_trigger_id: data.get_u16("dest_trigger_id")?,
        req_flag_id: data.get_u16("req_flag_id")?,
        deny_flag_id: data.get_u16("deny_flag_id")?,
    })
}

fn conv_trigger_player_spawn(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomTriggerType> {
    let direction = data.get_u8("direction")?;
    Ok(RoomTriggerType::PlayerSpawn {
        direction: RoomEntityDirection::from(direction),
    })
}

fn conv_trigger_enemy_spawn(data: &ValueStruct, project_data: &ProjectData) -> Result<RoomTriggerType> {
    let enemy_ref = data.get_asset_ref("enemy")?;
    let direction = data.get_u8("direction")?;
    Ok(RoomTriggerType::EnemySpawn {
        enemy_id: enemy_ref.get_asset_id(project_data)?,
        direction: RoomEntityDirection::from(direction),
        enemy_num: data.get_u16("enemy_num")?,
        effect_id_on_death: data.get_u16("effect_id_on_death")?,
        on_effect_id: data.get_u16("on_effect_id")?,
        req_flag_id: data.get_u16("req_flag_id")?,
        deny_flag_id: data.get_u16("deny_flag_id")?,
    })
}

fn conv_trigger_set_enemy_state(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomTriggerType> {
    let direction = data.get_u8("direction")?;
    Ok(RoomTriggerType::SetEnemyState {
        enemy_num: data.get_u16("enemy_num")?,
        direction: RoomEntityDirection::from(direction),
        state: data.get_u8("state")?,
        on_effect_id: data.get_u16("on_effect_id")?,
    })
}

fn conv_trigger_remove_enemy(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomTriggerType> {
    Ok(RoomTriggerType::RemoveEnemy {
        enemy_num: data.get_u16("enemy_num")?,
        on_effect_id: data.get_u16("on_effect_id")?,
    })
}

fn conv_trigger_wall_button(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomTriggerType> {
    Ok(RoomTriggerType::WallButton {
        width: data.get_u16("width")?,
        height: data.get_u16("height")?,
        interact_prompt_id: data.get_u16("interact_prompt_id")?,
        deny_prompt_id: data.get_u16("deny_prompt_id")?,
        set_effect_id: data.get_u16("set_effect_id")?,
        req_effect_id: data.get_u16("req_effect_id")?,
        req_flag_id: data.get_u16("req_flag_id")?,
        deny_flag_id: data.get_u16("deny_flag_id")?,
    })
}

fn conv_trigger_detector_button(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomTriggerType> {
    Ok(RoomTriggerType::DetectorButton {
        width: data.get_u16("width")?,
        height: data.get_u16("height")?,
        set_effect_id: data.get_u16("set_effect_id")?,
        req_effect_id: data.get_u16("req_effect_id")?,
        req_flag_id: data.get_u16("req_flag_id")?,
        deny_flag_id: data.get_u16("deny_flag_id")?,
    })
}

fn conv_trigger_unblock_tiles(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomTriggerType> {
    Ok(RoomTriggerType::UnblockTiles {
        width: data.get_u16("width")?,
        height: data.get_u16("height")?,
        on_effect_id: data.get_u16("on_effect_id")?,
    })
}

fn conv_trigger_disable_tile_animation(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomTriggerType> {
    Ok(RoomTriggerType::DisableTileAnimation {
        width: data.get_u16("width")?,
        height: data.get_u16("height")?,
        on_effect_id: data.get_u16("on_effect_id")?,
    })
}

fn conv_trigger_change_tiles(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomTriggerType> {
    Ok(RoomTriggerType::ChangeTiles {
        map_index: data.get_u16("map_index")?,
        tile_change_index: data.get_u16("tile_change_index")?,
        map_layer: RoomTriggerMapLayer::from(data.get_u8("map_layer")?),
        on_effect_id: data.get_u16("on_effect_id")?,
    })
}

fn conv_trigger_play_one_shot_animation(data: &ValueStruct, project_data: &ProjectData) -> Result<RoomTriggerType> {
    let anim_ref = data.get_asset_ref("animation")?;
    let direction = data.get_u8("direction")?;
    let layer = data.get_u8("layer")?;
    Ok(RoomTriggerType::PlayOneShotAnimation {
        anim_id: anim_ref.get_asset_id(project_data)?,
        anim_num: data.get_u16("anim_num")?,
        direction: RoomEntityDirection::from(direction),
        layer: RoomTriggerAnimationLayer::from(layer),
        on_effect_id: data.get_u16("on_effect_id")?,
        set_effect_id: data.get_u16("set_effect_id")?,
    })
}

fn conv_trigger_start_animation(data: &ValueStruct, project_data: &ProjectData) -> Result<RoomTriggerType> {
    let anim_ref = data.get_asset_ref("animation")?;
    let direction = data.get_u8("direction")?;
    let layer = data.get_u8("layer")?;
    Ok(RoomTriggerType::StartAnimation {
        anim_id: anim_ref.get_asset_id(project_data)?,
        anim_num: data.get_u16("anim_num")?,
        direction: RoomEntityDirection::from(direction),
        layer: RoomTriggerAnimationLayer::from(layer),
        loop_index: data.get_u8("loop_index")?,
        loop_frame: data.get_u8("loop_frame")?,
        pause: data.get_u8("pause")? != 0,
        on_effect_id: data.get_u16("on_effect_id")?,
    })
}

fn conv_trigger_update_animation(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomTriggerType> {
    let direction = data.get_u8("direction")?;
    let layer = data.get_u8("layer")?;
    Ok(RoomTriggerType::UpdateAnimation {
        anim_num: data.get_u16("anim_num")?,
        direction: RoomEntityDirection::from(direction),
        layer: RoomTriggerAnimationLayer::from(layer),
        loop_index: data.get_u8("loop_index")?,
        loop_frame: data.get_u8("loop_frame")?,
        pause: data.get_u8("pause")? != 0,
        hide: data.get_u8("hide")? != 0,
        on_effect_id: data.get_u16("on_effect_id")?,
    })
}

fn conv_trigger_cancel_animation(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomTriggerType> {
    let anim_num = data.get_u16("anim_num")?;
    let on_effect_id = data.get_u16("on_effect_id")?;
    Ok(RoomTriggerType::CancelAnimation {
        anim_num,
        on_effect_id,
    })
}

fn conv_trigger_play_cutscene(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomTriggerType> {
    Ok(RoomTriggerType::PlayCutscene {
        cutscene_index: data.get_u16("cutscene_index")?,
        on_effect_id: data.get_u16("on_effect_id")?,
        req_flag_id: data.get_u16("req_flag_id")?,
        deny_flag_id: data.get_u16("deny_flag_id")?,
    })
}

fn conv_trigger_play_sfx(data: &ValueStruct, project_data: &ProjectData) -> Result<RoomTriggerType> {
    let sfx_ref = data.get_asset_ref("sfx")?;
    Ok(RoomTriggerType::PlaySfx {
        sfx_id: sfx_ref.get_asset_id(project_data)?,
        sound_id: data.get_u16("sound_id")?,
        pitch_shift: data.get_u16("pitch_shift")?,
        volume: data.get_u16("volume")?,
        play_loop: data.get_u8("play_loop")? != 0,
        on_effect_id: data.get_u16("on_effect_id")?,
    })
}

fn conv_trigger_stop_sfx(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomTriggerType> {
    Ok(RoomTriggerType::StopSfx {
        sound_id: data.get_u16("sound_id")?,
        on_effect_id: data.get_u16("on_effect_id")?,
    })
}

fn conv_trigger_play_mod(data: &ValueStruct, project_data: &ProjectData) -> Result<RoomTriggerType> {
    let mod_data_ref = data.get_asset_ref("mod")?;
    Ok(RoomTriggerType::PlayMod {
        mod_data_id: mod_data_ref.get_asset_id(project_data)?,
        volume: data.get_u16("volume")?,
        play_loop: data.get_u8("loop")? != 0,
        suspend_on_pause: data.get_u8("suspend_on_pause")? != 0,
        on_effect_id: data.get_u16("on_effect_id")?,
    })
}

fn conv_trigger_update_mod(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomTriggerType> {
    Ok(RoomTriggerType::UpdateMod {
        volume: data.get_u16("volume")?,
        pause: data.get_u8("pause")? != 0,
        play_loop: data.get_u8("loop")? != 0,
        suspend_on_pause: data.get_u8("suspend_on_pause")? != 0,
        on_effect_id: data.get_u16("on_effect_id")?,
    })
}

fn conv_trigger_stop_mod(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomTriggerType> {
    Ok(RoomTriggerType::StopMod {
        on_effect_id: data.get_u16("on_effect_id")?,
    })
}

fn conv_trigger_get_upgrade(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomTriggerType> {
    Ok(RoomTriggerType::GetUpgrade {
        get_upgrade_id: data.get_u16("get_upgrade_id")?,
        set_effect_id: data.get_u16("set_effect_id")?,
        req_effect_id: data.get_u16("req_effect_id")?,
        req_flag_id: data.get_u16("req_flag_id")?,
        deny_flag_id: data.get_u16("deny_flag_id")?,
    })
}

fn conv_trigger_get_collectable(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomTriggerType> {
    Ok(RoomTriggerType::GetCollectable {
        get_collectable_id: data.get_u16("get_collectable_id")?,
        interact_prompt_id: data.get_u16("interact_prompt_id")?,
        set_effect_id: data.get_u16("set_effect_id")?,
        req_effect_id: data.get_u16("req_effect_id")?,
        req_flag_id: data.get_u16("req_flag_id")?,
        deny_flag_id: data.get_u16("deny_flag_id")?,
    })
}

fn conv_trigger_get_pickup(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomTriggerType> {
    Ok(RoomTriggerType::GetPickup {
        get_pickup_id: data.get_u16("get_pickup_id")?,
        respawn_delay: data.get_u16("respawn_delay")?,
        value: data.get_u16("value")?,
        set_effect_id: data.get_u16("set_effect_id")?,
        req_effect_id: data.get_u16("req_effect_id")?,
        req_flag_id: data.get_u16("req_flag_id")?,
        deny_flag_id: data.get_u16("deny_flag_id")?,
    })
}

fn conv_trigger_delay_effect(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomTriggerType> {
    Ok(RoomTriggerType::DelayEffect {
        set_effect_id: data.get_u16("set_effect_id")?,
        delay_frames: data.get_u16("delay_frames")?,
        on_effect_id: data.get_u16("on_effect_id")?,
    })
}

fn conv_trigger_set_effect(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomTriggerType> {
    Ok(RoomTriggerType::SetEffect {
        set_effect_id: data.get_u16("set_effect_id")?,
        on_effect_id: data.get_u16("on_effect_id")?,
        req_flag_id: data.get_u16("req_flag_id")?,
        deny_flag_id: data.get_u16("deny_flag_id")?,
        req_upgrade_id: data.get_u16("req_upgrade_id")?,
        req_collectable_id: data.get_u16("req_collectable_id")?,
    })
}

fn conv_trigger_set_flag(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomTriggerType> {
    Ok(RoomTriggerType::SetFlag {
        set_flag_id: data.get_u16("set_flag_id")?,
        on_effect_id: data.get_u16("on_effect_id")?,
    })
}

fn conv_trigger_save_game(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomTriggerType> {
    Ok(RoomTriggerType::SaveGame {
        on_effect_id: data.get_u16("on_effect_id")?,
    })
}

fn conv_trigger(trigger: &ValueStruct, name: String, project_data: &ProjectData) -> Result<RoomTrigger> {
    let trigger_type = trigger.get_identifier("type")?;
    let trigger_id = trigger.get_u16("trigger_id")?;
    let x = trigger.get_i16("x")?;
    let y = trigger.get_i16("y")?;
    let type_data = trigger.get_struct("trigger")?;

    let prefix = &project_data.prefix_upper;
    let trigger_type = if RoomTriggerTypeIdent::Unknown.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_any(type_data, project_data)?
    } else if RoomTriggerTypeIdent::Door.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_door(type_data, project_data)?
    } else if RoomTriggerTypeIdent::PlayerSpawn.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_player_spawn(type_data, project_data)?
    } else if RoomTriggerTypeIdent::EnemySpawn.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_enemy_spawn(type_data, project_data)?
    } else if RoomTriggerTypeIdent::SetEnemyState.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_set_enemy_state(type_data, project_data)?
    } else if RoomTriggerTypeIdent::RemoveEnemy.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_remove_enemy(type_data, project_data)?
    } else if RoomTriggerTypeIdent::WallButton.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_wall_button(type_data, project_data)?
    } else if RoomTriggerTypeIdent::DetectorButton.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_detector_button(type_data, project_data)?
    } else if RoomTriggerTypeIdent::UnblockTiles.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_unblock_tiles(type_data, project_data)?
    } else if RoomTriggerTypeIdent::DisableTileAnimation.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_disable_tile_animation(type_data, project_data)?
    } else if RoomTriggerTypeIdent::ChangeTiles.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_change_tiles(type_data, project_data)?
    } else if RoomTriggerTypeIdent::PlayOneShotAnimation.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_play_one_shot_animation(type_data, project_data)?
    } else if RoomTriggerTypeIdent::StartAnimation.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_start_animation(type_data, project_data)?
    } else if RoomTriggerTypeIdent::UpdateAnimation.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_update_animation(type_data, project_data)?
    } else if RoomTriggerTypeIdent::CancelAnimation.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_cancel_animation(type_data, project_data)?
    } else if RoomTriggerTypeIdent::PlayCutscene.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_play_cutscene(type_data, project_data)?
    } else if RoomTriggerTypeIdent::PlaySfx.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_play_sfx(type_data, project_data)?
    } else if RoomTriggerTypeIdent::StopSfx.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_stop_sfx(type_data, project_data)?
    } else if RoomTriggerTypeIdent::PlayMod.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_play_mod(type_data, project_data)?
    } else if RoomTriggerTypeIdent::UpdateMod.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_update_mod(type_data, project_data)?
    } else if RoomTriggerTypeIdent::StopMod.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_stop_mod(type_data, project_data)?
    } else if RoomTriggerTypeIdent::GetUpgrade.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_get_upgrade(type_data, project_data)?
    } else if RoomTriggerTypeIdent::GetCollectable.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_get_collectable(type_data, project_data)?
    } else if RoomTriggerTypeIdent::GetPickup.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_get_pickup(type_data, project_data)?
    } else if RoomTriggerTypeIdent::DelayEffect.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_delay_effect(type_data, project_data)?
    } else if RoomTriggerTypeIdent::SetEffect.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_set_effect(type_data, project_data)?
    } else if RoomTriggerTypeIdent::SetFlag.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_set_flag(type_data, project_data)?
    } else if RoomTriggerTypeIdent::SaveGame.matches_enum_ident(&trigger_type.name, prefix) {
        conv_trigger_save_game(type_data, project_data)?
    } else {
        error(format!("unknown trigger type ident: {}", trigger_type.name), trigger_type.pos)?
    };

    Ok(RoomTrigger {
        name_id: name.replace("__", "/"),
        trigger_id,
        x,
        y,
        trigger_type,
    })
}

fn conv_action_any(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomCutsceneActionType> {
    Ok(RoomCutsceneActionType::Unknown {
        data0: data.get_u16("data0")?,
        data1: data.get_u16("data1")?,
        data2: data.get_u16("data2")?,
        data3: data.get_u16("data3")?,
        data4: data.get_u16("data4")?,
        data5: data.get_u16("data5")?,
    })
}

fn conv_action_wait_frames(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomCutsceneActionType> {
    let num_frames = data.get_u16("num_frames")?;
    Ok(RoomCutsceneActionType::WaitFrames {
        num_frames,
    })
}

fn conv_action_wait_player_animation_end(_data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomCutsceneActionType> {
    Ok(RoomCutsceneActionType::WaitPlayerAnimationEnd {})
}

fn conv_action_set_darkness(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomCutsceneActionType> {
    Ok(RoomCutsceneActionType::SetDarkness {
        enemy_num: data.get_u16("enemy_num")?,
        radius: data.get_u16("radius")?,
        fall_off: data.get_u8("fall_off")?,
        off_x: data.get_i8("off_x")?,
        off_y: data.get_i8("off_y")?,
    })
}

fn conv_action_move_darkness(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomCutsceneActionType> {
    Ok(RoomCutsceneActionType::MoveDarkness {
        off_x: data.get_i8("off_x")?,
        off_y: data.get_i8("off_y")?,
        speed: data.get_u16("speed")?,
    })
}

fn conv_action_resize_darkness(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomCutsceneActionType> {
    Ok(RoomCutsceneActionType::ResizeDarkness {
        radius: data.get_u16("radius")?,
        speed: data.get_u16("speed")?,
    })
}

fn conv_action_set_player_state(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomCutsceneActionType> {
    Ok(RoomCutsceneActionType::SetPlayerState {
        state: data.get_u8("state")?,
        stop_movement: data.get_u8("stop_movement")? != 0,
    })
}

fn conv_action_activate_effect(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomCutsceneActionType> {
    Ok(RoomCutsceneActionType::ActivateEffect {
        set_effect_id: data.get_u16("set_effect_id")?,
    })
}

fn conv_action_set_hud_enabled(data: &ValueStruct, _project_data: &ProjectData) -> Result<RoomCutsceneActionType> {
    Ok(RoomCutsceneActionType::SetHudEnabled {
        enabled: data.get_u8("enabled")?,
    })
}

fn conv_action(action: &ValueStruct, project_data: &ProjectData) -> Result<RoomCutsceneAction> {
    let action_type = action.get_identifier("type")?;
    let type_data = action.get_struct("action")?;

    let prefix = &project_data.prefix_upper;
    let action_type = if RoomCutsceneActionTypeIdent::Unknown.matches_enum_ident(&action_type.name, prefix) {
        conv_action_any(type_data, project_data)?
    } else if RoomCutsceneActionTypeIdent::WaitFrames.matches_enum_ident(&action_type.name, prefix) {
        conv_action_wait_frames(type_data, project_data)?
    } else if RoomCutsceneActionTypeIdent::WaitPlayerAnimationEnd.matches_enum_ident(&action_type.name, prefix) {
        conv_action_wait_player_animation_end(type_data, project_data)?
    } else if RoomCutsceneActionTypeIdent::SetDarkness.matches_enum_ident(&action_type.name, prefix) {
        conv_action_set_darkness(type_data, project_data)?
    } else if RoomCutsceneActionTypeIdent::MoveDarkness.matches_enum_ident(&action_type.name, prefix) {
        conv_action_move_darkness(type_data, project_data)?
    } else if RoomCutsceneActionTypeIdent::ResizeDarkness.matches_enum_ident(&action_type.name, prefix) {
        conv_action_resize_darkness(type_data, project_data)?
    } else if RoomCutsceneActionTypeIdent::SetPlayerState.matches_enum_ident(&action_type.name, prefix) {
        conv_action_set_player_state(type_data, project_data)?
    } else if RoomCutsceneActionTypeIdent::ActivateEffect.matches_enum_ident(&action_type.name, prefix) {
        conv_action_activate_effect(type_data, project_data)?
    } else if RoomCutsceneActionTypeIdent::SetHudEnabled.matches_enum_ident(&action_type.name, prefix) {
        conv_action_set_hud_enabled(type_data, project_data)?
    } else {
        error(format!("unknown cutscene action type ident: {}", action_type.name), action_type.pos)?
    };

    Ok(RoomCutsceneAction {
        action_type,
    })
}

fn conv_cutscene(cutscene: &ValueStruct, name: String, project_data: &ProjectData) -> Result<RoomCutscene> {
    let num_actions = cutscene.get_u16("num_actions")?;
    let actions_array = cutscene.get_array_ref("actions")?;

    let actions = actions_array.get_struct_array(project_data)?;
    let actions: Vec<_> = actions.values.iter().map(|action| {
        conv_action(action, project_data)
    }).collect::<Result<Vec<_>>>()?;

    if num_actions as usize != actions.len() {
        return error(
            format!("invalid number of room cutscene actions: expected {}, got {}", num_actions, actions.len()),
            actions_array.pos
        );
    }

    Ok(RoomCutscene {
        name_id: name,
        actions,
    })
}

fn conv_parallax(para_struct: &ValueStruct, project_data: &ProjectData) -> Result<RoomParallax> {
    let tileset_ref = para_struct.get_asset_ref("tileset_id")?;
    let width = para_struct.get_u16("width")?;
    let height = para_struct.get_u16("height")?;
    let tiles_array = para_struct.get_array_ref("tiles")?;
    let tileset_id = tileset_ref.get_asset_id_or_none(project_data)?;
    let width = width as u32;
    let height = height as u32;
    if tileset_id.is_none() && ! tiles_array.is_null() {
        return error("parallax tiles must be NULL when tileset is NULL", tiles_array.pos);
    } else if tileset_id.is_some() && tiles_array.is_null() {
        return error("parallax tiles must no be NULL when tileset is not NULL", tiles_array.pos);
    }
    let tiles = if tiles_array.is_null() {
        Vec::new()
    } else {
        let tiles = tiles_array.get_u8_array(project_data)?;
        let want_size = width as usize * height as usize;
        if tiles.len() != want_size {
            return error(
                format!("invalid parallax tiles size: expected {}, got {}", want_size, tiles.len()),
                tiles_array.pos
            );
        }
        tiles.to_vec()
    };

    Ok(RoomParallax {
        tileset_id,
        width,
        height,
        tiles,
    })
}

pub fn create(asset_id: DataAssetId, asset_struct: &ValueStruct, project_data: &ProjectData) -> Result<Room> {
    let num_maps = asset_struct.get_u16("num_maps")?;
    let num_triggers = asset_struct.get_u16("num_triggers")?;
    let num_cutscenes = asset_struct.get_u16("num_cutscenes")?;
    let maps_array = asset_struct.get_array_ref("maps")?;
    let triggers_array = asset_struct.get_array_ref("triggers")?;
    let cutscenes_array = asset_struct.get_array_ref("cutscenes")?;
    let parallax = asset_struct.get_struct("parallax")?;

    let name = project_data.extract_asset_name("room_maps_", maps_array)?;
    let maps = maps_array.get_struct_array(project_data)?;
    let triggers = triggers_array.get_struct_array(project_data)?;
    let cutscenes = cutscenes_array.get_struct_array(project_data)?;

    let maps: Vec<_> = maps.values.iter().map(|m| conv_map(m, project_data)).collect::<Result<Vec<_>>>()?;

    let triggers: Vec<_> = triggers.values.iter().enumerate().map(|(index, trigger)| {
        let name = project_data
            .get_asset_data_name(index, "ROOM", name, "TRG")
            .unwrap_or_else(|| format!("trigger_{}", index));
        conv_trigger(trigger, name, project_data)
    }).collect::<Result<Vec<_>>>()?;

    let cutscenes: Vec<_> = cutscenes.values.iter().enumerate().map(|(index, cutscene)| {
        let name = project_data
            .get_asset_data_name(index, "ROOM", name, "CUTSCENE")
            .unwrap_or_else(|| format!("cutscene_{}", index));
        conv_cutscene(cutscene, name, project_data)
    }).collect::<Result<Vec<_>>>()?;

    let effects = project_data.get_asset_data_enum_names("ROOM", name, "EFFECT").into_iter().map(|name| {
        let mut effect = name.replace("__", "/");
        effect.make_ascii_lowercase();
        effect
    }).collect::<Vec<_>>();

    if num_maps as usize != maps.len() {
        return error(
            format!("invalid number of room maps: expected {}, got {}", num_maps, maps.len()),
            maps_array.pos
        );
    }
    if num_triggers as usize != triggers.len() {
        return error(
            format!("invalid number of room triggers: expected {}, got {}", num_triggers, triggers.len()),
            triggers_array.pos
        );
    }
    if num_cutscenes as usize != cutscenes.len() {
        return error(
            format!("invalid number of room cutscenes: expected {}, got {}", num_cutscenes, cutscenes.len()),
            cutscenes_array.pos
        );
    }
    let has_script = project_data.room_names_with_scripts.contains(name);

    Ok(Room {
        asset: DataAsset::new(DataAssetType::Room, asset_id, DataAsset::identifier_to_name(name)),
        maps,
        triggers,
        cutscenes,
        effects,
        has_script,
        parallax: conv_parallax(parallax, project_data)?,
    })
}
