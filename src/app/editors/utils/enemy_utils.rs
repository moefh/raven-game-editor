use crate::data_store::{
    EnemyType,
};

#[derive(Clone, Copy, PartialEq)]
pub enum EnemyTypeSel {
    Walker,
    Chiller,
    Hopper,
    Floater,
    WallClimber,
    Fallen,
    Generic,
    Other,
}

impl EnemyTypeSel {
    pub fn items() -> impl Iterator<Item=Self> {
        [
            EnemyTypeSel::Walker,
            EnemyTypeSel::Chiller,
            EnemyTypeSel::Hopper,
            EnemyTypeSel::Floater,
            EnemyTypeSel::WallClimber,
            EnemyTypeSel::Fallen,
            EnemyTypeSel::Generic,
            EnemyTypeSel::Other,
        ].into_iter()
    }

    pub fn text(&self) -> &'static str {
        match self {
            EnemyTypeSel::Walker => { "walker" }
            EnemyTypeSel::Chiller => { "chiller" }
            EnemyTypeSel::Hopper => { "hopper" }
            EnemyTypeSel::Floater => { "floater" }
            EnemyTypeSel::WallClimber => { "wall climber" }
            EnemyTypeSel::Fallen => { "fallen" }
            EnemyTypeSel::Generic => { "generic" }
            EnemyTypeSel::Other => { "other..." }
        }
    }
}

impl From<EnemyType> for EnemyTypeSel {
    fn from(value: EnemyType) -> Self {
        match value {
            EnemyType::Walker => { EnemyTypeSel::Walker }
            EnemyType::Chiller => { EnemyTypeSel::Chiller }
            EnemyType::Hopper => { EnemyTypeSel::Hopper }
            EnemyType::Floater => { EnemyTypeSel::Floater }
            EnemyType::WallClimber => { EnemyTypeSel::WallClimber }
            EnemyType::Fallen => { EnemyTypeSel::Fallen }
            EnemyType::Generic => { EnemyTypeSel::Generic }
            EnemyType::Other(_) => { EnemyTypeSel::Other }
        }
    }
}

impl From<EnemyTypeSel> for EnemyType {
    fn from(value: EnemyTypeSel) -> Self {
        match value {
            EnemyTypeSel::Walker => { EnemyType::Walker }
            EnemyTypeSel::Chiller => { EnemyType::Chiller }
            EnemyTypeSel::Hopper => { EnemyType::Hopper }
            EnemyTypeSel::Floater => { EnemyType::Floater }
            EnemyTypeSel::WallClimber => { EnemyType::WallClimber }
            EnemyTypeSel::Fallen => { EnemyType::Fallen }
            EnemyTypeSel::Generic => { EnemyType::Generic }
            EnemyTypeSel::Other => { EnemyType::Other(EnemyType::FIRST_OTHER) }
        }
    }
}
