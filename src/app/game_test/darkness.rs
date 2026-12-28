use super::{
    GameTest,
    GameAssets,
    Player,
};

#[derive(Clone, Copy)]
pub struct DarknessRow {
    pub xs: i16,
    pub xe: i16,
}

impl DarknessRow {
    fn new(xs: i16, xe: i16) -> Self {
        DarknessRow { xs, xe }
    }
}

pub struct DarknessShape {
    pub num_rows: usize,
    pub rows: Vec<DarknessRow>,
}

impl DarknessShape {
    const MAX_ROWS: usize = 256;

    fn new() -> Self {
        DarknessShape {
            num_rows: 0,
            rows: vec![DarknessRow::new(0,0); Self::MAX_ROWS],
        }
    }

    fn set_row(&mut self, row_num: i16, xs: i16, xe: i16) {
        self.rows[row_num as usize] = DarknessRow::new(xs, xe);
    }

    fn load_circle(&mut self, radius: i16) {
        let center = if radius < Self::MAX_ROWS as i16/2-1 { radius } else { Self::MAX_ROWS as i16/2-1 };
        let mut x = radius;
        let mut y = 0;
        let mut t1 = radius / 16;

        self.num_rows = (2*center + 1) as usize;
        while x >= y {
            if y <= center {
                self.set_row(center - y, center - x, center + x);
                self.set_row(center + y, center - x, center + x);
            }
            if x <= center {
                self.set_row(center - x, center - y, center + y);
                self.set_row(center + x, center - y, center + y);
            }

            y += 1;
            t1 += y;
            let t2 = t1 - x;
            if t2 >= 0 {
                t1 = t2;
                x -= 1;
            }
        }
    }
}

pub struct DarknessState {
    pub enabled: bool,
    pub enemy_num: u16,        // 0xffff = player
    pub fall_off: u8,

    pub radius: i32,           // 24.8 fixpoint
    pub offset_x: i16,         // 8.8 fixpoint
    pub offset_y: i16,         // 8.8 fixpoint

    pub control_enabled: bool,
    pub delta_radius: i32,     // 24.8 fixpoint
    pub target_radius: i32,    // 24.8 fixpoint
    pub delta_offset_x: i16,   // 8.8 fixpoint
    pub delta_offset_y: i16,   // 8.8 fixpoint
    pub target_offset_x: i16,  // 8.8 fixpoint
    pub target_offset_y: i16,  // 8.8 fixpoint

    pub shape: [DarknessShape; 3],
}

impl DarknessState {
    pub fn new() -> Self {
        DarknessState {
            enabled: false,
            control_enabled: false,
            enemy_num: u16::MAX,
            fall_off: 0,

            radius: 0,
            offset_x: 0,
            offset_y: 0,

            delta_radius: 0,
            target_radius: 0,
            delta_offset_x: 0,
            delta_offset_y: 0,
            target_offset_x: 0,
            target_offset_y: 0,

            shape: [DarknessShape::new(), DarknessShape::new(), DarknessShape::new()],
        }
    }

    pub fn clear(&mut self) {
        self.enabled = false;
        self.control_enabled = false;
    }

    pub fn tick_engine(&mut self) {
        if ! self.enabled || ! self.control_enabled {
            return;
        }
        if self.delta_radius == 0 && self.delta_offset_x == 0 && self.delta_offset_y == 0 {
            self.control_enabled = false;
            return;
        }

        if self.delta_radius != 0 {
            self.radius += self.delta_radius;
            if (self.delta_radius > 0 && self.radius >= self.target_radius) ||
                (self.delta_radius < 0 && self.radius <= self.target_radius) {
                    self.radius = self.target_radius;
                    self.delta_radius = 0;
                }
            if self.radius>>8 >= GameTest::WIDTH {
                self.enabled = false;
            } else {
                self.reload();
            }
        }
        if self.delta_offset_x != 0 {
            self.offset_x += self.delta_offset_x;
            if (self.delta_offset_x > 0 && self.offset_x >= self.target_offset_x) ||
                (self.delta_offset_x < 0 && self.offset_x <= self.target_offset_x) {
                    self.offset_x = self.target_offset_x;
                    self.delta_offset_x = 0;
                }
        }
        if self.delta_offset_y != 0 {
            self.offset_y += self.delta_offset_y;
            if (self.delta_offset_y > 0 && self.offset_y >= self.target_offset_y) ||
                (self.delta_offset_y < 0 && self.offset_y <= self.target_offset_y) {
                    self.offset_y = self.target_offset_y;
                    self.delta_offset_y = 0;
                }
        }
    }

    fn reload(&mut self) {
        let radius = (self.radius >> 8) as i16;
        if radius != 0 {
            if self.fall_off != 0 {
                self.shape[0].load_circle(radius + 2 * self.fall_off as i16);
                self.shape[1].load_circle(radius + self.fall_off as i16);
                self.shape[2].load_circle(radius);
            } else {
                self.shape[0].load_circle(radius);
            }
        }
    }

    pub fn set_at(&mut self, enemy_num: u16, radius: u16, fall_off: u8, off_x: i8, off_y: i8) {
        self.enemy_num = enemy_num;
        self.fall_off = fall_off;
        self.radius = (radius as i32) << 8;
        self.offset_x = (off_x as i16) << 8;
        self.offset_y = (off_y as i16) << 8;

        self.reload();
        self.control_enabled = false;
        self.enabled = true;
    }

    pub fn move_to(&mut self, off_x: i8, off_y: i8, speed: u16) {
        if ! self.enabled { return; }
        let off_x = (off_x as i16) << 8;
        let off_y = (off_y as i16) << 8;
        let speed = speed as i16;

        self.target_offset_x = off_x;
        self.target_offset_y = off_y;
        self.delta_offset_x = (off_x - self.offset_x).signum() * speed;
        self.delta_offset_y = (off_y - self.offset_y).signum() * speed;
        if ! self.control_enabled {
            self.delta_radius = 0;
        }
        self.control_enabled = true;
    }

    pub fn resize(&mut self, radius: u16, speed: u16) {
        if ! self.enabled { return; }
        let radius = (radius as i32) << 8;
        let speed = speed as i32;

        self.target_radius = radius;
        self.delta_radius = (radius - self.radius).signum() * speed;
        if ! self.control_enabled {
            self.delta_offset_x = 0;
            self.delta_offset_y = 0;
        }
        self.control_enabled = true;
    }

    pub fn get_target_pos(&self, assets: &GameAssets, player: &Player, enemies: &[super::Enemy]) -> (i32, i32) {
        let game_enemy = if self.enemy_num == u16::MAX {
            None
        } else {
            enemies.iter().find(|e| { e.enemy_num == self.enemy_num })
        };

        if let Some(game_enemy) = game_enemy &&
            let Some(enemy) = assets.store.assets.enemies.get(&game_enemy.enemy_id) &&
            let Some(enemy_anim) = assets.store.assets.animations.get(&enemy.anim_id) {
                let clip = &enemy_anim.clip_rect;
                let target_x = game_enemy.info.x + clip.w/2 + (self.offset_x>>8) as i32 * game_enemy.info.direction.dx();
                let target_y = game_enemy.info.y + clip.h/2 + (self.offset_y>>8) as i32;

                return (target_x, target_y);
            }

        let clip = &assets.char_anim.clip_rect;
        let player_x = player.x + clip.w / 2 + (self.offset_x>>8) as i32 * player.direction.dx();
        let player_y = player.y + clip.h / 2 + (self.offset_y>>8) as i32;

        (player_x, player_y)
    }
}
