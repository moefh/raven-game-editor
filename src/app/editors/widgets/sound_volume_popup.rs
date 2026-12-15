pub struct SoundVolumePopupWidget {
    pub close: bool,
    egui_id: egui::Id,
}

impl SoundVolumePopupWidget {
    pub fn new(egui_id: egui::Id) -> Self{
        SoundVolumePopupWidget {
            egui_id,
            close: false,
        }
    }

    pub fn show(&mut self, response: &egui::Response, volume: &mut f32) {
        self.close = false;
        egui::containers::Popup::menu(response)
            .id(self.egui_id)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                ui.add(
                    egui::Slider::new(volume, 0.0..=1.0)
                        .orientation(egui::SliderOrientation::Vertical)
                        .show_value(false)
                );
            });
    }
}
