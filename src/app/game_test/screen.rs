use core::fmt::NumBuffer;

use crate::image::{
    colors,
    ImageCollection,
    DynamicImage,
};
use crate::data_store::{
    DataStore,
    Tileset,
    MapData,
    Font,
    RoomTriggerType,
    RoomTriggerAnimationLayer,
};

use super::{
    get_trigger_prompt_button,
    MENU_TITLE,
    MENU_PAUSE,
    GameMenu,
    GameAssets,
    GameAssetFont,
    GameTestStateData,
    RoomPosition,
    RoomSize,
    DarknessState,
    DarknessShape,
    MapLayer,
    Player,
    Enemy,
    Bullet,
    EffectDisplay,
    Direction,
    Animation,
    CollisionRect,
    Hud,
};
use super::super::editors::{
    get_animated_tile,
};

pub struct RenderInfo<'a> {
    pub store: &'a DataStore,
    pub state: &'a GameTestStateData,
    pub menu_font: &'a Font,
}

impl<'a> RenderInfo<'a> {
    pub fn load(state: &'a GameTestStateData, store: &'a DataStore) -> Option<RenderInfo<'a>> {
        let menu_font = store.game_info.menu_font_id.and_then(|id| store.assets.fonts.get(&id))?;
        Some(RenderInfo {
            store,
            state,
            menu_font,
        })
    }
}

pub struct RenderGameRunInfo<'a> {
    pub room_size: RoomSize,
    pub hud_height: i32,
    pub map_animation_step: u32,
    pub hud: &'a Hud,
    pub assets: &'a GameAssets<'a>,
    pub state: &'a GameTestStateData,
    pub player: &'a Player,
    pub darkness: &'a DarknessState,
    pub enemies: &'a [Enemy],
    pub bullets: &'a [Bullet],
    pub fx_display: &'a [EffectDisplay],
}

pub struct GameScreen {
    pub framebuffer: DynamicImage,
    scratch: Vec<u8>,
}

impl GameScreen {
    pub fn new(width: u32, height: u32) -> Self {
        GameScreen {
            framebuffer: DynamicImage::new(width, height, 1),
            scratch: vec![0x00; width as usize * height as usize],
        }
    }

    fn width(&self) -> i32 {
        self.framebuffer.pixels.width as i32
    }

    fn height(&self) -> i32 {
        self.framebuffer.pixels.height as i32
    }

    pub fn clear(&mut self, color: u8) {
        self.framebuffer.data_mut().fill(color);
    }

    pub fn save_to_scratch(&mut self) {
        self.scratch.copy_from_slice(self.framebuffer.data());
    }

    pub fn darken_from_scratch(&mut self, level: u8) {
        match level {
            3 => {
                self.framebuffer.data_mut().copy_from_slice(&self.scratch);
            }
            2 => {
                let screen = self.framebuffer.data_mut();
                for (i, c) in self.scratch.iter().enumerate() {
                    screen[i] = (c >> 1) & 0x5b;
                }
            }
            1 => {
                let screen = self.framebuffer.data_mut();
                for (i, c) in self.scratch.iter().enumerate() {
                    screen[i] = (c >> 2) & 0x09;
                }
            }
            _ => {
                self.clear(0);
            }
        }
    }

    fn fill_screen_to(&mut self, start: usize, end: usize, color: u8) {
        let screen = self.framebuffer.data_mut();
        screen[start..end].fill(color);
    }

    fn fill_screen_len(&mut self, start: usize, len: usize, color: u8) {
        let screen = self.framebuffer.data_mut();
        screen[start..start+len].fill(color);
    }

    fn draw_image<I: ImageCollection>(&mut self, image: &I, image_num: u32, x: i32, y: i32, transparent: bool) {
        let w = image.width() as i32;
        let h = image.height() as i32;
        let screen_w = self.width();
        let screen_h = self.height();
        if x < -w || y < -h || x >= screen_w || y >= screen_h { return; }

        let sstride = image.width() as usize;
        let dstride = screen_w as usize;

        let (sx, dx, sw) = if x < 0 { (x.unsigned_abs() as usize, 0, (w+x) as usize) } else { (0, x as usize, w as usize) };
        let (sy, dy, sh) = if y < 0 { (y.unsigned_abs() as usize, 0, (h+y) as usize) } else { (0, y as usize, h as usize) };

        let sw = if dx+sw > screen_w as usize { screen_w as usize - dx } else { sw };
        let sh = if dy+sh > screen_h as usize { screen_h as usize - dy } else { sh };

        let src = image.item_data(image_num);
        let dest = self.framebuffer.data_mut();
        if transparent {
            for line in 0..sh {
                let sstart = (sy + line) * sstride + sx;
                let dstart = (dy + line) * dstride + dx;
                for x in 0..sw {
                    let p = src[sstart+x];
                    if p != colors::TRANSPARENT {
                        dest[dstart+x] = p;
                    }
                }
            }
        } else {
            for line in 0..sh {
                let sstart = (sy + line) * sstride + sx;
                let dstart = (dy + line) * dstride + dx;
                dest[dstart..dstart+sw].copy_from_slice(&src[sstart..sstart+sw]);
            }
        }
    }

    fn draw_image_mirror<I: ImageCollection>(&mut self, image: &I, image_num: u32, x: i32, y: i32, transparent: bool) {
        let w = image.width() as i32;
        let h = image.height() as i32;
        let screen_w = self.width();
        let screen_h = self.height();
        if x < -w || y < -h || x >= screen_w || y >= screen_h { return; }

        let sstride = image.width() as usize;
        let dstride = screen_w as usize;

        let (sx, dx, sw) = if x < 0 { (x.unsigned_abs() as usize, 0, (w+x) as usize) } else { (0, x as usize, w as usize) };
        let (sy, dy, sh) = if y < 0 { (y.unsigned_abs() as usize, 0, (h+y) as usize) } else { (0, y as usize, h as usize) };

        let sw = if dx+sw > screen_w as usize { screen_w as usize - dx } else { sw };
        let sh = if dy+sh > screen_h as usize { screen_h as usize - dy } else { sh };

        let mirror = (image.width() - 1) as usize;
        let src = image.item_data(image_num);
        let dest = self.framebuffer.data_mut();
        if transparent {
            for line in 0..sh {
                let sstart = (sy + line) * sstride;
                let dstart = (dy + line) * dstride + dx;
                for x in 0..sw {
                    let p = src[sstart+mirror-(sx+x)];
                    if p != colors::TRANSPARENT {
                        dest[dstart+x] = p;
                    }
                }
            }
        } else {
            for line in 0..sh {
                let sstart = (sy + line) * sstride;
                let dstart = (dy + line) * dstride + dx;
                for x in 0..sw {
                    dest[dstart+x] = src[sstart+mirror-(sx+x)]
                }
            }
        }
    }

    fn draw_image_mask<I: ImageCollection>(&mut self, image: &I, image_num: u32, x: i32, y: i32, color: u8) {
        let w = image.width() as i32;
        let h = image.height() as i32;
        if x < -w || y < -h { return; }

        let sstride = image.width() as usize;
        let dstride = self.width() as usize;

        let (sx, dx, sw) = if x < 0 { (x.unsigned_abs() as usize, 0, (w+x) as usize) } else { (0, x as usize, w as usize) };
        let (sy, dy, sh) = if y < 0 { (y.unsigned_abs() as usize, 0, (h+y) as usize) } else { (0, y as usize, h as usize) };

        let src = image.item_data(image_num);
        let dest = self.framebuffer.data_mut();
        for line in 0..sh {
            let sstart = (sy + line) * sstride + sx;
            let dstart = (dy + line) * dstride + dx;
            for x in 0..sw {
                if src[sstart+x] != colors::TRANSPARENT {
                    dest[dstart+x] = color;
                }
            }
        }
    }

    fn draw_image_mask_mirror<I: ImageCollection>(&mut self, image: &I, image_num: u32, x: i32, y: i32, color: u8) {
        let w = image.width() as i32;
        let h = image.height() as i32;
        if x < -w || y < -h { return; }

        let sstride = image.width() as usize;
        let dstride = self.width() as usize;

        let (sx, dx, sw) = if x < 0 { (x.unsigned_abs() as usize, 0, (w+x) as usize) } else { (0, x as usize, w as usize) };
        let (sy, dy, sh) = if y < 0 { (y.unsigned_abs() as usize, 0, (h+y) as usize) } else { (0, y as usize, h as usize) };

        let mirror = (image.width() - 1) as usize;
        let src = image.item_data(image_num);
        let dest = self.framebuffer.data_mut();
        for line in 0..sh {
            let sstart = (sy + line) * sstride;
            let dstart = (dy + line) * dstride + dx;
            for x in 0..sw {
                if src[sstart+mirror-(sx+x)] != colors::TRANSPARENT {
                    dest[dstart+x] = color;
                }
            }
        }
    }

    fn get_animation_tile(&self, x: u32, y: u32, info: &RenderGameRunInfo) -> u8 {
        if x >= info.state.run.room.width || y >= info.state.run.room.height { return MapData::NO_TILE; }

        let anim = info.state.run.room.fx[(y * info.state.run.room.width + x) as usize] >> 4;
        if anim == 0x0f {
            MapData::NO_TILE
        } else {
            anim
        }
    }

    fn calc_parallax_pos(&self, info: &RenderGameRunInfo) -> RoomPosition {
        if info.assets.room.parallax.width == 0 || info.assets.room.parallax.height == 0 {
            return RoomPosition::new(0, 0);
        }
        let draw_width = self.width();
        let draw_height = self.height() - info.hud_height;
        let room_w = info.room_size.width as i32 - draw_width;
        let room_h = info.room_size.height as i32 - draw_height;
        let para_x = if room_w <= 0 { 0 } else {
            info.state.run.room_x * (info.assets.room.parallax.width as i32 * Tileset::TILE_SIZE as i32 - draw_width) / room_w
        };
        let para_y = if room_h <= 0 { 0 } else {
            info.state.run.room_y * (info.assets.room.parallax.height as i32 * Tileset::TILE_SIZE as i32 - draw_height) / room_h
        };
        RoomPosition::new(para_x, para_y)
    }

    fn draw_room_parallax_tiles(&mut self, info: &RenderGameRunInfo) {
        let pos = self.calc_parallax_pos(info);
        if let Some(tileset) = info.assets.room.parallax.tileset_id.and_then(|id| info.assets.store.assets.tilesets.get(&id)) {
            for y in 0..info.assets.room.parallax.height {
                for x in 0..info.assets.room.parallax.width {
                    let tile = info.assets.room.parallax.tiles[(y * info.assets.room.parallax.width + x) as usize];
                    if (tile as u32) < tileset.num_tiles {
                        let x = (x * Tileset::TILE_SIZE) as i32 - pos.x;
                        let y = (y * Tileset::TILE_SIZE) as i32 - pos.y + info.hud_height;
                        self.draw_image(tileset, tile as u32, x, y, false);
                    }
                }
            }
        }
    }

    fn draw_room_map_tiles(&mut self, info: &RenderGameRunInfo, layer_tiles: &[u8], layer: MapLayer) {
        let room_w = info.state.run.room.width;
        for room_map in info.assets.room.maps.iter() {
            if let Some(map_data) = info.assets.store.assets.maps.get(&room_map.map_id) &&
                let Some(tileset) = info.assets.store.assets.tilesets.get(&map_data.tileset_id) {
                    let tile_anim = map_data.tile_anim_id.and_then(|id| info.assets.store.assets.tile_anims.get(&id));
                    let anim_tileset = tile_anim.and_then(|t| info.assets.store.assets.tilesets.get(&t.anim_tileset_id));
                    if layer == MapLayer::Background2 && ! map_data.has_bb { continue; }
                    for y in 0..map_data.height {
                        for x in 0..map_data.width {
                            let tile_x = room_map.x as u32 + x;
                            let tile_y = room_map.y as u32 + y;
                            let tile = layer_tiles[(tile_y * room_w + tile_x) as usize];
                            let (tile, tileset) = if let Some(new_tile) = get_animated_tile(
                                tile,
                                layer,
                                self.get_animation_tile(x, y, info),
                                tile_anim,
                                info.map_animation_step
                            ) {
                                if let Some(anim_tileset) = anim_tileset {
                                    (new_tile, anim_tileset)
                                } else {
                                    (new_tile, tileset)
                                }
                            } else {
                                (tile, tileset)
                            };
                            if (tile as u32) < tileset.num_tiles {
                                self.draw_image(
                                    tileset,
                                    tile as u32,
                                    (tile_x * Tileset::TILE_SIZE) as i32 - info.state.run.room_x,
                                    (tile_y * Tileset::TILE_SIZE) as i32 - info.state.run.room_y + info.hud_height,
                                    true,
                                );
                            }
                        }
                    }
                }
        }
    }

    fn draw_room_bg(&mut self, info: &RenderGameRunInfo) {
        self.draw_room_parallax_tiles(info);
        self.draw_room_map_tiles(info, &info.state.run.room.bb, MapLayer::Background2);
        self.draw_room_map_tiles(info, &info.state.run.room.bg, MapLayer::Background);
    }

    fn draw_room_fg(&mut self, info: &RenderGameRunInfo) {
        self.draw_room_map_tiles(info, &info.state.run.room.fg, MapLayer::Foreground);
    }

    fn draw_sprite<I: ImageCollection>(
        &mut self,
        image: &I,
        frame: u32,
        x: i32,
        y: i32,
        direction: Direction,
        transparent: bool,
    ) {
        match direction {
            Direction::Left => {
                self.draw_image_mirror(image, frame, x, y, transparent);
            }
            Direction::Right => {
                self.draw_image(image, frame, x, y, transparent);
            }
        }
    }

    fn draw_sprite_mask<I: ImageCollection>(
        &mut self,
        image: &I,
        frame: u32,
        x: i32,
        y: i32,
        direction: Direction,
        color: u8,
    ) {
        match direction {
            Direction::Left => {
                self.draw_image_mask_mirror(image, frame, x, y, color);
            }
            Direction::Right => {
                self.draw_image_mask(image, frame, x, y, color);
            }
        }
    }

    fn draw_room_sprite<I: ImageCollection>(
        &mut self,
        image: &I,
        frame: u32,
        x: i32,
        y: i32,
        direction: Direction,
        info: &RenderGameRunInfo,
    ) {
        match direction {
            Direction::Left => {
                self.draw_image_mirror(
                    image,
                    frame,
                    x - info.state.run.room_x,
                    y - info.state.run.room_y + info.hud_height,
                    true
                );
            }
            Direction::Right => {
                self.draw_image(
                    image,
                    frame,
                    x - info.state.run.room_x,
                    y - info.state.run.room_y + info.hud_height,
                    true
                );
            }
        }
    }

    fn draw_room_anim(
        &mut self,
        anim: &Animation,
        x: i32,
        y: i32,
        direction: Direction,
        info: &RenderGameRunInfo,
    ) {
        if let Some(draw) = anim.get_draw_info(
            info.assets.store,
            x - info.state.run.room_x,
            y - info.state.run.room_y + info.hud_height,
            direction,
        ) {
            self.draw_sprite(draw.sprite, draw.frame, draw.x, draw.y, direction, true);
        }
    }

    fn draw_room_anim_mask(
        &mut self,
        anim: &Animation,
        x: i32,
        y: i32,
        direction: Direction,
        color: u8,
        info: &RenderGameRunInfo,
    ) {
        if let Some(draw) = anim.get_draw_info(
            info.assets.store,
            x - info.state.run.room_x,
            y - info.state.run.room_y + info.hud_height,
            direction,
        ) {
            self.draw_sprite_mask(draw.sprite, draw.frame, draw.x, draw.y, direction, color);
        }
    }

    fn draw_player(&mut self, info: &RenderGameRunInfo) {
        let x = info.player.x;
        let y = info.player.y;
        let dir = info.player.direction;

        if info.player.damage_frames_left > Player::NUM_DAMAGE_FRAMES_BLINK {
            self.draw_room_anim_mask(&info.player.char_anim, x, y, dir, 0x07, info);
        } else if (info.player.damage_frames_left & 1) == 0 {
            self.draw_room_anim(&info.player.char_anim, x, y, dir, info);
        }
    }

    fn draw_player_weapon(&mut self, info: &RenderGameRunInfo) {
        if ! info.player.draw_weapon { return; }
        let x = info.player.x;
        let y = info.player.y;
        let dir = info.player.direction;
        if info.player.damage_frames_left > Player::NUM_DAMAGE_FRAMES_BLINK {
            self.draw_room_anim_mask(&info.player.weapon_anim, x, y, dir, 0x07, info);
        } else if (info.player.damage_frames_left & 1) == 0 {
            self.draw_room_anim(&info.player.weapon_anim, x, y, dir, info);
        }
    }

    fn draw_bullets(&mut self, info: &RenderGameRunInfo) {
        for bullet in info.bullets {
            self.draw_room_anim(
                &bullet.anim,
                bullet.x>>8,
                bullet.y>>8,
                Direction::from_dx(bullet.dx),
                info,
            );
        }
    }

    fn draw_enemies(&mut self, info: &RenderGameRunInfo) {
        for enemy in info.enemies {
            let x = enemy.info.x + enemy.info.draw_off_x;
            let y = enemy.info.y + enemy.info.draw_off_y;
            if enemy.info.health != 0 && enemy.info.damage_frames_left != 0 {
                self.draw_room_anim_mask(&enemy.info.anim, x, y, enemy.info.direction, 0x07, info);
            } else {
                self.draw_room_anim(&enemy.info.anim, x, y, enemy.info.direction, info);
            }
        }
    }

    fn draw_room_triggers(&mut self, info: &RenderGameRunInfo) {
        for trigger in &info.assets.room.triggers {
            match trigger.trigger_type {
                RoomTriggerType::GetUpgrade {
                    get_upgrade_id,
                    req_effect_id,
                    req_flag_id,
                    deny_flag_id,
                    ..
                } => {
                    let reqs_ok = info.state.run.meets_flag_reqs(req_flag_id, deny_flag_id) &&
                        info.state.run.meets_effect_req(req_effect_id);
                    if reqs_ok &&
                        ! info.state.run.is_upgrade_set(get_upgrade_id) &&
                        let Some(item) = info.assets.store.tables.upgrade.items.get(get_upgrade_id as usize) &&
                        let Some(sprite) = info.assets.store.assets.sprites.get(&item.sprite_id) {
                            self.draw_room_sprite(sprite, 0, trigger.x as i32, trigger.y as i32, Direction::Right, info);
                        }
                }

                RoomTriggerType::GetCollectable {
                    get_collectable_id,
                    req_effect_id,
                    req_flag_id,
                    deny_flag_id,
                    ..
                } => {
                    let reqs_ok = info.state.run.meets_flag_reqs(req_flag_id, deny_flag_id) &&
                        info.state.run.meets_effect_req(req_effect_id);
                    if reqs_ok &&
                        ! info.state.run.is_collectable_set(get_collectable_id) &&
                        let Some(item) = info.assets.store.tables.collectable.items.get(get_collectable_id as usize) &&
                        let Some(sprite) = info.assets.store.assets.sprites.get(&item.sprite_id) {
                            self.draw_room_sprite(sprite, 0, trigger.x as i32, trigger.y as i32, Direction::Right, info);
                        }
                }

                RoomTriggerType::GetPickup {
                    get_pickup_id,
                    req_effect_id,
                    req_flag_id,
                    deny_flag_id,
                    ..
                } => {
                    let reqs_ok = info.state.run.meets_flag_reqs(req_flag_id, deny_flag_id) &&
                        info.state.run.meets_effect_req(req_effect_id);
                    if reqs_ok &&
                        info.state.run.acquired_pickups.get(&trigger.trigger_id).unwrap_or(&u16::MAX) == &0 &&
                        let Some(item) = info.assets.store.tables.pickup.items.get(get_pickup_id as usize) &&
                        let Some(sprite) = info.assets.store.assets.sprites.get(&item.sprite_id) {
                            self.draw_room_sprite(sprite, 0, trigger.x as i32, trigger.y as i32, Direction::Right, info);
                        }
                }

                _ => {}
            }
        }
    }

    fn draw_text(&mut self, font: &GameAssetFont, x: i32, y: i32, text: &str, color: u8) -> i32{
        let mut x = x;
        for ch in text.bytes() {
            let n = GameAssetFont::char_index(ch) as u32;
            match font {
                GameAssetFont::Fixed(font) => {
                    self.draw_image_mask(*font, n, x, y, color);
                }
                GameAssetFont::Prop(font) => {
                    self.draw_image_mask(*font, n, x, y, color);
                    x += 1;
                }
            }
            x += font.char_width(ch);
        }
        x
    }

    fn draw_room_trigger_prompt(&mut self, prompt_id: u16, rect: &CollisionRect, info: &RenderGameRunInfo) {
        let player_anim = info.assets.char_anim;
        let player_rect = CollisionRect::new(info.player.x, info.player.y, player_anim.clip_rect.w, player_anim.clip_rect.h);
        if player_rect.intersects_rect(rect) &&
           let Some(prompt) = info.assets.store.tables.interact_prompt.items.get(prompt_id as usize) {
               let font = &info.assets.prompt_font;
               let (button, text) = get_trigger_prompt_button(&prompt.value);
               let text_width = font.text_width(text);
               let font_height = font.height();
               let x = rect.x - text_width/2 - info.state.run.room_x;
               let y = rect.y - 6 - font_height - info.state.run.room_y + info.hud_height;

               let x = if let Some(button) = button {
                   let sprite = info.assets.gamepad_sprite;
                   let sprite_x = x - sprite.width as i32 / 2 - 3;
                   let sprite_y = y - sprite.height as i32 / 2 + font_height/2;
                   self.draw_image(sprite, button, sprite_x, sprite_y, true);
                   x + sprite.width as i32 / 2 + 3
               } else {
                   x
               };

               for iy in -1..=1 {
                   for ix in -1..=1 {
                       if ix != 0 || iy != 0 {
                           self.draw_text(font, x + ix, y + iy, text, 0);
                       }
                   }
               }
               self.draw_text(font, x, y, text, 0xff);
           }
    }

    fn draw_room_trigger_prompts(&mut self, info: &RenderGameRunInfo) {
        for trigger in &info.assets.room.triggers {
            match trigger.trigger_type {
                RoomTriggerType::WallButton {
                    width,
                    height,
                    interact_prompt_id,
                    deny_prompt_id,
                    set_effect_id,
                    req_effect_id,
                    req_flag_id,
                    deny_flag_id,
                    ..
                } => {
                    if ! info.state.run.is_effect_activated(set_effect_id) {
                        let has_reqs = info.state.run.meets_flag_reqs(req_flag_id, deny_flag_id) &&
                            info.state.run.meets_effect_req(req_effect_id);
                        let rect = CollisionRect {
                            x: trigger.x as i32,
                            y: trigger.y as i32,
                            w: width as i32,
                            h: height as i32,
                        };
                        let prompt_id = if has_reqs { interact_prompt_id } else { deny_prompt_id };
                        self.draw_room_trigger_prompt(prompt_id, &rect, info);
                    }
                }

                RoomTriggerType::GetCollectable {
                    interact_prompt_id,
                    get_collectable_id,
                    req_flag_id,
                    deny_flag_id,
                    ..
                } => {
                    let has_flag_requirements = info.state.run.meets_flag_reqs(req_flag_id, deny_flag_id);
                    if has_flag_requirements &&
                        ! info.state.run.is_collectable_set(get_collectable_id) &&
                        let Some(item) = info.assets.store.tables.collectable.items.get(get_collectable_id as usize) &&
                        let Some(sprite) = info.assets.store.assets.sprites.get(&item.sprite_id) {
                            let rect = CollisionRect {
                                x: trigger.x as i32,
                                y: trigger.y as i32,
                                w: sprite.width as i32,
                                h: sprite.height as i32,
                            };
                            self.draw_room_trigger_prompt(interact_prompt_id, &rect, info);
                        }
                }

                _ => {}
            }
        }
    }

    fn draw_fx_display(&mut self, info: &RenderGameRunInfo, layer: RoomTriggerAnimationLayer) {
        for fx_display in info.fx_display {
            if fx_display.layer == layer {
                self.draw_room_anim(
                    &fx_display.anim,
                    fx_display.x,
                    fx_display.y,
                    fx_display.direction,
                    info,
                );
            }
        }
    }

    fn draw_hud(&mut self, info: &RenderGameRunInfo) {
        let screen_w = self.width();
        let hud_fill_len = (info.hud_height * screen_w) as usize;
        self.framebuffer.data_mut()[..hud_fill_len].fill(0);
        if ! info.state.run.hud_disabled {
            let energy_x = 2;
            let energy_y = 0;
            let cup_amount = (info.player.health & 0x7f) as i32;
            let num_cups = (info.player.health >> 7) as i32;
            let max_cups = (info.player.max_health >> 7).saturating_sub(1) as i32;
            let (cup_amount, num_cups) = if cup_amount != 0 || num_cups == 0 { (cup_amount, num_cups) } else {
                (0x7f, num_cups-1)
            };

            // meter cup
            if let Some(sprite) = info.hud.health_meter_sprite(info.assets) {
                if cup_amount != 0 {
                    let bar_h = ((cup_amount + 1) >> 3).clamp(1, 16);
                    let bar_y = 8 + 16 - bar_h;
                    let fb_width = self.width();
                    for y in bar_y..24 {
                        let pos = ((energy_y+y) * fb_width + energy_x) as usize;
                        self.fill_screen_len(pos, 32, 0x07);
                    }
                }
                self.draw_image(sprite, 0, energy_x, energy_y, true);
            }

            // tank cups
            if let Some(sprite) = info.hud.health_tanks_sprite(info.assets) {
                for cup in 0..max_cups {
                    let x = 32 + 16 * (cup / 2) + energy_x + 2;
                    let y = 16 - 10 * (cup % 2) + energy_y;
                    let frame = if cup < num_cups { 1 } else { 0 };
                    self.draw_image(sprite, frame, x, y, false);
                }
            }

            if let Some(suit) = info.assets.player_char.suits.get(info.player.suit_index) {
                // weapon
                if let Some(sprite) = info.assets.store.assets.sprites.get(&info.assets.player_char.hud_weapons_sprite_id) {
                    let weapon_index = suit.weapon_indices.get(info.player.suit_weapon_index);
                    let x = screen_w - 64 - 4;
                    let y = 0;
                    self.draw_image(sprite, weapon_index.map(|&i| i as u32 + 1).unwrap_or(0), x, y, false);
                    if let Some(weapon) = weapon_index.and_then(|&i| info.assets.player_char.weapons.get(i as usize)) &&
                        let Some(ammo) = weapon_index.and_then(|&i| info.player.ammo.get(i as usize)) &&
                        weapon.bullet.ammo_pickup_id != u16::MAX {
                            let ammo_font = info.assets.hud_font;
                            let mut ammo_text_buf = NumBuffer::new();
                            let ammo_text = ammo.format_into(&mut ammo_text_buf);
                            let ammo_x = x + 28 - ammo_font.width as i32 * ammo_text.len() as i32;
                            let ammo_y = y + 20;
                            self.draw_text(&GameAssetFont::from_fixed_font(ammo_font), ammo_x, ammo_y, ammo_text, 0xff);
                        }
                }

                // suit
                if let Some(sprite) = info.assets.store.assets.sprites.get(&info.assets.player_char.hud_suits_sprite_id) {
                    let x = screen_w - 32 - 4;
                    let y = 0;
                    self.draw_image(sprite, info.player.suit_index as u32, x, y, false);
                }
            }
        }
    }

    fn draw_room_darkness_black_outside(&mut self, shape: &DarknessShape, x: i32, y: i32, color: u8, info: &RenderGameRunInfo) {
        let shape_x = x - shape.num_rows as i32 / 2 - info.state.run.room_x;
        let shape_y = y - shape.num_rows as i32 / 2 - info.state.run.room_y + info.hud_height;

        let screen_w = self.width() as usize;
        let screen_h = self.height() as usize;
        if shape_y > info.hud_height {
            self.fill_screen_len(
                info.hud_height as usize * screen_w,
                (shape_y - info.hud_height) as usize * screen_w,
                color,
            );
        }
        if ((shape_y + shape.num_rows as i32) as usize) < screen_h {
            self.fill_screen_to(
                (shape_y + shape.num_rows as i32) as usize * screen_w,
                screen_h * screen_w,
                color,
            );
        }
        for (y, row) in shape.rows.iter().enumerate().take(shape.num_rows) {
            if y as i32 + shape_y < 0 || (y as i32 + shape_y) as usize >= screen_h { continue; }
            let y = (y as i32 + shape_y) as usize;
            let xs = row.xs as i32 + shape_x;
            let xe = row.xe as i32 + shape_x;
            if xs > 0 {
                self.fill_screen_len(y*screen_w, xs as usize, color);
            }
            if xe >= 0 && (xe as usize) < screen_w {
                self.fill_screen_len(y*screen_w + xe as usize, screen_w - xe as usize, color);
            }
        }
    }

    fn draw_darkness(&mut self, info: &RenderGameRunInfo) {
        if ! info.darkness.enabled { return; }

        if info.darkness.radius>>8 == 0 {
            let screen_w = self.width() as usize;
            let screen_h = self.height() as usize;
            self.fill_screen_to(info.hud_height as usize * screen_w, screen_w*screen_h, 0);
            return;
        }

        let (x, y) = info.darkness.get_target_pos(info.assets, info.player, info.enemies);

        if info.darkness.fall_off != 0 {
            // TODO: darken edges
            self.draw_room_darkness_black_outside(&info.darkness.shape[2], x, y, 0, info);
        } else {
            self.draw_room_darkness_black_outside(&info.darkness.shape[0], x, y, 0, info);
        }
    }

    pub fn render_game(&mut self, info: &RenderGameRunInfo) {
        self.framebuffer.data_mut().fill(0);
        self.draw_room_bg(info);
        self.draw_player(info);
        self.draw_room_triggers(info);
        self.draw_bullets(info);
        self.draw_fx_display(info, RoomTriggerAnimationLayer::Background);
        self.draw_player_weapon(info);
        self.draw_enemies(info);
        self.draw_room_fg(info);
        self.draw_fx_display(info, RoomTriggerAnimationLayer::Foreground);
        self.draw_darkness(info);
        self.draw_fx_display(info, RoomTriggerAnimationLayer::Darkness);
        self.draw_room_trigger_prompts(info);
        self.draw_hud(info);
    }

    fn draw_hline(&mut self, x: i32, y: i32, w: i32, color: u8) {
        let screen_w = self.width();
        let start = (y * screen_w + x) as usize;
        self.fill_screen_len(start, w as usize, color);
    }

    fn draw_menu(&mut self, menu: &GameMenu, cur_option: u8, font: &Font) {
        if menu.width < 2 || menu.height < 2 { return; }
        let screen_w = self.width();
        let screen_h = self.height();
        let x = (screen_w - menu.width) / 2;
        let y = menu.top + (screen_h - menu.height - menu.top) / 2;
        if x < 0 || x + menu.width > screen_w || y < 0 || y + menu.height > screen_h { return; }

        for i in 0..menu.height-2 {
            let y = y + i + 1;
            self.draw_hline(x, y, 1, 0xff);
            self.draw_hline(x+menu.width-1, y, 1, 0xff);
            let color = if i >= 4 && cur_option as i32 == (i - 4) / 12 { 0x89 } else { 0 };
            self.draw_hline(x+1, y, menu.width-2, color);
        }
        self.draw_hline(x, y, menu.width, 0xff);
        self.draw_hline(x, y+menu.height-1, menu.width, 0xff);

        let font_w = font.width as i32;
        let font = GameAssetFont::Fixed(font);
        for (item_num, item_text) in menu.items.iter().enumerate() {
            let x = (screen_w - item_text.len() as i32 * font_w) / 2 + 1;
            let y = y + 8 + 12*item_num as i32;
            self.draw_text(&font, x, y, item_text, 0xff);
        }
    }

    pub fn render_title(&mut self, info: &RenderInfo) {
        self.framebuffer.data_mut().fill(0);
        if let Some(pal_sprite) = info.store.game_info.title_pal_sprite_id.and_then(|id| {
            info.store.assets.pal_sprites.get(&id)
        }) {
            let menu = MENU_TITLE;
            let x = (self.width() - pal_sprite.width as i32) / 2;
            let y = (self.height() - pal_sprite.height as i32 - menu.top) / 2;
            self.draw_image(pal_sprite, 0, x, y, true);
            self.draw_menu(&menu, info.state.title.menu_item, info.menu_font);
        }
    }

    pub fn render_pause(&mut self, info: &RenderInfo) {
        self.darken_from_scratch(2);
        let menu = MENU_PAUSE;
        self.draw_menu(&menu, info.state.pause.menu_item, info.menu_font);
    }

    pub fn render_fade(&mut self, level: u8) {
        self.darken_from_scratch(level);
    }
}
