use crate::data_store::{
    DataStore,
    RoomCutscene,
    RoomCutsceneActionType,
};

use super::{
    GameAssets,
    GameRunnerState,
    GameRunnerAction,
    Player,
    PlayerState,
    Enemy,
    DarknessState,
};

struct ActionData<'a> {
    assets: &'a GameAssets<'a>,
    //store: &'a DataStore,
    state: &'a mut GameRunnerState,
    player: &'a mut Player,
    //enemies: &'a mut Vec<Enemy>,
    darkness: &'a mut DarknessState,
}

pub struct CutsceneState {
    pub cutscene_index: Option<usize>,
    pub action_index: usize,
    pub action_frame: u16,
    pub done: bool,
}

impl CutsceneState {
    pub fn new() -> Self {
        CutsceneState {
            cutscene_index: None,
            action_index: 0,
            action_frame: 0,
            done: false,
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.cutscene_index.is_some()
    }

    pub fn clear(&mut self) {
        self.cutscene_index = None;
    }

    pub fn load(&mut self, cutscene_index: usize) {
        self.cutscene_index = Some(cutscene_index);
        self.action_index = 0;
        self.action_frame = 0;
        self.done = false;
    }

    fn run_action<'a>(
        &mut self,
        cutscene: &RoomCutscene,
        data: &mut ActionData<'a>,
        aborting: bool,
    ) -> bool {
        if let Some(action) = cutscene.actions.get(self.action_index) {
            match action.action_type {
                RoomCutsceneActionType::Unknown {..} => {
                    true
                }

                RoomCutsceneActionType::SetDarkness { enemy_num, radius, fall_off, off_x, off_y } => {
                    data.darkness.set_at(enemy_num, radius, fall_off, off_x, off_y);
                    true
                }

                RoomCutsceneActionType::MoveDarkness { off_x, off_y, speed } => {
                    data.darkness.move_to(off_x, off_y, speed);
                    true
                }

                RoomCutsceneActionType::ResizeDarkness { radius, speed } => {
                    data.darkness.resize(radius, speed);
                    true
                }

                RoomCutsceneActionType::SetPlayerState { state, stop_movement } => {
                    data.player.set_state(PlayerState::from_value(state));
                    if stop_movement {
                        data.player.dx = 0;
                        data.player.dy = 0;
                    }
                    true
                }

                RoomCutsceneActionType::ActivateEffect { set_effect_id } => {
                    data.state.actions.push(GameRunnerAction::ActivateEffectForCutscene {
                        effect_id: set_effect_id,
                        aborting,
                    });
                    true
                }

                RoomCutsceneActionType::WaitFrames { num_frames } => {
                    self.action_frame += 1;
                    self.action_frame >= num_frames
                }

                RoomCutsceneActionType::WaitPlayerAnimationEnd {} => {
                    if let Some(cur_loop) = data.player.char_anim.advance(data.assets.char_anim) {
                        // true if player animation ended
                        (data.player.char_anim.frame >> 8) as usize >= cur_loop.frame_indices.len()
                    } else {
                        true
                    }
                }

                RoomCutsceneActionType::SetHudEnabled { enabled } => {
                    data.state.hud_disabled = enabled == 0;
                    true
                }
            }
        } else {
            self.done = true;
            false
        }
    }

    pub fn abort(
        &mut self,
        assets: &GameAssets,
        _store: &DataStore,
        state: &mut GameRunnerState,
        player: &mut Player,
        _enemies: &mut Vec<Enemy>,
        darkness: &mut DarknessState,
    ) {
        if let Some(cutscene) = self.cutscene_index.and_then(|ci| assets.room.cutscenes.get(ci)) {
            let mut data = ActionData {
                assets,
                //store,
                state,
                player,
                //enemies,
                darkness,
            };
            while self.action_index < cutscene.actions.len() {
                self.run_action(cutscene, &mut data, true);
                self.action_index += 1;
                self.action_frame = 0;
            }
        }
    }

    pub fn tick_engine(
        &mut self,
        assets: &GameAssets,
        _store: &DataStore,
        state: &mut GameRunnerState,
        player: &mut Player,
        _enemies: &mut Vec<Enemy>,
        darkness: &mut DarknessState,
    ) -> bool {
        if let Some(cutscene) = self.cutscene_index.and_then(|ci| assets.room.cutscenes.get(ci)) {
            let mut data = ActionData {
                assets,
                //store,
                state,
                player,
                //enemies,
                darkness,
            };
            while ! self.done && self.run_action(cutscene, &mut data, false) {
                self.action_index += 1;
                self.action_frame = 0;
            }
            self.done
        } else {
            true
        }
    }
}
