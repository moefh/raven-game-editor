use std::io::Result;

use super::{
    error,
    get_font_ref_asset_id,
    ValueDef,
    ValueDefStruct,
    ValueStruct,
    ProjectData,
};
use super::super::{
    DataAsset,
    DataAssetId,
    DataAssetType,
    PlayerChar,
    PlayerCharSuit,
    PlayerCharWeapon,
    PlayerCharWeaponShoot,
    PlayerCharWeaponBullet,
    PlayerCharMoveset,
};

pub fn get_asset_def() -> ValueDefStruct
{
    ValueDefStruct::new(vec![
        (String::from("msg_font"), super::font_ref_value_def()),
        (String::from("hud_suits_sprite"), ValueDef::AssetRef),
        (String::from("hud_weapons_sprite"), ValueDef::AssetRef),
        (String::from("hud_health_meter_sprite"), ValueDef::AssetRef),
        (String::from("hud_health_tanks_sprite"), ValueDef::AssetRef),
        (String::from("msg_nintendo_gamepad_sprite"), ValueDef::AssetRef),
        (String::from("msg_keyboard_gamepad_sprite"), ValueDef::AssetRef),
        (String::from("msg_psx_gamepad_sprite"), ValueDef::AssetRef),
        (String::from("msg_xbox_gamepad_sprite"), ValueDef::AssetRef),
        (String::from("health_pickup_id"), ValueDef::U16),
        (String::from("num_suits"), ValueDef::U16),
        (String::from("num_weapons"), ValueDef::U16),
        (String::from("num_movesets"), ValueDef::U16),
        (String::from("suits"), ValueDef::ArrayRef),     // PLAYER_CHAR_SUIT
        (String::from("weapons"), ValueDef::ArrayRef),   // PLAYER_CHAR_WEAPON
        (String::from("movesets"), ValueDef::ArrayRef),  // PLAYER_CHAR_MOVESET
    ])
}

pub fn get_global_struct_defs() -> Vec<(String, ValueDefStruct)> {
    vec![
        (String::from("PLAYER_CHAR_SUIT"), ValueDefStruct::new(vec![
            (String::from("animation"), ValueDef::AssetRef),
            (String::from("req_upgrade_id"), ValueDef::U16),
            (String::from("moveset1_index"), ValueDef::U8),
            (String::from("moveset2_index"), ValueDef::U8),
            (String::from("moveset3_index"), ValueDef::U8),
            (String::from("num_weapon_indices"), ValueDef::U8),
            (String::from("weapon_indices"), ValueDef::U8Array),
        ])),
        (String::from("PLAYER_CHAR_WEAPON"), ValueDefStruct::new(vec![
            (String::from("shoot_anim"), ValueDef::AssetRef),
            (String::from("shoot_sfx"), ValueDef::AssetRef),
            (String::from("shoot_sfx_volume"), ValueDef::U16),
            (String::from("shoot_sfx_pitch_shift"), ValueDef::U16),
            (String::from("bullet_anim"), ValueDef::AssetRef),
            (String::from("bullet_hit_anim"), ValueDef::AssetRef),
            (String::from("bullet_hit_sfx"), ValueDef::AssetRef),
            (String::from("bullet_hit_sfx_volume"), ValueDef::U16),
            (String::from("bullet_hit_sfx_pitch_shift"), ValueDef::U16),
            (String::from("req_collectable_id"), ValueDef::U16),
            (String::from("bullet_ammo_pickup_id"), ValueDef::U16),
            (String::from("crouch_x"), ValueDef::I8),
            (String::from("crouch_y"), ValueDef::I8),
            (String::from("bullet_x"), ValueDef::I8),
            (String::from("bullet_y"), ValueDef::I8),
            (String::from("bullet_dx"), ValueDef::I16),
            (String::from("bullet_dy"), ValueDef::I16),
            (String::from("bullet_damage"), ValueDef::U16),
            (String::from("bullet_initial_delay"), ValueDef::U8),
            (String::from("bullet_interval"), ValueDef::U8),
            (String::from("shoot_anim_len"), ValueDef::U8),
        ])),
        (String::from("PLAYER_CHAR_MOVESET"), ValueDefStruct::new(vec![
            (String::from("dx_accel"), ValueDef::I16),
            (String::from("dx_floor_friction"), ValueDef::I16),
            (String::from("dx_air_friction"), ValueDef::I16),
            (String::from("dx_max"), ValueDef::I16),
            (String::from("dy_gravity"), ValueDef::I16),
            (String::from("dy_jump_start"), ValueDef::I16),
            (String::from("dy_jump_hold"), ValueDef::I16),
            (String::from("dy_max"), ValueDef::I16),
        ])),
    ]
}

fn conv_suit(suit: &ValueStruct, name: String, project_data: &ProjectData) -> Result<PlayerCharSuit> {
    let animation_ref = suit.get_asset_ref("animation")?;
    let req_upgrade_id = suit.get_u16("req_upgrade_id")?;
    let moveset1_index = suit.get_u8("moveset1_index")?;
    let moveset2_index = suit.get_u8("moveset2_index")?;
    let moveset3_index = suit.get_u8("moveset3_index")?;

    let num_weapon_indices = suit.get_u8("num_weapon_indices")?;
    let weapon_indices = suit.get_u8_array("weapon_indices")?;

    if num_weapon_indices as usize != weapon_indices.values.len() {
        return error(
            format!(
                "invalid weapon indices array size: expected {}, got {}",
                num_weapon_indices,
                weapon_indices.values.len()
            ),
            weapon_indices.pos
        );
    }
    if weapon_indices.values.len() > PlayerCharSuit::MAX_WEAPON_INDICES {
        return error(
            format!(
                "too many weapon indices: max is {}, got {}",
                PlayerCharSuit::MAX_WEAPON_INDICES,
                weapon_indices.values.len()
            ),
            weapon_indices.pos
        );
    }

    Ok(PlayerCharSuit {
        name,
        anim_id: animation_ref.get_asset_id(project_data)?,
        req_upgrade_id,
        moveset1_index,
        moveset2_index,
        moveset3_index,
        weapon_indices: weapon_indices.values.clone(),
    })
}

fn conv_weapon(weapon: &ValueStruct, name: String, project_data: &ProjectData) -> Result<PlayerCharWeapon> {
    let shoot_anim_ref = weapon.get_asset_ref("shoot_anim")?;
    let shoot_sfx_ref = weapon.get_asset_ref("shoot_sfx")?;
    let bullet_anim_ref = weapon.get_asset_ref("bullet_anim")?;
    let bullet_hit_anim_ref = weapon.get_asset_ref("bullet_hit_anim")?;
    let bullet_hit_sfx_ref = weapon.get_asset_ref("bullet_hit_sfx")?;

    let shoot_sfx_volume = weapon.get_u16("shoot_sfx_volume")?;
    let shoot_sfx_pitch_shift = weapon.get_u16("shoot_sfx_pitch_shift")?;
    let bullet_hit_sfx_volume = weapon.get_u16("bullet_hit_sfx_volume")?;
    let bullet_hit_sfx_pitch_shift = weapon.get_u16("bullet_hit_sfx_pitch_shift")?;
    let req_collectable_id = weapon.get_u16("req_collectable_id")?;
    let ammo_pickup_id = weapon.get_u16("bullet_ammo_pickup_id")?;
    let shoot_anim_len = weapon.get_u8("shoot_anim_len")?;
    let bullet_initial_delay = weapon.get_u8("bullet_initial_delay")?;
    let bullet_interval = weapon.get_u8("bullet_interval")?;
    let crouch_x = weapon.get_i8("crouch_x")?;
    let crouch_y = weapon.get_i8("crouch_y")?;
    let bullet_x = weapon.get_i8("bullet_x")?;
    let bullet_y = weapon.get_i8("bullet_y")?;
    let bullet_dx = weapon.get_i16("bullet_dx")?;
    let bullet_dy = weapon.get_i16("bullet_dy")?;
    let damage = weapon.get_u16("bullet_damage")?;

    Ok(PlayerCharWeapon {
        name,
        req_collectable_id,
        shoot: PlayerCharWeaponShoot {
            anim_id: shoot_anim_ref.get_asset_id(project_data)?,
            sfx_id: shoot_sfx_ref.get_asset_id_or_none(project_data)?,
            sfx_volume: shoot_sfx_volume,
            sfx_pitch_shift: shoot_sfx_pitch_shift,
            anim_len: shoot_anim_len,
            crouch_x,
            crouch_y,
        },
        bullet: PlayerCharWeaponBullet {
            anim_id: bullet_anim_ref.get_asset_id(project_data)?,
            hit_anim_id: bullet_hit_anim_ref.get_asset_id_or_none(project_data)?,
            hit_sfx_id: bullet_hit_sfx_ref.get_asset_id_or_none(project_data)?,
            hit_sfx_volume: bullet_hit_sfx_volume,
            hit_sfx_pitch_shift: bullet_hit_sfx_pitch_shift,
            ammo_pickup_id,
            initial_delay: bullet_initial_delay,
            interval: bullet_interval,
            x: bullet_x,
            y: bullet_y,
            dx: bullet_dx,
            dy: bullet_dy,
            damage,
        },
    })
}

fn conv_moveset(moveset: &ValueStruct, name: String, _project_data: &ProjectData) -> Result<PlayerCharMoveset> {
    let dx_accel = moveset.get_i16("dx_accel")?;
    let dx_floor_friction = moveset.get_i16("dx_floor_friction")?;
    let dx_air_friction = moveset.get_i16("dx_air_friction")?;
    let dx_max = moveset.get_i16("dx_max")?;

    let dy_gravity = moveset.get_i16("dy_gravity")?;
    let dy_jump_start = moveset.get_i16("dy_jump_start")?;
    let dy_jump_hold = moveset.get_i16("dy_jump_hold")?;
    let dy_max = moveset.get_i16("dy_max")?;

    Ok(PlayerCharMoveset {
        name,
        dx_accel,
        dx_floor_friction,
        dx_air_friction,
        dx_max,
        dy_gravity,
        dy_jump_start,
        dy_jump_hold,
        dy_max,
    })
}

pub fn create(asset_id: DataAssetId, asset_struct: &ValueStruct, project_data: &ProjectData) -> Result<PlayerChar> {
    let msg_font_ref = asset_struct.get_struct("msg_font")?;
    let msg_font_id = get_font_ref_asset_id(msg_font_ref, project_data)?;

    let hud_suits_sprite_ref = asset_struct.get_asset_ref("hud_suits_sprite")?;
    let hud_weapons_sprite_ref = asset_struct.get_asset_ref("hud_weapons_sprite")?;
    let hud_health_meter_sprite_ref = asset_struct.get_asset_ref("hud_health_meter_sprite")?;
    let hud_health_tanks_sprite_ref = asset_struct.get_asset_ref("hud_health_tanks_sprite")?;
    let msg_nintendo_gamepad_sprite_ref = asset_struct.get_asset_ref("msg_nintendo_gamepad_sprite")?;
    let msg_keyboard_gamepad_sprite_ref = asset_struct.get_asset_ref("msg_keyboard_gamepad_sprite")?;
    let msg_psx_gamepad_sprite_ref = asset_struct.get_asset_ref("msg_psx_gamepad_sprite")?;
    let msg_xbox_gamepad_sprite_ref = asset_struct.get_asset_ref("msg_xbox_gamepad_sprite")?;
    let health_pickup_id = asset_struct.get_u16("health_pickup_id")?;

    let num_suits = asset_struct.get_u16("num_suits")?;
    let suits_array = asset_struct.get_array_ref("suits")?;

    let name = project_data.extract_asset_name("player_char_suits_", suits_array)?;

    let suits_data = suits_array.get_struct_array(project_data)?;
    let suits = suits_data.values.iter().enumerate().map(|(index, suit)| {
        let name = project_data
            .get_asset_data_name(index, "PLAYER_CHAR", name, "SUIT")
            .unwrap_or_else(|| format!("suit_{}", index));
        conv_suit(suit, name, project_data)
    }).collect::<Result<Vec<_>>>()?;

    let num_weapons = asset_struct.get_u16("num_weapons")?;
    let weapons_array = asset_struct.get_array_ref("weapons")?;
    let weapons_data = weapons_array.get_struct_array(project_data)?;
    let weapons = weapons_data.values.iter().enumerate().map(|(index, weapon)| {
        let name = project_data
            .get_asset_data_name(index, "PLAYER_CHAR", name, "WEAPON")
            .unwrap_or_else(|| format!("weapon_{}", index));
        conv_weapon(weapon, name, project_data)
    }).collect::<Result<Vec<_>>>()?;

    let num_movesets = asset_struct.get_u16("num_movesets")?;
    let movesets_array = asset_struct.get_array_ref("movesets")?;
    let movesets_data = movesets_array.get_struct_array(project_data)?;
    let movesets = movesets_data.values.iter().enumerate().map(|(index, moveset)| {
        let name = project_data
            .get_asset_data_name(index, "PLAYER_CHAR", name, "MOVESET")
            .unwrap_or_else(|| format!("moveset_{}", index));
        conv_moveset(moveset, name, project_data)
    }).collect::<Result<Vec<_>>>()?;

    if num_suits as usize != suits.len() {
        return error(
            format!("invalid number of player char suits: expected {}, got {}", num_suits, suits.len()),
            suits_array.pos
        );
    }

    if num_weapons as usize != weapons.len() {
        return error(
            format!("invalid number of player char weapons: expected {}, got {}", num_weapons, weapons.len()),
            weapons_array.pos
        );
    }

    if num_movesets as usize != movesets.len() {
        return error(
            format!("invalid number of player char movesets: expected {}, got {}", num_movesets, movesets.len()),
            movesets_array.pos
        );
    }

    Ok(PlayerChar {
        asset: DataAsset::new(DataAssetType::PlayerChar, asset_id, DataAsset::identifier_to_name(name)),
        msg_font_id,
        hud_suits_sprite_id: hud_suits_sprite_ref.get_asset_id(project_data)?,
        hud_weapons_sprite_id: hud_weapons_sprite_ref.get_asset_id(project_data)?,
        hud_health_meter_sprite_id: hud_health_meter_sprite_ref.get_asset_id(project_data)?,
        hud_health_tanks_sprite_id: hud_health_tanks_sprite_ref.get_asset_id(project_data)?,
        msg_nintendo_gamepad_sprite_id: msg_nintendo_gamepad_sprite_ref.get_asset_id(project_data)?,
        msg_keyboard_gamepad_sprite_id: msg_keyboard_gamepad_sprite_ref.get_asset_id(project_data)?,
        msg_psx_gamepad_sprite_id: msg_psx_gamepad_sprite_ref.get_asset_id(project_data)?,
        msg_xbox_gamepad_sprite_id: msg_xbox_gamepad_sprite_ref.get_asset_id(project_data)?,
        health_pickup_id,
        suits,
        weapons,
        movesets,
    })
}
