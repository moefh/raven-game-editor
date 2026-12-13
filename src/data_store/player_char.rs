use super::{
    DataAssetId,
    FontDataAssetId,
    Sfx,
};

// === SUIT ===============================================================

#[derive(Clone)]
pub struct PlayerCharSuit {
    pub name: String,
    pub anim_id: DataAssetId,
    pub req_upgrade_id: u16,      // upgrade table item or 0xffff
    pub moveset1_index: u8,       // moveset or 0xff
    pub moveset2_index: u8,       // moveset or 0xff
    pub moveset3_index: u8,       // moveset or 0xff
    pub weapon_indices: Vec<u8>,
}

impl PlayerCharSuit {
    pub const MAX_WEAPON_INDICES: usize = 8;

    pub fn new(name: impl Into<String>, anim_id: DataAssetId) -> Self {
        PlayerCharSuit {
            name: name.into(),
            anim_id,
            req_upgrade_id: u16::MAX,
            moveset1_index: u8::MAX,
            moveset2_index: u8::MAX,
            moveset3_index: u8::MAX,
            weapon_indices: Vec::new(),
        }
    }
}

// === WEAPON =============================================================

#[derive(Clone)]
pub struct PlayerCharWeaponShoot {
    pub anim_id: DataAssetId,
    pub sfx_id: Option<DataAssetId>,
    pub sfx_volume: u16,        // 8.8 fixpoint
    pub sfx_pitch_shift: u16,   // 8.8 fixpoint
    pub anim_len: u8,  // in frames
    pub crouch_x: i8,
    pub crouch_y: i8,
}

impl PlayerCharWeaponShoot {
    fn new(anim_id: DataAssetId) -> Self {
        PlayerCharWeaponShoot {
            anim_id,
            sfx_id: None,
            sfx_volume: Sfx::DEFAULT_VOLUME,
            sfx_pitch_shift: Sfx::DEFAULT_PITCH_SHIFT,
            anim_len: 60,
            crouch_x: 0,
            crouch_y: 0,
        }
    }
}

#[derive(Clone)]
pub struct PlayerCharWeaponBullet {
    pub anim_id: DataAssetId,
    pub hit_anim_id: Option<DataAssetId>,
    pub hit_sfx_id: Option<DataAssetId>,
    pub hit_sfx_volume: u16,        // 8.8 fixpoint
    pub hit_sfx_pitch_shift: u16,   // 8.8 fixpoint
    pub ammo_pickup_id: u16,        // pickup table item or 0xffff
    pub initial_delay: u8,          // in frames
    pub interval: u8,               // in frames
    pub x: i8,                      // in pixels, relative to character collision rect
    pub y: i8,                      // in pixels, relative to character collision rect
    pub dx: i16,                    // 8.8 fixpoint
    pub dy: i16,                    // 8.8 fixpoint
    pub damage: u16,
}

impl PlayerCharWeaponBullet {
    fn new(anim_id: DataAssetId) -> Self {
        PlayerCharWeaponBullet {
            anim_id,
            hit_anim_id: None,
            hit_sfx_id: None,
            hit_sfx_volume: Sfx::DEFAULT_VOLUME,
            hit_sfx_pitch_shift: Sfx::DEFAULT_PITCH_SHIFT,
            ammo_pickup_id: u16::MAX,
            initial_delay: 0,
            interval: 0,
            x: 0,
            y: 0,
            dx: 0x0100,
            dy: 0x0000,
            damage: 1,
        }
    }
}

#[derive(Clone)]
pub struct PlayerCharWeapon {
    pub name: String,
    pub req_collectable_id: u16,  // collectable table item or 0xffff
    pub shoot: PlayerCharWeaponShoot,
    pub bullet: PlayerCharWeaponBullet,
}

impl PlayerCharWeapon {
    pub fn new(name: impl Into<String>, shoot_anim_id: DataAssetId, bullet_anim_id: DataAssetId) -> Self {
        PlayerCharWeapon {
            name: name.into(),
            req_collectable_id: u16::MAX,
            shoot: PlayerCharWeaponShoot::new(shoot_anim_id),
            bullet: PlayerCharWeaponBullet::new(bullet_anim_id),
        }
    }
}

// === MOVESET ============================================================

#[derive(Clone)]
pub struct PlayerCharMoveset {
    pub name: String,

    pub dx_accel: i16,              // 8.8 fixpoint
    pub dx_floor_friction: i16,     // 8.8 fixpoint
    pub dx_air_friction: i16,       // 8.8 fixpoint
    pub dx_max: i16,                // 8.8 fixpoint

    pub dy_gravity: i16,            // 8.8 fixpoint
    pub dy_jump_start: i16,         // 8.8 fixpoint
    pub dy_jump_hold: i16,          // 8.8 fixpoint
    pub dy_max: i16,                // 8.8 fixpoint
}

impl PlayerCharMoveset {
    pub const DX_ACCEL: i16          =  0x0e0;
    pub const DX_FLOOR_FRICTION: i16 =  0x0a0;
    pub const DX_AIR_FRICTION: i16   =  0x010;
    pub const DX_MAX: i16            =  0x500;
    pub const DY_GRAVITY: i16        =  0x0c0;
    pub const DY_MAX: i16            =  0x900;
    pub const DY_JUMP_START: i16     = -0xa00;
    pub const DY_JUMP_HOLD: i16      = -0x060;

    pub fn new(name: impl Into<String>) -> Self {
        PlayerCharMoveset {
            name: name.into(),

            dx_accel: Self::DX_ACCEL,
            dx_floor_friction: Self::DX_FLOOR_FRICTION,
            dx_air_friction: Self::DX_AIR_FRICTION,
            dx_max: Self::DX_MAX,

            dy_gravity: Self::DY_GRAVITY,
            dy_jump_start: Self::DY_JUMP_START,
            dy_jump_hold: Self::DY_JUMP_HOLD,
            dy_max: Self::DY_MAX,
        }
    }
}

// ========================================================================

pub struct PlayerCharAssetIds {
    pub msg_font_id: DataAssetId,
    pub msg_nintendo_gamepad_sprite_id: DataAssetId,
    pub msg_keyboard_gamepad_sprite_id: DataAssetId,
    pub msg_psx_gamepad_sprite_id: DataAssetId,
    pub msg_xbox_gamepad_sprite_id: DataAssetId,
    pub hud_suits_sprite_id: DataAssetId,
    pub hud_weapons_sprite_id: DataAssetId,
    pub hud_health_meter_sprite_id: DataAssetId,
    pub hud_health_tanks_sprite_id: DataAssetId,
}

pub struct PlayerChar {
    pub asset: super::DataAsset,
    pub msg_font_id: FontDataAssetId,
    pub msg_nintendo_gamepad_sprite_id: DataAssetId,
    pub msg_keyboard_gamepad_sprite_id: DataAssetId,
    pub msg_psx_gamepad_sprite_id: DataAssetId,
    pub msg_xbox_gamepad_sprite_id: DataAssetId,
    pub hud_suits_sprite_id: DataAssetId,
    pub hud_weapons_sprite_id: DataAssetId,
    pub hud_health_meter_sprite_id: DataAssetId,
    pub hud_health_tanks_sprite_id: DataAssetId,
    pub health_pickup_id: u16,   // pickup table item or 0xffff
    pub suits: Vec<PlayerCharSuit>,
    pub weapons: Vec<PlayerCharWeapon>,
    pub movesets: Vec<PlayerCharMoveset>,
}

impl PlayerChar {
    pub fn new(
        id: super::DataAssetId,
        name: String,
        asset_ids: PlayerCharAssetIds,
    ) -> Self {
        PlayerChar {
            asset: super::DataAsset::new(super::DataAssetType::PlayerChar, id, name),
            msg_font_id: FontDataAssetId::Fixed(asset_ids.msg_font_id),
            msg_nintendo_gamepad_sprite_id: asset_ids.msg_nintendo_gamepad_sprite_id,
            msg_keyboard_gamepad_sprite_id: asset_ids.msg_keyboard_gamepad_sprite_id,
            msg_psx_gamepad_sprite_id: asset_ids.msg_psx_gamepad_sprite_id,
            msg_xbox_gamepad_sprite_id: asset_ids.msg_xbox_gamepad_sprite_id,
            hud_suits_sprite_id: asset_ids.hud_suits_sprite_id,
            hud_weapons_sprite_id: asset_ids.hud_weapons_sprite_id,
            hud_health_meter_sprite_id: asset_ids.hud_health_meter_sprite_id,
            hud_health_tanks_sprite_id: asset_ids.hud_health_tanks_sprite_id,
            health_pickup_id: u16::MAX,
            suits: Vec::new(),
            weapons: Vec::new(),
            movesets: Vec::new(),
        }
    }
}

impl super::HashedData for PlayerChar {
    fn data_hash(&self, hasher: &mut super::DataHasher) {
        hasher.add_data_asset(&self.asset);
        hasher.add_font_asset_id(self.msg_font_id);
        hasher.add_asset_id(self.msg_nintendo_gamepad_sprite_id);
        hasher.add_asset_id(self.msg_keyboard_gamepad_sprite_id);
        hasher.add_asset_id(self.msg_psx_gamepad_sprite_id);
        hasher.add_asset_id(self.msg_xbox_gamepad_sprite_id);
        hasher.add_asset_id(self.hud_suits_sprite_id);
        hasher.add_asset_id(self.hud_weapons_sprite_id);
        hasher.add_asset_id(self.hud_health_meter_sprite_id);
        hasher.add_asset_id(self.hud_health_tanks_sprite_id);
        hasher.add_u16(self.health_pickup_id);

        for suit in &self.suits {
            hasher.add_str(&suit.name);
            hasher.add_asset_id(suit.anim_id);
            hasher.add_u16(suit.req_upgrade_id);
            hasher.add_u8(suit.moveset1_index);
            hasher.add_u8(suit.moveset2_index);
            hasher.add_u8(suit.moveset3_index);
            hasher.add_u8((suit.weapon_indices.len() & 0xff) as u8);
            for &weapon_index in &suit.weapon_indices {
                hasher.add_u8(weapon_index);
            }
        }

        for weapon in &self.weapons {
            hasher.add_str(&weapon.name);
            hasher.add_u16(weapon.req_collectable_id);

            hasher.add_asset_id(weapon.shoot.anim_id);
            if let Some(sfx_id) = weapon.shoot.sfx_id { hasher.add_asset_id(sfx_id); } else { hasher.add_u32(0); }
            hasher.add_u16(weapon.shoot.sfx_volume);
            hasher.add_u16(weapon.shoot.sfx_pitch_shift);
            hasher.add_u8(weapon.shoot.anim_len);
            hasher.add_i8(weapon.shoot.crouch_x);
            hasher.add_i8(weapon.shoot.crouch_y);

            hasher.add_asset_id(weapon.bullet.anim_id);
            if let Some(anim_id) = weapon.bullet.hit_anim_id { hasher.add_asset_id(anim_id); } else { hasher.add_u32(0); }
            if let Some(sfx_id) = weapon.bullet.hit_sfx_id { hasher.add_asset_id(sfx_id); } else { hasher.add_u32(0); }
            hasher.add_u16(weapon.bullet.hit_sfx_volume);
            hasher.add_u16(weapon.bullet.hit_sfx_pitch_shift);
            hasher.add_u8(weapon.bullet.initial_delay);
            hasher.add_u16(weapon.bullet.ammo_pickup_id);
            hasher.add_i8(weapon.bullet.x);
            hasher.add_i8(weapon.bullet.y);
            hasher.add_i16(weapon.bullet.dx);
            hasher.add_i16(weapon.bullet.dy);
            hasher.add_u16(weapon.bullet.damage);
        }

        for moveset in &self.movesets {
            hasher.add_str(&moveset.name);
            hasher.add_i16(moveset.dx_accel);
            hasher.add_i16(moveset.dx_floor_friction);
            hasher.add_i16(moveset.dx_air_friction);
            hasher.add_i16(moveset.dx_max);
            hasher.add_i16(moveset.dy_gravity);
            hasher.add_i16(moveset.dy_jump_start);
            hasher.add_i16(moveset.dy_jump_hold);
            hasher.add_i16(moveset.dy_max);
        }
    }
}

impl super::DuplicableAsset<PlayerChar> for PlayerChar {
    fn duplicate(&self, dup_id: super::DataAssetId, dup_name: String) -> Self {
        PlayerChar {
            asset: self.asset.duplicate(dup_id, dup_name),
            msg_font_id: self.msg_font_id,
            msg_nintendo_gamepad_sprite_id: self.msg_nintendo_gamepad_sprite_id,
            msg_keyboard_gamepad_sprite_id: self.msg_keyboard_gamepad_sprite_id,
            msg_psx_gamepad_sprite_id: self.msg_psx_gamepad_sprite_id,
            msg_xbox_gamepad_sprite_id: self.msg_xbox_gamepad_sprite_id,
            hud_suits_sprite_id: self.hud_suits_sprite_id,
            hud_weapons_sprite_id: self.hud_weapons_sprite_id,
            hud_health_meter_sprite_id: self.hud_health_meter_sprite_id,
            hud_health_tanks_sprite_id: self.hud_health_tanks_sprite_id,
            health_pickup_id: self.health_pickup_id,
            suits: self.suits.clone(),
            weapons: self.weapons.clone(),
            movesets: self.movesets.clone(),
        }
    }
}

impl super::GenericAsset for PlayerChar {
    fn asset(&self) -> &super::DataAsset { &self.asset }

    fn data_size(&self) -> usize {
        // header: u16(2) * (font_type, font_index) +
        //         u16(2) * (suits_sprite_index, weapons_sprite_index) +
        //         u16(2) * (nintendo_sprite_index, keyboard_sprite_index, psx_sprite_index, sbox_sprite_index) +
        //         u16(2) * (health_pickup_id, num_suits, num_weapons, num_movesets) +
        //         pointer(4) * (suits, weapons, movesets)
        let header = 2usize * 2 + 2usize * 2 + 2usize * 4 + 2usize * 4 + 4usize * 3;

        // suit: u16(2) * (animation_index + req_upgrade_id) +
        //       u8(1) * (moveset{1,2,3}_index + num_weapon_indices) + u8(1) * weapon_indices[0..7]
        let suits = (2usize * 2 + 4 + 8) * self.suits.len();

        // weapon:
        //   (bullet_anim_index, bullet_sfx_index, bullet_sfx_volume, bullet_sfx_pitch_shift) * u16(2) +
        //   (shoot_anim_index, shoot_sfx_index, shoot_sfx_volume, shoot_sfx_pitch_shift) * u16(2) +
        //   req_collectable_id(2) + bullet_ammo_pickup_id(2) +
        //   crouch_x(1) + crouch_y(1) + bullet_x(1) + bullet_y(1) +
        //   bullet_dx(2) + bullet_dy(2) +
        //   bullet_damage(2) + bullet_initial_delay(1) + bullet_interval(1) +
        //   shoot_anim_len(1) + pad(3)
        let weapons = { (
            2usize * 4 +
            2usize * 4 +
                2 + 2 +
                1 + 1 + 1 + 1 +
                2 + 2 +
                2 + 1 + 1 +
                1 + 3
        ) * self.weapons.len() };

        // moveset: i16(2) * 8
        let movesets = (2usize * 8) * self.movesets.len();

        header + suits + weapons + movesets
    }
}
