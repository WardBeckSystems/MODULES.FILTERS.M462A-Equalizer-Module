// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M462A front panel: the module's face as the XTM (Ward-Beck XTM console) draws it (face.json, written by the XTM's
//! tools/plugin-faces.mjs from Filters.WBSps.ca/web/M462A.ts), its keys and knobs on this plugin's parameters.

use crate::plugin::{Params462A};
use nih_plug::prelude::*;
use std::sync::{Arc, LazyLock};
use wbs_panel::egui::{self, Frame};
use wbs_panel::nih_plug_egui::{create_egui_editor, EguiState};
use wbs_panel::{Bind, Rack, Wiring};

static RACK: LazyLock<Rack> = LazyLock::new(|| Rack::new(include_str!("../face.json")));

pub fn default_state() -> Arc<EguiState> {
    let (width, height) = RACK.size(1.5);
    EguiState::from_size(width, height)
}

struct Wired<'a> {
    parameters: &'a Params462A,
}

impl Wiring for Wired<'_> {
    fn bind(&self, key: &str) -> Option<Bind> {
        let parameters = self.parameters;
        Some(match key {
            "eq_in" => Bind::parameter(&parameters.equalizer_in),
            "lf_gain_db" => Bind::parameter(&parameters.low_gain),
            "lf_150" => Bind::parameter(&parameters.low_at_150_hertz),
            "lf_shelf" => Bind::parameter(&parameters.low_shelf),
            "mid_hz" => Bind::parameter(&parameters.mid_frequency),
            "mid_q" => Bind::parameter(&parameters.mid_quality_factor),
            "mid_gain_db" => Bind::parameter(&parameters.mid_gain),
            "hf_gain_db" => Bind::parameter(&parameters.high_gain),
            "hf_10k" => Bind::parameter(&parameters.high_at_10_kilohertz),
            "drive_pct" => Bind::parameter(&parameters.drive),
            _ => return None,
        })
    }

    fn meter(&self, name: &str) -> f32 {
        let _ = name;
        0.0
    }
}

pub fn create(params: Arc<Params462A>) -> Option<Box<dyn Editor>> {
    create_egui_editor(params.editor_state.clone(), (), |context, _| wbs_panel::setup(context), move |context, setter, _| {
        egui::CentralPanel::default().frame(Frame::NONE).show(context, |ui| {
            RACK.show(ui, setter, &Wired { parameters: &params });
        });
        context.request_repaint_after(std::time::Duration::from_millis(33));
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every knob and key of the face turns one of this plugin's parameters.
    #[test]
    fn the_face_is_wired() {
        let parameters = Params462A::default();
        let wiring = Wired { parameters: &parameters };
        for key in RACK.faces[0].keys() {
            assert!(wiring.bind(key).is_some(), "{key} has no parameter");
        }
    }
}
