use super::{
    DataAssetId,
};

#[derive(Copy, Clone, PartialEq)]
pub enum EnemyType {
    Walker,
    Chiller,
    Hopper,
    Floater,
    WallClimber,
    Fallen,
    Generic,
    Other(u16),
}

impl EnemyType {
    pub const FIRST_OTHER: u16 = 7;

    pub fn value(self) -> u16 {
        match self {
            EnemyType::Walker => { 0 }
            EnemyType::Chiller => { 1 }
            EnemyType::Hopper => { 2 }
            EnemyType::Floater => { 3 }
            EnemyType::WallClimber => { 4 }
            EnemyType::Fallen => { 5 }
            EnemyType::Generic => { 6 }
            EnemyType::Other(n) => { n }
        }
    }
}

impl From<u16> for EnemyType {
    fn from(value: u16) -> Self {
        match value {
            0 => { EnemyType::Walker }
            1 => { EnemyType::Chiller }
            2 => { EnemyType::Hopper }
            3 => { EnemyType::Floater }
            4 => { EnemyType::WallClimber }
            5 => { EnemyType::Fallen }
            6 => { EnemyType::Generic }
            n => { EnemyType::Other(n) }
        }
    }
}

pub struct Enemy {
    pub asset: super::DataAsset,
    pub anim_id: DataAssetId,
    pub enemy_type: EnemyType,
    pub health: u16,
    pub damage1: u16,
    pub damage2: u16,
}

impl Enemy {
    pub fn new(id: super::DataAssetId, name: String, anim_id: DataAssetId) -> Self {
        Enemy {
            asset: super::DataAsset::new(super::DataAssetType::Enemy, id, name),
            anim_id,
            enemy_type: EnemyType::Walker,
            health: 16,
            damage1: 1,
            damage2: 1,
        }
    }
}

impl super::HashedData for Enemy {
    fn data_hash(&self, hasher: &mut super::DataHasher) {
        hasher.add_data_asset(&self.asset);
        hasher.add_asset_id(self.anim_id);
        hasher.add_u16(self.enemy_type.value());
        hasher.add_u16(self.health);
        hasher.add_u16(self.damage1);
        hasher.add_u16(self.damage2);
    }
}

impl super::DuplicableAsset<Enemy> for Enemy {
    fn duplicate(&self, dup_id: super::DataAssetId, dup_name: String) -> Self {
        Enemy {
            asset: self.asset.duplicate(dup_id, dup_name),
            anim_id: self.anim_id,
            enemy_type: self.enemy_type,
            health: self.health,
            damage1: self.damage1,
            damage2: self.damage2,
        }
    }
}

impl super::GenericAsset for Enemy {
    fn asset(&self) -> &super::DataAsset { &self.asset }

    fn data_size(&self) -> usize {
        // sprite_animation_index(2) + u16(2) * (type + health + damage1 + damage2)
        2usize + 2usize * 4
    }
}
