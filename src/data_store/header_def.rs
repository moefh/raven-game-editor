const HEADER_TEMPLATE: &str = r###"
#ifndef $<PREFIX>_DATA_H_FILE
#define $<PREFIX>_DATA_H_FILE

#include <stddef.h>
#include <stdint.h>

enum $<PREFIX>_FONT_TYPE {
    $<PREFIX>_FONT_TYPE_FIXED,
    $<PREFIX>_FONT_TYPE_PROP,
};

struct $<PREFIX>_FONT_REF {
    uint16_t type;              // $<PREFIX>_FONT_TYPE_xxx
    union {
        uint16_t fixed_index;   // $<prefix>_fonts[]
        uint16_t prop_index;    // $<prefix>_prop_fonts[]
    };
};

#ifndef $<PREFIX>_SKIP_STRUCTS_MOD

struct $<PREFIX>_MOD_SAMPLE {
    uint32_t len;
    uint32_t loop_start;
    uint32_t loop_len;
    uint8_t  finetune;
    uint8_t  volume;
    uint16_t bits_per_sample;
    union {
        const void *data;
        const int8_t *data8;
        const int16_t *data16;
    };
};

struct $<PREFIX>_MOD_CELL {
    uint8_t  sample;
    uint8_t  note_index;
    uint16_t effect;
};

struct $<PREFIX>_MOD_DATA {
    struct $<PREFIX>_MOD_SAMPLE samples[31];
    uint8_t num_channels;

    uint8_t num_song_positions;
    uint8_t song_positions[128];

    uint8_t num_patterns;
    const struct $<PREFIX>_MOD_CELL *pattern;
};

#endif /* $<PREFIX>_SKIP_STRUCTS_MOD */

#ifndef $<PREFIX>_SKIP_STRUCTS_SFX

struct $<PREFIX>_SFX {
    int32_t len;
    int32_t loop_start;
    int32_t loop_len;
    int32_t bits_per_sample;
    union {
        const void *samples;
        const int8_t *spl8;
        const int16_t *spl16;
    };
};

#endif /* $<PREFIX>_SKIP_STRUCTS_SFX */

#ifndef $<PREFIX>_SKIP_STRUCTS_IMAGE

struct $<PREFIX>_IMAGE {
    int32_t width;
    int32_t height;
    int32_t stride;
    int32_t num_frames;
    int32_t has_mirrors;
    const uint32_t *data;
};

#endif /* $<PREFIX>_SKIP_STRUCTS_IMAGE */

#ifndef $<PREFIX>_SKIP_STRUCTS_PAL_SPRITE

struct $<PREFIX>_PAL_SPRITE {
    int16_t width;
    int16_t height;
    int16_t num_frames;
    uint8_t has_mirrors;
    uint8_t bpp;
    uint8_t palette[16];
    const uint8_t *data;
};

#endif /* $<PREFIX>_SKIP_STRUCTS_PAL_SPRITE */

#ifndef $<PREFIX>_SKIP_STRUCTS_MAP

struct $<PREFIX>_MAP_TILE_CHANGE {
    uint16_t w;
    uint16_t h;
    const uint32_t *tile_bitmap;
    const uint8_t *tiles;
};

struct $<PREFIX>_MAP {
    int16_t w;
    int16_t h;
    uint8_t has_bb_layer;
    uint16_t num_tile_changes;
    uint16_t tileset_index;        // $<prefix>_tilesets[]
    uint16_t tile_animation_index; // $<prefix>_tile_animations[]
    const uint8_t *tiles;
    const struct $<PREFIX>_MAP_TILE_CHANGE *tile_changes;
};

#endif /* $<PREFIX>_SKIP_STRUCTS_MAP */

#ifndef $<PREFIX>_SKIP_STRUCTS_SPRITE_ANIMATION

struct $<PREFIX>_SPRITE_ANIMATION_LOOP {
    uint16_t offset;   // offset into animation frame_indices
    uint16_t length;   // loop data length
    uint8_t dont_loop;
    uint8_t frame_adv;
};

struct $<PREFIX>_SPRITE_ANIMATION_COLLISION {
    uint16_t x;
    uint16_t y;
    uint16_t w;
    uint16_t h;
};

struct $<PREFIX>_SPRITE_ANIMATION {
    const uint8_t *frame_indices;
    uint16_t sprite_index;  // $<prefix>_sprites[]
    struct $<PREFIX>_SPRITE_ANIMATION_COLLISION collision;
    int8_t use_foot_frames;
    int8_t foot_overlap;
    struct $<PREFIX>_SPRITE_ANIMATION_LOOP loops[20];
};

#endif /* $<PREFIX>_SKIP_STRUCTS_SPRITE_ANIMATION */

#ifndef $<PREFIX>_SKIP_STRUCTS_FONT

struct $<PREFIX>_FONT {
    uint8_t width;
    uint8_t height;
    const uint8_t *data;
};

#endif /* $<PREFIX>_SKIP_STRUCTS_FONT */

#ifndef $<PREFIX>_SKIP_STRUCTS_PROP_FONT

struct $<PREFIX>_PROP_FONT {
    uint8_t height;
    const uint8_t *data;
    uint8_t char_width[96];
    uint16_t char_offset[96];
};

#endif /* $<PREFIX>_SKIP_STRUCTS_PROP_FONT */

#ifndef $<PREFIX>_SKIP_STRUCTS_ROOM

enum $<PREFIX>_ROOM_ACTION_TYPE {
   $<PREFIX>_ROOM_ACTION_TYPE_UNKNOWN,
   $<PREFIX>_ROOM_ACTION_TYPE_WAIT_FRAMES,
   $<PREFIX>_ROOM_ACTION_TYPE_WAIT_PLAYER_ANIM_END,
   $<PREFIX>_ROOM_ACTION_TYPE_SET_DARKNESS,
   $<PREFIX>_ROOM_ACTION_TYPE_MOVE_DARKNESS,
   $<PREFIX>_ROOM_ACTION_TYPE_RESIZE_DARKNESS,
   $<PREFIX>_ROOM_ACTION_TYPE_SET_PLAYER_STATE,
   $<PREFIX>_ROOM_ACTION_TYPE_ACTIVATE_EFFECT,
   $<PREFIX>_ROOM_ACTION_TYPE_SET_HUD_ENABLED,
};

enum $<PREFIX>_ROOM_TRIGGER_TYPE {
   $<PREFIX>_ROOM_TRIGGER_TYPE_UNKNOWN,
   $<PREFIX>_ROOM_TRIGGER_TYPE_DOOR,
   $<PREFIX>_ROOM_TRIGGER_TYPE_PLAYER_SPAWN,
   $<PREFIX>_ROOM_TRIGGER_TYPE_ENEMY_SPAWN,
   $<PREFIX>_ROOM_TRIGGER_TYPE_SET_ENEMY_STATE,
   $<PREFIX>_ROOM_TRIGGER_TYPE_REMOVE_ENEMY,
   $<PREFIX>_ROOM_TRIGGER_TYPE_WALL_BUTTON,
   $<PREFIX>_ROOM_TRIGGER_TYPE_DETECTOR_BUTTON,
   $<PREFIX>_ROOM_TRIGGER_TYPE_UNBLOCK_TILES,
   $<PREFIX>_ROOM_TRIGGER_TYPE_DISABLE_TILE_ANIMATION,
   $<PREFIX>_ROOM_TRIGGER_TYPE_CHANGE_TILES,
   $<PREFIX>_ROOM_TRIGGER_TYPE_PLAY_ONE_SHOT_ANIMATION,
   $<PREFIX>_ROOM_TRIGGER_TYPE_START_ANIMATION,
   $<PREFIX>_ROOM_TRIGGER_TYPE_UPDATE_ANIMATION,
   $<PREFIX>_ROOM_TRIGGER_TYPE_CANCEL_ANIMATION,
   $<PREFIX>_ROOM_TRIGGER_TYPE_PLAY_CUTSCENE,
   $<PREFIX>_ROOM_TRIGGER_TYPE_PLAY_SFX,
   $<PREFIX>_ROOM_TRIGGER_TYPE_STOP_SFX,
   $<PREFIX>_ROOM_TRIGGER_TYPE_PLAY_MOD,
   $<PREFIX>_ROOM_TRIGGER_TYPE_UPDATE_MOD,
   $<PREFIX>_ROOM_TRIGGER_TYPE_STOP_MOD,
   $<PREFIX>_ROOM_TRIGGER_TYPE_GET_UPGRADE,
   $<PREFIX>_ROOM_TRIGGER_TYPE_GET_COLLECTABLE,
   $<PREFIX>_ROOM_TRIGGER_TYPE_GET_PICKUP,
   $<PREFIX>_ROOM_TRIGGER_TYPE_DELAY_EFFECT,
   $<PREFIX>_ROOM_TRIGGER_TYPE_SET_EFFECT,
   $<PREFIX>_ROOM_TRIGGER_TYPE_SET_FLAG,
   $<PREFIX>_ROOM_TRIGGER_TYPE_SAVE_GAME,
};

struct $<PREFIX>_ROOM_MAP_INFO {
    uint16_t x;
    uint16_t y;
    uint16_t map_index; // $<prefix>_maps[]
};

struct $<PREFIX>_ROOM_CUTSCENE_ACTION {
    uint16_t type; // enum $<PREFIX>_ROOM_ACTION_TYPE
    union {
        struct {
            uint16_t data0;
            uint16_t data1;
            uint16_t data2;
            uint16_t data3;
            uint16_t data4;
            uint16_t data5;
        } any;
        struct {
            uint8_t num_frames;
        } wait_frames;
        struct {
        } wait_player_anim_end;
        struct {
            uint16_t enemy_num;
            uint16_t radius;
            uint8_t fall_off;
            int8_t off_x;
            int8_t off_y;
        } set_darkness;
        struct {
            int8_t off_x;
            int8_t off_y;
            uint16_t speed;
        } move_darkness;
        struct {
            int16_t radius;
            uint16_t speed;
        } resize_darkness;
        struct {
            uint8_t state;
            uint8_t stop_movement;
        } set_player_state;
        struct {
            uint16_t set_effect_id;
        } activate_effect;
        struct {
            uint16_t enabled;
        } set_hud_enabled;
    };
};

struct RAVEN_ROOM_CUTSCENE {
    uint16_t num_actions;
    const struct RAVEN_ROOM_CUTSCENE_ACTION *actions;
};

struct $<PREFIX>_ROOM_TRIGGER_INFO {
    uint16_t type; // enum $<PREFIX>_ROOM_TRIGGER_TYPE
    uint16_t trigger_id;
    int16_t x;
    int16_t y;
    union {
        struct {
            uint16_t data0;
            uint16_t data1;
            uint16_t data2;
            uint16_t data3;
            uint16_t data4;
            uint16_t data5;
            uint16_t data6;
            uint16_t data7;
        } any;
        struct {
            uint8_t direction;
        } player_spawn;
        struct {
            uint16_t dest_room_index; // $<prefix>_rooms[]
            uint16_t dest_trigger_id;
            uint16_t req_effect_id;
            uint16_t req_flag_id;
            uint16_t deny_flag_id;
        } door;
        struct {
            uint16_t enemy_num;
            uint16_t enemy_index;  // $<prefix>_enemies[]
            uint8_t direction;
            uint16_t effect_id_on_death;
            uint16_t on_effect_id;
            uint16_t req_flag_id;
            uint16_t deny_flag_id;
        } enemy_spawn;
        struct {
            uint16_t enemy_num;
            uint8_t direction;
            uint8_t state;
            uint16_t on_effect_id;
        } set_enemy_state;
        struct {
            uint16_t enemy_num;
            uint16_t on_effect_id;
        } remove_enemy;
        struct {
            uint16_t width;
            uint16_t height;
            uint16_t interact_prompt_id;
            uint16_t deny_prompt_id;
            uint16_t set_effect_id;
            uint16_t req_effect_id;
            uint16_t req_flag_id;
            uint16_t deny_flag_id;
        } wall_button;
        struct {
            uint16_t width;
            uint16_t height;
            uint16_t set_effect_id;
            uint16_t req_effect_id;
            uint16_t req_flag_id;
            uint16_t deny_flag_id;
        } detector_button;
        struct {
            uint16_t width;
            uint16_t height;
            uint16_t on_effect_id;
        } unblock_tiles;
        struct {
            uint16_t width;
            uint16_t height;
            uint16_t on_effect_id;
        } disable_tile_animation;
        struct {
            uint16_t map_index;
            uint16_t tile_change_index;
            uint8_t map_layer;
            uint16_t on_effect_id;
        } change_tiles;
        struct {
            uint16_t anim_index;  // $<prefix>_sprite_animations[]
            uint16_t anim_num;
            uint8_t direction;
            uint8_t layer;
            uint16_t on_effect_id;
            uint16_t set_effect_id;
        } play_one_shot_animation;
        struct {
            uint16_t anim_index;  // $<prefix>_sprite_animations[]
            uint16_t anim_num;
            uint8_t direction;
            uint8_t layer;
            uint8_t loop_index;
            uint8_t loop_frame;
            uint8_t pause;
            uint16_t on_effect_id;
        } start_animation;
        struct {
            uint16_t anim_num;
            uint8_t direction;
            uint8_t layer;
            uint8_t loop_index;
            uint8_t loop_frame;
            uint8_t pause;
            uint8_t hide;
            uint16_t on_effect_id;
        } update_animation;
        struct {
            uint16_t anim_num;
            uint16_t on_effect_id;
        } cancel_animation;
        struct {
            uint16_t cutscene_index;
            uint16_t on_effect_id;
            uint16_t req_flag_id;
            uint16_t deny_flag_id;
        } play_cutscene;
        struct {
            uint16_t sfx_index;  // $<prefix>_sfxs[]
            uint16_t sfx_id;
            uint16_t volume;
            uint16_t pitch_shift;
            uint16_t loop;
            uint16_t on_effect_id;
        } play_sfx;
        struct {
            uint16_t sfx_id;
            uint16_t on_effect_id;
        } stop_sfx;
        struct {
            uint16_t mod_index;  // $<prefix>_mods[]
            uint16_t volume;
            uint8_t loop;
            uint8_t suspend_on_pause;
            uint16_t on_effect_id;
        } play_mod;
        struct {
            uint16_t volume;
            uint8_t pause;
            uint8_t loop;
            uint8_t suspend_on_pause;
            uint16_t on_effect_id;
        } update_mod;
        struct {
            uint16_t on_effect_id;
        } stop_mod;
        struct {
            uint16_t get_upgrade_id;
            uint16_t set_effect_id;
            uint16_t req_effect_id;
            uint16_t req_flag_id;
            uint16_t deny_flag_id;
        } get_upgrade;
        struct {
            uint16_t get_collectable_id;
            uint16_t interact_prompt_id;
            uint16_t set_effect_id;
            uint16_t req_effect_id;
            uint16_t req_flag_id;
            uint16_t deny_flag_id;
        } get_collectable;
        struct {
            uint16_t get_pickup_id;
            uint16_t respawn_delay;
            uint16_t value;
            uint16_t set_effect_id;
            uint16_t req_effect_id;
            uint16_t req_flag_id;
            uint16_t deny_flag_id;
        } get_pickup;
        struct {
            uint16_t set_effect_id;
            uint16_t req_flag_id;
            uint16_t deny_flag_id;
        } on_load_room;
        struct {
            uint16_t set_effect_id;
            uint16_t delay_frames;
            uint16_t on_effect_id;
        } delay_effect;
        struct {
            uint16_t set_effect_id;
            uint16_t on_effect_id;
            uint16_t req_flag_id;
            uint16_t deny_flag_id;
            uint16_t req_upgrade_id;
            uint16_t req_collectable_id;
        } set_effect;
        struct {
            uint16_t set_flag_id;
            uint16_t on_effect_id;
        } set_flag;
        struct {
            uint16_t on_effect_id;
        } save_game;
    };
};

struct $<PREFIX>_ROOM_PARALLAX {
    uint16_t tileset_index;  // $<prefix>_tilesets[]
    uint16_t width;
    uint16_t height;
    const uint8_t *tiles;
};

struct $<PREFIX>_ROOM {
    uint16_t num_maps;
    uint16_t num_triggers;
    uint16_t num_cutscenes;
    const struct $<PREFIX>_ROOM_MAP_INFO *maps;
    const struct $<PREFIX>_ROOM_TRIGGER_INFO *triggers;
    const struct $<PREFIX>_ROOM_CUTSCENE *cutscenes;
    struct $<PREFIX>_ROOM_PARALLAX parallax;
};

#endif /* $<PREFIX>_SKIP_STRUCTS_ROOM */

#ifndef $<PREFIX>_SKIP_STRUCTS_WORLD

struct $<PREFIX>_WORLD_REGION {
    uint8_t x;
    uint8_t y;
    uint8_t width;
    uint8_t height;
    const uint32_t *block_bitmap;
    const uint8_t *blocks;
    const uint16_t *room_indices;
};

struct $<PREFIX>_WORLD {
    uint16_t num_regions;
    const struct $<PREFIX>_WORLD_REGION *regions;
};

#endif /* $<PREFIX>_SKIP_STRUCTS_WORLD */

#ifndef $<PREFIX>_SKIP_STRUCTS_TILE_ANIMATION

struct $<PREFIX>_TILE_ANIMATION_LOOP {
    uint8_t start;
    uint8_t len;
};

struct $<PREFIX>_TILE_ANIMATION {
    uint16_t parent_tileset_index;  // $<prefix>_tilesets[]
    uint16_t anim_tileset_index;    // $<prefix>_tilesets[]
    const struct $<PREFIX>_TILE_ANIMATION_LOOP loops[256];
};

#endif /* $<PREFIX>_SKIP_STRUCTS_TILE_ANIMATION */

#ifndef $<PREFIX>_SKIP_STRUCTS_PLAYER_CHAR

struct $<PREFIX>_PLAYER_CHAR_SUIT {
    uint16_t animation_index;  // $<prefix>_sprite_animations[]
    uint16_t req_upgrade_id;
    uint8_t moveset1_index;
    uint8_t moveset2_index;
    uint8_t moveset3_index;
    uint8_t num_weapon_indices;
    uint8_t weapon_indices[8];
};

struct $<PREFIX>_PLAYER_CHAR_WEAPON {
    uint16_t shoot_anim_index;            // $<prefix>_sprite_animations[]
    uint16_t shoot_sfx_index;             // $<prefix>_sfxs[]
    uint16_t shoot_sfx_volume;            // 8.8 fixpoint
    uint16_t shoot_sfx_pitch_shift;       // 8.8 fixpoint

    uint16_t bullet_anim_index;           // $<prefix>_sprite_animations[]
    uint16_t bullet_hit_anim_index;       // $<prefix>_sprite_animations[]
    uint16_t bullet_hit_sfx_index;        // $<prefix>_sfxs[]
    uint16_t bullet_hit_sfx_volume;       // 8.8 fixpoint
    uint16_t bullet_hit_sfx_pitch_shift;  // 8.8 fixpoint

    uint16_t req_collectable_id;
    uint16_t ammo_pickup_id;
    int8_t crouch_x;
    int8_t crouch_y;
    int8_t bullet_x;
    int8_t bullet_y;
    int16_t bullet_dx;
    int16_t bullet_dy;
    uint16_t damage;
    uint8_t bullet_initial_delay;
    uint8_t bullet_interval;
    uint8_t shoot_anim_len;
};

struct $<PREFIX>_PLAYER_CHAR_MOVESET {
    int16_t dx_accel;
    int16_t dx_floor_friction;
    int16_t dx_air_friction;
    int16_t dx_max;
    int16_t dy_gravity;
    int16_t dy_jump_start;
    int16_t dy_jump_hold;
    int16_t dy_max;
};

struct $<PREFIX>_PLAYER_CHAR {
    struct $<PREFIX>_FONT_REF font;
    uint16_t hud_suits_sprite_index;             // $<prefix>_sprites[]
    uint16_t hud_weapons_sprite_index;           // $<prefix>_sprites[]
    uint16_t hud_health_meter_sprite_index;      // $<prefix>_sprites[]
    uint16_t hud_health_tanks_sprite_index;      // $<prefix>_sprites[]
    uint16_t msg_nintendo_gamepad_sprite_index;  // $<prefix>_sprites[]
    uint16_t msg_keyboard_gamepad_sprite_index;  // $<prefix>_sprites[]
    uint16_t msg_psx_gamepad_sprite_index;       // $<prefix>_sprites[]
    uint16_t msg_xbox_gamepad_sprite_index;      // $<prefix>_sprites[]
    uint16_t health_pickup_id;
    uint16_t num_suits;
    uint16_t num_weapons;
    uint16_t num_movesets;
    const struct $<PREFIX>_PLAYER_CHAR_SUIT *suits;
    const struct $<PREFIX>_PLAYER_CHAR_WEAPON *weapons;
    const struct $<PREFIX>_PLAYER_CHAR_MOVESET *movesets;
};

#endif /* $<PREFIX>_SKIP_STRUCTS_PLAYER_CHAR */

#ifndef $<PREFIX>_SKIP_STRUCTS_ENEMY

struct $<PREFIX>_ENEMY {
    uint16_t type;
    uint16_t anim_index;  // $<prefix>_sprite_animations[]
    uint16_t health;
    uint16_t damage1;
    uint16_t damage2;
};

#endif /* $<PREFIX>_SKIP_STRUCTS_ENEMY */

#ifndef $<PREFIX>_SKIP_STRUCTS_DATA_TABLES

struct $<PREFIX>_TABLE_ITEM {
    uint16_t sprite_index;  // $<prefix>_sprite[]
};

#endif /* $<PREFIX>_SKIP_STRUCTS_DATA_TABLES */

#ifndef $<PREFIX>_SKIP_ROOM_SCRIPT

#ifndef RAVEN_SKIP_ROOM_SCRIPT_FUNCTION_TYPEDEFS
typedef void (*$<prefix>_room_init_function)(uint32_t, void *);
typedef void (*$<prefix>_room_update_function)(void *);
#endif

struct $<PREFIX>_ROOM_SCRIPT {
    $<prefix>_room_init_function init;
    $<prefix>_room_update_function update;
};

#endif /* $<PREFIX>_SKIP_ROOM_SCRIPT */

#ifndef $<PREFIX>_SKIP_STRUCT_GAME_ROOT

struct $<PREFIX>_GAME_ROOT {
    uint16_t save_game_effect_id;
    uint16_t mod_event_effect_id;
    uint16_t player_char_index;
    uint16_t start_world_index;
    uint16_t start_room_index;
};

#endif /* $<PREFIX>_SKIP_STRUCT_GAME_ROOT */

extern const struct $<PREFIX>_FONT $<prefix>_fonts[];
extern const struct $<PREFIX>_PROP_FONT $<prefix>_prop_fonts[];
extern const struct $<PREFIX>_MOD_DATA $<prefix>_mods[];
extern const struct $<PREFIX>_SFX $<prefix>_sfxs[];
extern const struct $<PREFIX>_IMAGE $<prefix>_tilesets[];
extern const struct $<PREFIX>_IMAGE $<prefix>_sprites[];
extern const struct $<PREFIX>_PAL_SPRITE $<prefix>_pal_sprites[];
extern const struct $<PREFIX>_MAP $<prefix>_maps[];
extern const struct $<PREFIX>_SPRITE_ANIMATION $<prefix>_sprite_animations[];
extern const struct $<PREFIX>_TILE_ANIMATION $<prefix>_tile_animations[];
extern const struct $<PREFIX>_ROOM $<prefix>_rooms[];
extern const struct $<PREFIX>_PLAYER_CHAR $<prefix>_player_chars[];
extern const struct $<PREFIX>_ENEMY $<prefix>_enemies[];
extern const struct $<PREFIX>_TABLE_ITEM $<prefix>_table_upgrades[];
extern const struct $<PREFIX>_TABLE_ITEM $<prefix>_table_collectables[];
extern const struct $<PREFIX>_TABLE_ITEM $<prefix>_table_pickups[];
extern const char *$<prefix>_table_interact_prompts[];

#if $<PREFIX>_ADD_ROOM_SCRIPTS
extern const struct $<PREFIX>_ROOM_SCRIPT *$<prefix>_room_script_table[];
#endif /* $<PREFIX>_ADD_ROOM_SCRIPTS */

#endif /* $<PREFIX>_DATA_H_FILE */
"###;

use std::sync::LazyLock;
use std::collections::HashMap;

#[derive(Default)]
pub struct VarReplacer {
    vars: HashMap<String, String>,
    default_value: String,
}

impl VarReplacer {
    pub fn new() -> Self {
        VarReplacer {
            vars: HashMap::new(),
            default_value: String::new(),
        }
    }

    pub fn add_var(&mut self, name: impl AsRef<str>, value: String) {
        self.vars.insert(name.as_ref().to_owned(), value);
    }

    pub fn replace(&self, template: &str) -> String {
        static RE_VAR: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"\$<([A-Za-z0-9_]+)>").unwrap());
        RE_VAR.replace_all(template, self).into_owned()
    }
}

impl regex::Replacer for &VarReplacer {
    fn replace_append(&mut self, caps: &regex::Captures<'_>, dst: &mut String) {
        dst.push_str(self.vars.get(&caps[1]).unwrap_or(&self.default_value));
    }
}

pub fn write_header_def(prefix: &str) -> std::io::Result<String> {
    let mut repl = VarReplacer::new();

    let mut prefix_lower = String::from(prefix);
    prefix_lower.make_ascii_lowercase();
    repl.add_var("prefix", prefix_lower);

    let mut prefix_upper = String::from(prefix);
    prefix_upper.make_ascii_uppercase();
    repl.add_var("PREFIX", prefix_upper);

    let header = repl.replace(&HEADER_TEMPLATE[1..]);  // remove initial newline
    Ok(header)
}
