use crate::data_store::{
    ModData,
};

#[derive(Clone, Copy)]
pub struct ModPlayerEvent {
    //pub chan: u8,
    pub event: u8,
}

#[derive(Clone, Copy)]
struct PlayerChannel {
    sample_index: usize,
    sample_pos: u32,
    sample_len: u32,
    sample_advance: u32,
    volume: u32,
    period: u32,
    effect: u32,
    playing: bool,
}

impl PlayerChannel {
    const DEFAULT: Self = PlayerChannel {
        sample_index: 0,
        sample_pos: 0,
        sample_len: 0,
        sample_advance: 0,
        volume: 0,
        period: 0,
        effect: 0,
        playing: false,
    };
}

pub struct ModPlayer {
    channels: [PlayerChannel; ModPlayer::MAX_CHANNELS],

    out_frequency: u32,           // output frequency (samples per second)
    sample_advance_factor: u32,   // used to calculate sample plauing frequency

    loop_enabled: bool,           // true if mod should be looped
    jump_enabled: bool,           // true to jump before starting next row
    jump_to_song_pos: u32,        // jump song_pos destination (if jump_enabled)
    jump_to_row: u32,             // jump row destination (if jump_enabled)

    ticks_per_row: u32,           // number of ticks per row (defined by mod speed)
    samples_per_tick: u32,        // number of output samples per tick (defined by mod speed)

    cur_song_pos: u32,            // current song_pos (index into mod_data.song_positions[])
    cur_pattern: u32,             // current pattern number (as given by mod_data.song_positions[cur_song_pos])
    cur_row: u32,                 // current row in current pattern
    cur_tick: u32,                // current tick in current row
    cur_tick_sample: u32,         // current output sample in current tick

    callback_events: Vec<ModPlayerEvent>,
    playing: bool,
    paused: bool,
}

impl ModPlayer {
    const MOD_REF_CLOCK: u32      = 7093789;  // 7159090 for NTSC
    const MAX_CHANNELS: usize     = 4;
    const NUM_ROWS: u32           = 64;
    const MAX_VOLUME: u32         = 256;
    const OUTPUT_SAMPLE_RATE: u32 = 44100;

    const DEFAULT_TICKS_PER_ROW: u32 = 6;
    const DEFAULT_BPM: u32           = 125;
    const DEFAULT_NOTE_PERIOD: u32   = 428;

    pub fn new() -> Self {
        ModPlayer {
            channels: [PlayerChannel::DEFAULT; 4],
            out_frequency: 0,
            sample_advance_factor: 0,

            loop_enabled: false,
            jump_enabled: false,
            jump_to_song_pos: 0,
            jump_to_row: 0,

            ticks_per_row: 0,
            samples_per_tick: 0,

            cur_song_pos: 0,
            cur_pattern: 0,
            cur_row: 0,
            cur_tick: 0,
            cur_tick_sample: 0,

            callback_events: Vec::new(),
            playing: false,
            paused: false,
        }
    }

    fn get_sample_advance_for_period(&self, period: u32) -> u32 {
        self.sample_advance_factor.checked_div(period).unwrap_or(0)
    }

    fn get_samples_per_tick(&self, bpm: u32) -> u32 {
        self.out_frequency * 5 / bpm / 2
    }

    fn reset_channels(&mut self) {
        let sample_advance = self.get_sample_advance_for_period(Self::DEFAULT_NOTE_PERIOD);
        for ch in self.channels.iter_mut() {
            ch.playing        = false;
            ch.sample_index   = 0;
            ch.sample_pos     = 0;
            ch.sample_len     = 0;
            ch.volume         = Self::MAX_VOLUME;
            ch.period         = Self::DEFAULT_NOTE_PERIOD;
            ch.sample_advance = sample_advance;
            ch.effect         = 0x000;
        }
    }

    fn process_channel_effect(&mut self, chan_index: usize) {
        if chan_index > Self::MAX_CHANNELS { return; }
        let effect = self.channels[chan_index].effect;

        match effect >> 8 {
            0x0 => { // arpeggio [x][y]
            }
            0x1 => { // slide up [z]
            }
            0x2 => { // slide down [z]
            }
            0x3 => { // slide to node [z] (=period)
            }
            0x4 => { // vibrato [x][y] adjust pitch (x=frequency, y=amplitude)
            }
            0x5 => { // slide to node into volume slide (processed in tick)
            }
            0x6 => { // vibrato into volume slide (processed in tick)
            }
            0x7 => { // tremolo [x][y] adjust volume (x=frequency, y=amplitude)
            }
            0x8 => { // set pan [z]
            }
            0x9 => { // set sample offset [z] (offset = z<<8)
                self.channels[chan_index].sample_pos = ((effect & 0xff) << 8) << 12;
            }
            0xA => { // volume slide (processed in tick)
            }
            0xB => { // jump to song position
                self.jump_enabled = true;
                self.jump_to_song_pos = effect & 0xff;
                self.jump_to_row = 0;
            }
            0xC => { // set volume
                let volume = (effect & 0xff) << 2;
                self.channels[chan_index].volume = volume.min(Self::MAX_VOLUME);
            }
            0xD => { // break pattern [x][y]: jump to next pattern's row x*10+y
                self.jump_enabled = true;
                self.jump_to_song_pos = self.cur_song_pos.saturating_add(1);
                self.jump_to_row = (((effect & 0xf0) >> 4) * 10 + (effect & 0x0f)) & 0xff;
            }
            0xE => { // multiple effects
                match (effect >> 4) & 0x0f {
                    0x0 => {} // set filter on/off
                    0x1 => {} // fineslide up
                    0x2 => {} // fineslide down
                    0x3 => {} // glissando on/off
                    0x4 => {} // set vibrato waveform
                    0x5 => {} // set finetune value
                    0x6 => {} // loop pattern
                    0x7 => {} // set tremolo waveform
                    0x8 => {  // custom callback
                        self.callback_events.push(ModPlayerEvent {
                            //chan: (chan_index & 0xff) as u8,
                            event: (effect & 0x0f) as u8,
                        });
                    }
                    0x9 => {} // retrigger sample (processed in tick)
                    0xA => {  // fine volume slide up
                        let volume = self.channels[chan_index].volume.saturating_add((effect & 0x0f) << 2);
                        self.channels[chan_index].volume = volume.min(Self::MAX_VOLUME);
                    }
                    0xB => {  // fine volume slide down
                        let volume = self.channels[chan_index].volume.saturating_sub((effect & 0x0f) << 2);
                        self.channels[chan_index].volume = volume;
                    }
                    0xC => {} // cut sample (processed in tick)
                    0xD => {} // delay sample (processed in tick)
                    0xE => {} // delay pattern
                    0xF => {} // invert loop
                    _ => {}
                }
            }
            0xF => { // set speed
                let speed = effect & 0xff;
                if speed <= 32 { // set ticks per row
                    self.ticks_per_row = speed.max(1);
                } else {
                    self.samples_per_tick = self.get_samples_per_tick(speed);
                }
            }
            _ => {}
        }
    }

    fn process_tick_channel_effect(&mut self, chan_index: usize, mod_data: &ModData) {
        if chan_index > Self::MAX_CHANNELS { return; }
        let effect = self.channels[chan_index].effect;

        match effect >> 8 {
            0x5 => { // slide to node into volume slide
                let add = (effect >> 4) & 0x0f;
                let sub = (effect     ) & 0x0f;
                if add != 0 {
                    let volume = self.channels[chan_index].volume.saturating_add(add << 2);
                    self.channels[chan_index].volume = volume.min(Self::MAX_VOLUME);
                } else {
                    let volume = self.channels[chan_index].volume.saturating_sub(sub << 2);
                    self.channels[chan_index].volume = volume;
                }
            }
            0x6 => { // vibrato into volume slide
                let add = (effect >> 4) & 0x0f;
                let sub = (effect     ) & 0x0f;
                if add != 0 {
                    let volume = self.channels[chan_index].volume.saturating_add(add << 2);
                    self.channels[chan_index].volume = volume.min(Self::MAX_VOLUME);
                } else {
                    let volume = self.channels[chan_index].volume.saturating_sub(sub << 2);
                    self.channels[chan_index].volume = volume;
                }
            }
            0xA => { // volume slide
                let add = (effect >> 4) & 0x0f;
                let sub = (effect     ) & 0x0f;
                if add != 0 {
                    let volume = self.channels[chan_index].volume.saturating_add(add << 2);
                    self.channels[chan_index].volume = volume.min(Self::MAX_VOLUME);
                } else {
                    let volume = self.channels[chan_index].volume.saturating_sub(sub << 2);
                    self.channels[chan_index].volume = volume;
                }
            }
            0xE => { // multiple effects
                match (effect >> 4) & 0x0f {
                    0x9 => { // retrigger sample
                        let num_ticks = effect & 0x0f;
                        if num_ticks != 0 && self.cur_tick.is_multiple_of(num_ticks) {
                            let ch = &mut self.channels[chan_index];
                            let sample = &mod_data.samples[ch.sample_index];
                            if sample.loop_len > 2 {
                                ch.sample_pos = sample.loop_start << 12;
                                ch.sample_len = sample.loop_start + sample.loop_len;
                            } else {
                                ch.sample_pos = 0;
                                ch.sample_len = sample.len;
                            }
                            ch.playing = true;
                        }
                    }
                    0xC => { // cut sample
                        let tick = effect & 0x0f;
                        if self.cur_tick == tick {
                            self.channels[chan_index].volume = 0;
                        }
                    }
                    0xD => { // delay sample
                        let tick = effect & 0x0f;
                        if self.cur_tick == tick {
                            let sample_advance = self.get_sample_advance_for_period(self.channels[chan_index].period);
                            let ch = &mut self.channels[chan_index];
                            let sample = &mod_data.samples[ch.sample_index];
                            ch.sample_advance = sample_advance;
                            if sample.loop_len > 2 {
                                ch.sample_pos = sample.loop_start << 12;
                                ch.sample_len = sample.loop_start + sample.loop_len;
                            } else {
                                ch.sample_pos = 0;
                                ch.sample_len = sample.len;
                            }
                            ch.playing = true;
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn start_row(&mut self, mod_data: &ModData) -> bool {
        if self.jump_enabled {
            if self.jump_to_song_pos > self.cur_song_pos || self.jump_enabled {
                self.cur_song_pos = self.jump_to_song_pos;
                if self.cur_song_pos as usize >= mod_data.song_positions.len() {
                    if ! self.loop_enabled {
                        self.playing = false;
                        return true;
                    }
                    self.cur_song_pos = 0;
                }
                self.cur_row = self.jump_to_row;
                self.cur_pattern = mod_data.song_positions[self.cur_song_pos as usize] as u32;
            }
            self.jump_enabled = false;
        }

        if self.cur_row >= Self::NUM_ROWS {
            self.cur_row = 0;
            self.cur_song_pos += 1;
            if self.cur_song_pos as usize >= mod_data.song_positions.len() {
                if ! self.loop_enabled {
                    self.playing = false;
                    return true;
                }
                // restart from beginning
                self.samples_per_tick = self.get_samples_per_tick(Self::DEFAULT_BPM);
                self.ticks_per_row = Self::DEFAULT_TICKS_PER_ROW;
                self.cur_song_pos = 0;
                self.reset_channels();
            }
            self.cur_pattern = mod_data.song_positions[self.cur_song_pos as usize] as u32;
        }

        let cell_index = mod_data.num_channels as usize * (Self::NUM_ROWS * self.cur_pattern + self.cur_row) as usize;
        let cells = &mod_data.pattern[cell_index..cell_index+mod_data.num_channels as usize];
        for chan_index in 0..mod_data.num_channels as usize {
            let cell = cells[chan_index];
            if cell.sample > 0 {
                let ch = &mut self.channels[chan_index];
                ch.sample_index = (cell.sample - 1) as usize;
                let sample = &mod_data.samples[ch.sample_index];
                ch.sample_pos = 0;
                ch.sample_len = if sample.loop_len > 2 { sample.loop_start + sample.loop_len } else { sample.len };
                ch.playing = true;
                ch.volume = (sample.volume as u32) << 2;
            }
            if cell.period != 0 {
                let sample_advance = self.get_sample_advance_for_period(cell.period as u32);
                let ch = &mut self.channels[chan_index];
                ch.period = cell.period as u32; //TODO: use finetune period_table[sample.finetune][cell.note_index];
                if (cell.effect>>4) != 0xed {
                    ch.sample_advance = sample_advance;
                }
            }
            self.channels[chan_index].effect = cell.effect as u32;
            self.process_channel_effect(chan_index);
        }

        false
    }

    pub fn start_tick(&mut self, mod_data: &ModData) -> bool {
        if self.cur_tick >= self.ticks_per_row {
            self.cur_tick = 0;
            self.cur_row += 1;
            if self.start_row(mod_data) {
                return true;
            }
        }

        if self.cur_tick > 0 {
            for chan_index in 0..mod_data.num_channels as usize {
                self.process_tick_channel_effect(chan_index, mod_data);
            }
        }

        false
    }

    fn play_samples(&mut self, mod_data: &ModData, output: &mut [i16]) {
        for out in output {
            let mut out_sample = 0;
            for ch in &mut self.channels {
                let sample = &mod_data.samples[ch.sample_index];
                if ch.playing && let Some(sample_data) = &sample.data && (ch.sample_pos >> 12) < ch.sample_len {
                    out_sample += (sample_data[(ch.sample_pos>>12) as usize] as i32 * ch.volume as i32) >> 8;
                    ch.sample_pos += ch.sample_advance;
                    if (ch.sample_pos >> 12) >= ch.sample_len {
                        if sample.loop_len > 2 {
                            ch.sample_pos = sample.loop_start << 12;
                        } else {
                            ch.playing = false;
                        }
                    }
                }
            }
            *out = (out_sample >> 2).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
        }
    }

    pub fn step(&mut self, mod_data: &ModData, output: &mut [i16]) -> bool {
        self.callback_events.clear();
        if ! self.playing || self.paused {
            output.fill(0);
            return ! self.playing;
        }

        let mut samples_left_to_play = output.len();
        let mut output_pos = 0;
        while samples_left_to_play != 0 {
            if self.cur_tick_sample >= self.samples_per_tick {
                self.cur_tick_sample = 0;
                self.cur_tick += 1;
                if self.start_tick(mod_data) {
                    output[output_pos..].fill(0);
                    return true;
                }
            }

            let num_samples = samples_left_to_play.min((self.samples_per_tick - self.cur_tick_sample) as usize);
            self.play_samples(mod_data, &mut output[output_pos..output_pos+num_samples]);
            self.cur_tick_sample += num_samples as u32;
            samples_left_to_play -= num_samples;
            output_pos += num_samples;
        }

        false
    }

    pub fn start(&mut self, mod_data: &ModData, loop_enabled: bool) {
        if mod_data.num_channels as usize > Self::MAX_CHANNELS { return; }

        self.out_frequency = Self::OUTPUT_SAMPLE_RATE;
        self.paused = false;
        self.playing = true;

        // MOD_REF_CLOCK/(2*out_frequency) in 20.12 fixed point:
        self.sample_advance_factor = ((((Self::MOD_REF_CLOCK)/2)<<10) / self.out_frequency)<<2;

        self.samples_per_tick = self.get_samples_per_tick(Self::DEFAULT_BPM);
        self.ticks_per_row = Self::DEFAULT_TICKS_PER_ROW;

        self.cur_song_pos = 0;
        self.cur_pattern = mod_data.song_positions[0] as u32;
        self.cur_row = 0;

        self.cur_tick = 0;
        self.cur_tick_sample = 0;

        self.loop_enabled = loop_enabled;
        self.jump_enabled = false;

        self.reset_channels();
        self.start_row(mod_data);
    }

    pub fn set_state(&mut self, loop_enabled: bool, paused: bool) {
        self.loop_enabled = loop_enabled;
        self.paused = paused;
    }

    pub fn reset(&mut self) {
        self.playing = false;
    }

    pub fn get_callback_events(&self) -> &[ModPlayerEvent] {
        &self.callback_events
    }
}
