mod properties;
mod export_sample;
mod transpose;

use std::io::Error;
use egui_extras::{
    TableBuilder,
    Column,
};

use crate::misc::{
    IMAGES,
    mod_utils,
    wav_utils,
};
use crate::data_store::{
    ModData,
    ModSample,
    DataAssetId,
    GenericAsset,
};

use super::{
    AssetEditorBase,
    WindowContext,
    SysDialogResponse,
    SysDialogOpenFile,
};
use super::widgets::{
    SfxTool,
    SfxEditorWidget,
    SfxEditorAction,
    SoundVolumePopupWidget,
};
use super::super::{
    menu_item,
    menu_item_no_image,
};

use properties::PropertiesDialog;
use export_sample::ExportSampleDialog;
use transpose::TransposeDialog;

const MOD_PATTERN_CELL_NAMES: &[&str] = &[ "note", "spl", "fx" ];
const MAX_VOLUME: u8 = 64;

enum EditorTabs {
    Samples,
    Patterns,
}

pub struct ModDataEditor {
    pub base: AssetEditorBase,
    editor: Editor,
    dialogs: Dialogs,
}

impl ModDataEditor {
    pub fn new(id: DataAssetId, open: bool) -> Self {
        ModDataEditor {
            base: AssetEditorBase::new(id, open),
            editor: Editor::new(id),
            dialogs: Dialogs::new(),
        }
    }

    pub fn prepare_for_saving(&mut self, _mod_data: &mut ModData) {
    }

    fn show_footer(ui: &mut egui::Ui, wc: &WindowContext, mod_data: &ModData, base: &AssetEditorBase) {
        let margin = egui::Margin { left: 5, right: 5, top: 4, bottom: 0 };
        let bottom_frame = egui::Frame::NONE.inner_margin(margin).fill(base.footer_bg_color(wc, mod_data.asset.id));
        egui::Panel::bottom(format!("editor_panel_{}_bottom", mod_data.asset.id)).frame(bottom_frame).show(ui, |ui| {
            let dirty = if base.is_dirty() { " (modified)" } else { "" };
            let num_samples = mod_data.samples.iter().fold(0, |n, spl| {
                n + if spl.len != 0 && spl.data.is_some() { 1 } else { 0 }
            });
            ui.add(egui::Label::new(format!(
                "{} bytes [samples: {}, song pos: {}]{}",
                mod_data.data_size(),
                num_samples,
                mod_data.song_positions.len(),
                dirty
            )).truncate());
        });
    }

    pub fn show(&mut self, wc: &mut WindowContext, mod_data: &mut ModData) {
        self.dialogs.show(wc, &mut self.editor, mod_data);

        self.base.show_window(wc, mod_data, [610.0, 380.0], [610.0, 400.0], |ui, wc, mod_data, base| {
            Self::show_footer(ui, wc, mod_data, base);
            self.editor.show(ui, wc, &mut self.dialogs, mod_data);
        });
    }
}

struct Dialogs {
    properties_dialog: PropertiesDialog,
    export_sample_dialog: ExportSampleDialog,
    transpose_dialog: TransposeDialog,
}

impl Dialogs {
    fn new() -> Self {
        Dialogs {
            properties_dialog: PropertiesDialog::new(),
            export_sample_dialog: ExportSampleDialog::new(),
            transpose_dialog: TransposeDialog::new(),
        }
    }

    pub fn show(&mut self, wc: &mut WindowContext, _editor: &mut Editor, mod_data: &mut ModData) {
        if self.properties_dialog.open {
            self.properties_dialog.show(wc, mod_data);
        }
        if self.export_sample_dialog.open {
            self.export_sample_dialog.show(wc, mod_data);
        }
        if self.transpose_dialog.open {
            self.transpose_dialog.show(wc, mod_data);
        }
    }
}

struct Editor {
    asset_id: DataAssetId,
    import_sample_sys_dlg_id: String,
    import_mod_sys_dlg_id: String,
    export_mod_sys_dlg_id: String,
    selected_tab: EditorTabs,
    selected_sample: usize,
    selected_song_position: usize,
    sfx_editor: SfxEditorWidget,
    volume_popup: SoundVolumePopupWidget,
    play_volume: f32,
    play_freq: f32,
}

impl Editor {
    pub fn new(asset_id: DataAssetId) -> Self {
        Editor {
            asset_id,
            import_sample_sys_dlg_id: format!("editor_{}_import_sample", asset_id),
            import_mod_sys_dlg_id: format!("editor_{}_import_mod", asset_id),
            export_mod_sys_dlg_id: format!("editor_{}_export_mod", asset_id),
            selected_tab: EditorTabs::Samples,
            selected_sample: 0,
            selected_song_position: 0,
            sfx_editor: SfxEditorWidget::new(),
            volume_popup: SoundVolumePopupWidget::new(egui::Id::unique(format!("editor_{}_snd_volume", asset_id))),
            play_volume: 0.5,
            play_freq: 11025.0,
        }
    }

    fn get_pattern_sample_to_play(cell_index: usize, mod_data: &ModData) -> Option<usize> {
        let row_stride = mod_data.num_channels as usize;
        let cell_row = cell_index / row_stride;
        let first_row = cell_row / (64 * row_stride) * (64 * row_stride);
        for row in (first_row..=cell_row).rev() {
            let cell = mod_data.pattern[row * row_stride + cell_index % row_stride];
            if cell.sample == 0 { continue; }
            let sample_index = cell.sample as usize - 1;
            if sample_index >= mod_data.samples.len() { return None; }
            return Some(sample_index);
        }
        None
    }

    fn select_sample(&mut self, selected_sample: usize) {
        self.selected_sample = selected_sample;
        self.sfx_editor.reset();
    }

    fn handle_sfx_action(&mut self, action: SfxEditorAction, sample: &mut ModSample) {
        match action {
            SfxEditorAction::Select => {}
            SfxEditorAction::Delete => {
                if let Some(data) = &sample.data {
                    sample.len = data.len().min(u32::MAX as usize) as u32;
                }
            }
            SfxEditorAction::None => {}
        }
    }

    fn samples_tab(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        dialogs: &mut Dialogs,
        mod_data: &mut ModData,
    ) {
        egui::Panel::left(format!("editor_panel_{}_samples_left", self.asset_id)).resizable(false).max_size(160.0).show(ui, |ui| {
            let mut sample_name = String::new();
            egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                for (sample_index, sample) in mod_data.samples.iter().enumerate() {
                    sample_name.clear();
                    if sample.len == 0 {
                        sample_name.push_str(&format!("sample {} (empty)", sample_index + 1));
                    } else {
                        sample_name.push_str(&format!("sample {}", sample_index + 1));
                    };
                    let resp = ui.selectable_label(self.selected_sample == sample_index, &sample_name);
                    if resp.clicked() || resp.secondary_clicked() {
                        self.select_sample(sample_index);
                    }
                    egui::Popup::context_menu(&resp).show(|ui| {
                        if ui.add(menu_item(IMAGES.import, " Import WAV...")).clicked() {
                            wc.sys_dialogs.open_file(
                                Some(wc.egui.window),
                                self.import_sample_sys_dlg_id.clone(),
                                "mod",
                                "Import WAVE file",
                                &[
                                    ("WAVE files (*.wav)", &["wav"]),
                                    ("All files (*)", &[""]),
                                ]
                            );
                        }
                        if ui.add_enabled(sample.len != 0, menu_item(IMAGES.export, " Export WAV...")).clicked() {
                            dialogs.export_sample_dialog.set_open(wc, mod_data, self.selected_sample, 22050, sample.bits_per_sample);
                        }
                    });
                }
            });
        });

        // sample toolbar
        egui::Panel::top(format!("editor_panel_{}_sample_toolbar", self.asset_id)).resizable(false).show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.add(
                    egui::Button::image(IMAGES.mouse)
                        .selected(self.sfx_editor.tool == SfxTool::Select)
                        .frame_when_inactive(self.sfx_editor.tool == SfxTool::Select)
                ).on_hover_text("Select").clicked() {
                    self.sfx_editor.set_tool(SfxTool::Select);
                }
                if ui.add(
                    egui::Button::image(IMAGES.start_end)
                        .selected(self.sfx_editor.tool == SfxTool::SetLoop)
                        .frame_when_inactive(self.sfx_editor.tool == SfxTool::SetLoop)
                ).on_hover_text("Set Loop Bounds").clicked() {
                    self.sfx_editor.set_tool(SfxTool::SetLoop);
                }
            });
        });

        // sample properties
        egui::Panel::bottom(format!("editor_panel_{}_sample_properties", self.asset_id)).show(ui, |ui| {
            if let Some(sample) = mod_data.samples.get_mut(self.selected_sample) {
                let sample_data = if let Some(data) = &sample.data { &data[..] } else { &[] };
                let mut loop_start = sample.loop_start;
                let mut loop_end = sample.loop_start + sample.loop_len;
                let mut volume = sample.volume;
                let mut finetune = sample.finetune;

                egui::Grid::new(format!("editor_{}_sample_grid", self.asset_id)).num_columns(2).show(ui, |ui| {
                    // properties
                    egui::CollapsingHeader::new("Sample").default_open(true).show(ui, |ui| {
                        egui::Grid::new(format!("editor_{}_loop_grid", self.asset_id)).num_columns(2).show(ui, |ui| {
                            ui.label("Bits/sample:");
                            egui::ComboBox::from_id_salt(format!("editor_{}_bps_combo", self.asset_id))
                                .selected_text(format!("{}", sample.bits_per_sample))
                                .width(50.0)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut sample.bits_per_sample, 8, "8");
                                    ui.selectable_value(&mut sample.bits_per_sample, 16, "16");
                                });
                            ui.end_row();

                            ui.label("Length:");
                            ui.label(format!("{}", sample.len));
                            ui.end_row();

                            ui.label("Loop start:");
                            ui.add(egui::DragValue::new(&mut loop_start).speed(1.0).range(0..=sample_data.len() as u32));
                            ui.end_row();

                            ui.label("Loop end:");
                            ui.add(egui::DragValue::new(&mut loop_end).speed(1.0).range(loop_start..=sample_data.len() as u32));
                            ui.end_row();

                            ui.label("Volume:");
                            ui.add(egui::DragValue::new(&mut volume).speed(1.0).range(0..=MAX_VOLUME));
                            ui.end_row();

                            ui.label("Finetune:");
                            ui.add(egui::DragValue::new(&mut finetune).speed(1.0).range(-8..=7));
                            ui.end_row();
                        });
                    });

                    // playback
                    egui::CollapsingHeader::new("Test").default_open(wc.sound_player.is_available()).show(ui, |ui| {
                        if wc.sound_player.is_available() {
                            ui.horizontal(|ui| {
                                ui.add(egui::DragValue::new(&mut self.play_freq).speed(25.0).range(2000.0..=44100.0));
                                ui.label("Hz");
                                let snd_vol_resp = ui.add(
                                    egui::Button::image(if self.play_volume == 0.0 { IMAGES.sfx_disabled } else { IMAGES.sfx })
                                ).on_hover_text("Volume");
                                self.volume_popup.show(&snd_vol_resp, &mut self.play_volume);
                                if ui.button("▶").on_hover_text("Play sample").clicked() {
                                    wc.sound_player.play_s16(sample_data, self.play_freq, self.play_volume);
                                }
                            });
                        } else {
                            ui.label("Sound playback not available :(");
                        }
                    });
                });

                sample.loop_start = loop_start;
                sample.loop_len = loop_end.saturating_sub(loop_start);
                sample.volume = volume.clamp(0, MAX_VOLUME);
                sample.finetune = finetune.clamp(-8, 7);
            }
        });

        // selection label
        egui::Panel::bottom(format!("editor_panel_{}_sfx_footer", self.asset_id)).resizable(false).show(ui, |ui| {
            ui.horizontal(|ui| {
                if let Some(selection) = self.sfx_editor.selection && selection.start < selection.end {
                    ui.label(format!("Selection: {} -> {} (len: {})", selection.start, selection.end, selection.end - selection.start));
                } else {
                    ui.label("No selection");
                }
            });
        });

        // wave display
        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(sample) = mod_data.samples.get_mut(self.selected_sample) {
                let sfx_action = if let Some(sample_data) = &mut sample.data {
                    let mut loop_end = sample.loop_start + sample.loop_len;
                    self.sfx_editor.show(ui, sample_data, &mut sample.loop_start, &mut loop_end, 0.0);
                    let sfx_action = if wc.is_editor_on_top(self.asset_id) {
                        self.sfx_editor.handle_keyboard(ui, sample_data, &mut sample.loop_start, &mut loop_end)
                    } else {
                        SfxEditorAction::None
                    };
                    sample.loop_len = loop_end.saturating_sub(sample.loop_start);
                    sfx_action
                } else {
                    let mut loop_start = 0;
                    let mut loop_end = 0;
                    self.sfx_editor.show(ui, &Vec::new(), &mut loop_start, &mut loop_end, 0.0);
                    SfxEditorAction::None
                };
                self.handle_sfx_action(sfx_action, sample);
            }
        });
    }

    fn patterns_tab(&mut self, ui: &mut egui::Ui, wc: &mut WindowContext, mod_data: &mut ModData) {
        egui::CentralPanel::default().show(ui, |ui| {
            let cur_song_position = mod_data.song_positions.get(self.selected_song_position).map_or_else(|| {
                mod_data.song_positions.first().map_or(0, |&v| v)
            }, |&v| v);
            let old_selected_song_position = self.selected_song_position;
            ui.horizontal(|ui| {
                ui.label("Pattern:");
                egui::ComboBox::from_id_salt(format!("editor_{}_song_pos_combo", self.asset_id))
                    .selected_text(format!("{}", cur_song_position))
                    .width(50.0)
                    .show_ui(ui, |ui| {
                        for (i, &song_pos) in mod_data.song_positions.iter().enumerate() {
                            ui.selectable_value(&mut self.selected_song_position, i, format!("{}", song_pos));
                        }
                    });
            });
            ui.add_space(5.0);

            let num_channels = mod_data.num_channels as usize;
            let old_item_spacing = ui.style().spacing.item_spacing;
            ui.style_mut().spacing.item_spacing = egui::Vec2::ZERO;
            let available_height = ui.available_height();
            let mut table = TableBuilder::new(ui)
                .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                .column(Column::exact(40.0).clip(true));

            if self.selected_song_position != old_selected_song_position {
                // song position changed, go back to top
                table = table.scroll_to_row(0, Some(egui::Align::TOP));
            }

            for _ in 0..num_channels {
                table = table.columns(Column::exact(45.0).clip(true), MOD_PATTERN_CELL_NAMES.len());
            }
            table = table.column(Column::exact(10.0).clip(true));

            let scroll = table.auto_shrink(true)
                .striped(true)
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                .min_scrolled_height(0.0)
                .max_scroll_height(available_height)
                .header(20.0, |mut header| {
                    header.col(|_ui| {});
                    for _ in 0..num_channels {
                        for h in MOD_PATTERN_CELL_NAMES.iter() {
                            header.col(|ui| { ui.label(*h); });
                        }
                    }
                    header.col(|_ui| {});
                })
                .body(|body| {
                    body.rows(20.0, 64, |mut row| {
                        let row_index = row.index();
                        row.set_overline(row_index.is_multiple_of(4));
                        row.col(|ui| {
                            ui.label(format!("{:>2}", row_index));
                        });
                        for i in 0..num_channels {
                            let cell_index_in_pattern = row_index * num_channels + i;
                            let pattern_stride = 64 * num_channels;
                            let cell_index = if let Some(&pattern_num) = mod_data.song_positions.get(self.selected_song_position) &&
                                (pattern_stride * pattern_num as usize + cell_index_in_pattern) < mod_data.pattern.len() {
                                    pattern_stride * pattern_num as usize + cell_index_in_pattern
                                } else {
                                    return;
                                };
                            let cell = mod_data.pattern[cell_index];

                            // note
                            row.col(|ui| {
                                if cell.period != 0 {
                                    let (note, octave) = ModData::get_period_note(cell.period);
                                    if note >= 0 {
                                        if wc.sound_player.is_available() {
                                            if ui.button(format!("{:2}{}", mod_utils::get_note_name(note), octave)).clicked() &&
                                                let Some(freq) = mod_utils::get_period_sample_rate(cell.period) &&
                                                let Some(sample_index) = Self::get_pattern_sample_to_play(cell_index, mod_data) &&
                                                let Some(sample_data) = &mod_data.samples[sample_index].data {
                                                    wc.sound_player.play_s16(sample_data, freq, self.play_volume);
                                                    self.play_freq = freq.round();
                                                    self.select_sample(sample_index);
                                                }
                                        } else {
                                            ui.add(egui::Label::new(format!("{:2}{}", mod_utils::get_note_name(note), octave))
                                                   .selectable(false));
                                        }
                                    }
                                }
                            });
                            // sample
                            row.col(|ui| {
                                if cell.period != 0 && cell.sample != 0 {
                                    ui.add(egui::Label::new(cell.sample.to_string()).selectable(false));
                                }
                            });
                            // fx
                            row.col(|ui| {
                                if cell.effect != 0 {
                                    ui.add(egui::Label::new(format!("{:03X}", cell.effect)).selectable(false)).on_hover_ui(|ui| {
                                        let (note, _) = ModData::get_period_note(cell.period);
                                        if let Some(tooltip) = mod_utils::get_effect_description(cell.effect, note, &mod_data.song_positions) {
                                            ui.label(tooltip);
                                        } else {
                                            ui.label("unknown effect");
                                        }
                                    });
                                }
                            });
                        }
                        row.col(|_ui| {});
                    });
                });

            // draw column separators between MOD cells
            let painter = ui.painter();
            let t_rect = scroll.inner_rect;
            let origin = t_rect.min;
            let stroke = ui.style().visuals.window_stroke;
            for x in 0..5 {
                let x = x as f32;
                painter.vline(origin.x + 35.0 + x * 3.0 * 45.0, t_rect.y_range(), stroke);
            }
            ui.style_mut().spacing.item_spacing = old_item_spacing;
        });
    }

    fn import_mod(&mut self, wc: &mut WindowContext, file: SysDialogOpenFile, mod_data: &mut ModData) {
        match file.read_data().and_then(|data| mod_utils::ModFile::read(&data)) {
            Ok(mod_file) => {
                mod_data.samples = mod_file.samples;
                mod_data.pattern = mod_file.pattern;
                mod_data.song_positions = mod_file.song_positions;
                mod_data.num_channels = mod_file.num_channels;
            }

            Err(e) => {
                wc.logger.log(format!("ERROR reading MOD file from {}:", file.filename()));
                wc.logger.log(format!("{}", e));
                wc.open_message_box("Error importing MOD", "Error importing MOD file.\n\nConsult the log window for more information.");
            }
        }
    }

    fn export_mod(&mut self, wc: &mut WindowContext, file: SysDialogOpenFile, mod_data: &ModData) {
        if let Err(e) = mod_utils::ModFile::write_mod_data(file.filename(), mod_data).and_then(|data| file.write_data(data)) {
            wc.logger.log(format!("ERROR writing MOD file to {}:", file.filename()));
            wc.logger.log(format!("{}", e));
            wc.open_message_box("Error exporting MOD", "Error exporting MOD file.\n\nConsult the log window for more information.");
        }
    }

    fn import_sample(&mut self, wc: &mut WindowContext, file: SysDialogOpenFile, mod_data: &mut ModData) {
        let result = file.read_data().and_then(|data| wav_utils::WavFile::read(&data)).and_then(|mut wav_file| {
            if wav_file.channels.is_empty() { return Err(Error::other("WAV with no channels!?")); }
            let wav_sample = wav_file.channels.remove(0);
            let sample = mod_data.samples.get_mut(self.selected_sample)
                .ok_or(Error::other(format!("can't find selected sample: {}", self.selected_sample)))?;
            sample.len = wav_sample.len() as u32;
            sample.data = Some(wav_sample);
            sample.bits_per_sample = wav_file.bits_per_sample;
            sample.loop_start = 0;
            sample.loop_len = 0;
            if sample.volume == 0 {
                sample.volume = MAX_VOLUME;
            }
            Ok(())
        });

        if let Err(e) = result {
            wc.logger.log(format!("ERROR reading WAVE file from {}:", file.filename()));
            wc.logger.log(format!("{}", e));
            wc.open_message_box("Error importing sample", "Error importing WAVE file.\n\nConsult the log window for more information.");
        }
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        wc: &mut WindowContext,
        dialogs: &mut Dialogs,
        mod_data: &mut ModData,
    ) {
        if let Some(SysDialogResponse::File(file)) = wc.sys_dialogs.get_response_for(&self.import_sample_sys_dlg_id) {
            self.import_sample(wc, file, mod_data);
        }
        if let Some(SysDialogResponse::File(file)) = wc.sys_dialogs.get_response_for(&self.import_mod_sys_dlg_id) {
            self.import_mod(wc, file, mod_data);
        }
        if let Some(SysDialogResponse::File(file)) = wc.sys_dialogs.get_response_for(&self.export_mod_sys_dlg_id) {
            self.export_mod(wc, file, mod_data);
        }

        // header:
        egui::Panel::top(format!("editor_panel_{}_top", self.asset_id)).show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.menu_button("MOD", |ui| {
                    if ui.add(menu_item(IMAGES.import, " Import...")).clicked() {
                        wc.sys_dialogs.open_file(
                            Some(wc.egui.window),
                            self.import_mod_sys_dlg_id.clone(),
                            "mod",
                            "Import MOD file",
                            &[
                                ("MOD files (*.mod)", &["mod"]),
                                ("All files (*)", &[""]),
                            ]
                        );
                    }
                    if ui.add(menu_item(IMAGES.export, " Export...")).clicked() {
                        wc.sys_dialogs.save_file(
                            Some(wc.egui.window),
                            self.export_mod_sys_dlg_id.clone(),
                            "mod",
                            "Export MOD file",
                            &mod_data.asset.name,
                            &[
                                ("MOD files (*.mod)", &["mod"]),
                                ("All files (*)", &[""]),
                            ]
                        );
                    }
                    ui.separator();
                    if ui.add(menu_item(IMAGES.properties, " Properties...")).clicked() {
                        dialogs.properties_dialog.set_open(wc, mod_data);
                    }
                });
                ui.menu_button("Edit", |ui| {
                    if ui.add(menu_item_no_image(" Transpose...")).clicked() {
                        dialogs.transpose_dialog.set_open(wc, mod_data);
                    }
                });
            });
        });

        // tabs:
        egui::Panel::top(format!("editor_panel_{}_tabs", self.asset_id)).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.selectable_label(matches!(self.selected_tab, EditorTabs::Samples), "Samples").clicked() {
                    self.selected_tab = EditorTabs::Samples;
                }
                if ui.selectable_label(matches!(self.selected_tab, EditorTabs::Patterns), "Patterns").clicked() {
                    self.selected_tab = EditorTabs::Patterns;
                }
            });
        });

        match self.selected_tab {
            EditorTabs::Samples => { self.samples_tab(ui, wc, dialogs, mod_data) }
            EditorTabs::Patterns => { self.patterns_tab(ui, wc, mod_data); }
        };
    }
}
