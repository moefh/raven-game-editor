mod properties;
mod export;

use std::io::Error;

use crate::misc::{
    IMAGES,
    wav_utils,
};
use crate::data_store::{
    Sfx,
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
    SoundVolumePopupWidget,
};
use super::super::menu_item;

use properties::PropertiesDialog;
use export::ExportDialog;

pub struct SfxEditor {
    pub base: AssetEditorBase,
    editor: Editor,
    dialogs: Dialogs,
}

impl SfxEditor {
    pub fn new(id: DataAssetId, open: bool) -> Self {
        SfxEditor {
            base: AssetEditorBase::new(id, open),
            editor: Editor::new(id),
            dialogs: Dialogs::new(),
        }
    }

    pub fn prepare_for_saving(&mut self, _sfx: &mut Sfx) {
    }

    fn show_footer(ui: &mut egui::Ui, wc: &WindowContext, sfx: &Sfx, base: &AssetEditorBase) {
        let margin = egui::Margin { left: 5, right: 5, top: 4, bottom: 0 };
        let bottom_frame = egui::Frame::NONE.inner_margin(margin).fill(base.footer_bg_color(wc, sfx.asset.id));
        egui::Panel::bottom(format!("editor_panel_{}_bottom", sfx.asset.id)).frame(bottom_frame).show(ui, |ui| {
            let dirty = if base.is_dirty() { " (modified)" } else { "" };
            ui.add(egui::Label::new(format!(
                "{} bytes [samples: {}, bits/sample: {}]{}",
                sfx.data_size(),
                sfx.samples.len(),
                sfx.bits_per_sample,
                dirty
            )).truncate());
        });
    }

    pub fn show(&mut self, wc: &mut WindowContext, sfx: &mut Sfx) {
        self.dialogs.show(wc, &mut self.editor, sfx);

        self.base.show_window(wc, sfx, [500.0, 280.0], [500.0, 280.0], |ui, wc, sfx, base| {
            Self::show_footer(ui, wc, sfx, base);
            self.editor.show(ui, wc, &mut self.dialogs, sfx);
        });
    }
}

struct Dialogs {
    properties_dialog: PropertiesDialog,
    export_dialog: ExportDialog,
}

impl Dialogs {
    fn new() -> Self {
        Dialogs {
            properties_dialog: PropertiesDialog::new(),
            export_dialog: ExportDialog::new(),
        }
    }

    pub fn show(&mut self, wc: &mut WindowContext, _editor: &mut Editor, sfx: &mut Sfx) {
        if self.properties_dialog.open {
            self.properties_dialog.show(wc, sfx);
        }
        if self.export_dialog.open {
            self.export_dialog.show(wc, sfx);
        }
    }
}

struct Editor {
    asset_id: DataAssetId,
    import_sys_dlg_id: String,
    sfx_editor: SfxEditorWidget,
    volume_popup: SoundVolumePopupWidget,
    play_volume: f32,
    play_freq: f32,
}

impl Editor {
    pub fn new(asset_id: DataAssetId) -> Self {
        Editor {
            asset_id,
            import_sys_dlg_id: format!("editor_{}_import_sfx", asset_id),
            sfx_editor: SfxEditorWidget::new(),
            volume_popup: SoundVolumePopupWidget::new(egui::Id::unique(format!("editor_{}_snd_volume", asset_id))),
            play_volume: 0.5,
            play_freq: 11025.0,
        }
    }

    fn import_wav(&mut self, wc: &mut WindowContext, file: SysDialogOpenFile, sfx: &mut Sfx) {
        let result = file.read_data().and_then(|data| wav_utils::WavFile::read(&data)).and_then(|mut wav_file| {
            if wav_file.channels.is_empty() { return Err(Error::other("WAV with no channels!?")); }
            let samples = wav_file.channels.remove(0);
            sfx.len = samples.len() as u32;
            sfx.samples = samples;
            sfx.bits_per_sample = wav_file.bits_per_sample;
            sfx.loop_start = 0;
            sfx.loop_len = 0;
            Ok(())
        });

        if let Err(e) = result {
            wc.logger.log(format!("ERROR reading WAV file from {}:", file.filename()));
            wc.logger.log(format!("{}", e));
            wc.open_message_box("Error importing Sfx", "Error importing WAV file.\n\nConsult the log window for more information.");
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, wc: &mut WindowContext, dialogs: &mut Dialogs, sfx: &mut Sfx) {
        if let Some(SysDialogResponse::File(file)) = wc.sys_dialogs.get_response_for(&self.import_sys_dlg_id) {
            self.import_wav(wc, file, sfx);
        }

        let mut loop_start = sfx.loop_start;
        let mut loop_end = sfx.loop_start + sfx.loop_len;

        // header:
        egui::Panel::top(format!("editor_panel_{}_top", self.asset_id)).show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.menu_button("SFX", |ui| {
                    if ui.add(menu_item(IMAGES.import, " Import...")).clicked() {
                        wc.sys_dialogs.open_file(
                            Some(wc.egui.window),
                            self.import_sys_dlg_id.clone(),
                            "sfx",
                            "Import WAVE file",
                            &[
                                ("WAVE files (*.wav)", &["wav"]),
                                ("All files (*.*)", &["*"]),
                            ]
                        );
                    }
                    if ui.add(menu_item(IMAGES.export, " Export...")).clicked() {
                        dialogs.export_dialog.set_open(wc, sfx, 22050);
                    }

                    ui.separator();

                    if ui.add(menu_item(IMAGES.properties, " Properties...")).clicked() {
                        dialogs.properties_dialog.set_open(wc, sfx);
                    }
                });
            });
        });

        // properties
        egui::Panel::left(format!("editor_panel_{}_left", self.asset_id)).resizable(false).show(ui, |ui| {
            ui.add_space(5.0);
            egui::CollapsingHeader::new("Sample").default_open(true).show(ui, |ui| {
                egui::Grid::new(format!("editor_{}_loop_grid", self.asset_id)).num_columns(2).show(ui, |ui| {
                    ui.label("Bits/sample:");
                    egui::ComboBox::from_id_salt(format!("editor_{}_bps_combo", self.asset_id))
                        .selected_text(format!("{}", sfx.bits_per_sample))
                        .width(50.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut sfx.bits_per_sample, 8, "8");
                            ui.selectable_value(&mut sfx.bits_per_sample, 16, "16");
                        });
                    ui.end_row();

                    ui.label("Length:");
                    ui.label(format!("{}", sfx.len));
                    ui.end_row();

                    ui.label("Loop start:");
                    ui.add(egui::DragValue::new(&mut loop_start).speed(1.0).range(0..=sfx.samples.len() as u32));
                    ui.end_row();

                    ui.label("Loop end:");
                    ui.add(egui::DragValue::new(&mut loop_end).speed(1.0).range(loop_start..=sfx.samples.len() as u32));
                    ui.end_row();
                });
            });
            egui::CollapsingHeader::new("Test").default_open(wc.sound_player.is_available()).show(ui, |ui| {
                if wc.sound_player.is_available() {
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut self.play_freq).speed(25.0).range(8000.0..=44100.0));
                        ui.label("Hz");
                        let snd_vol_resp = ui.add(
                            egui::Button::image(if self.play_volume == 0.0 { IMAGES.sfx_disabled } else { IMAGES.sfx })
                        ).on_hover_text("Volume");
                        self.volume_popup.show(&snd_vol_resp, &mut self.play_volume);
                        if ui.button("▶").on_hover_text("Play SFX").clicked() {
                            wc.sound_player.play_s16(&sfx.samples, self.play_freq, self.play_volume);
                        }
                    });
                } else {
                    ui.label("Sound playback not available :(");
                }
            });
        });

        egui::Panel::top(format!("editor_panel_{}_toolbar", self.asset_id)).resizable(false).show(ui, |ui| {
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

        egui::Panel::bottom(format!("editor_panel_{}_sfx_footer", self.asset_id)).resizable(false).show(ui, |ui| {
            ui.horizontal(|ui| {
                if let Some(selection) = self.sfx_editor.selection && selection.start < selection.end {
                    ui.label(format!("Selection: {} -> {} (len: {})", selection.start, selection.end, selection.end - selection.start));
                } else {
                    ui.label("No selection");
                }
            });
        });

        // body:
        egui::CentralPanel::default().show(ui, |ui| {
            self.sfx_editor.show(ui, &sfx.samples, &mut loop_start, &mut loop_end, 0.0);
        });

        // handle keyboard
        if wc.is_editor_on_top(self.asset_id) {
            self.sfx_editor.handle_keyboard(ui, &mut sfx.samples, &mut loop_start, &mut loop_end);
        }

        sfx.loop_start = loop_start;
        sfx.loop_len = loop_end.saturating_sub(loop_start);
    }
}
