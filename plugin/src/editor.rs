// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (1@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The SONIC front panel, as its XTM face (DIST.WBSps.ca/web/SONIC.ts): the big red MAGIC knob, the amber HEAT lamp,
//! the red IN key at the foot (176 units across × 620 down, as the other module plugins).

use crate::plugin::{ParamsSonic, Telemetry};
use nih_plug::prelude::*;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use wbs_panel::egui::{self, Frame};
use wbs_panel::nih_plug_egui::{create_egui_editor, EguiState};
use wbs_panel::{ink, Button, Cap, Face, Led, Size};

const W: f32 = 176.0;
const LEN: f32 = 620.0;

pub fn default_state() -> Arc<EguiState> {
    EguiState::from_size(236, 806)
}

pub fn create(params: Arc<ParamsSonic>, tel: Arc<Telemetry>) -> Option<Box<dyn Editor>> {
    create_egui_editor(params.editor_state.clone(), (), |_, _| {}, move |ctx, setter, _| {
        egui::CentralPanel::default().frame(Frame::NONE.fill(ink::RACK)).show(ctx, |ui| {
            let f = Face::fit_size(ui.max_rect().shrink(8.0), W, LEN);
            f.panel(ui.painter(), "SONIC");
            draw(ui, &f, setter, &params, &tel);
        });
        ctx.request_repaint_after(std::time::Duration::from_millis(33));
    })
}

fn draw(ui: &mut egui::Ui, f: &Face, s: &ParamSetter, p: &ParamsSonic, t: &Telemetry) {
    let text = |ui: &egui::Ui, a: f32, d: f32, txt: &str, size: f32| {
        let (x, y) = f.at(a, d);
        f.text(ui.painter(), x, y, txt, size, ink::LABEL)
    };
    let (x, y) = f.at(88.0, 170.0);
    let scale: Vec<(f32, &str)> = (0..=10).map(|i| (i as f32 / 10.0, ["0", "", "", "", "", "5", "", "", "", "", "10"][i])).collect();
    f.knob(ui, s, &p.magic, x, y, Size::Large, Cap::Red, &scale, 11);
    text(ui, 88.0, 250.0, "MAGIC", 12.0);
    let heat = f32::from_bits(t.heat.load(Ordering::Relaxed));
    let (x, y) = f.at(88.0, 330.0);
    f.led(ui.painter(), x, y, Led::Amber, wbs_inserts::sonic::Sonic::heat_lit(p.insert.value(), heat));
    text(ui, 88.0, 352.0, "HEAT", 8.5);
    let (x, y) = f.at(88.0, 500.0);
    f.push(ui, s, &p.insert, x, y, Size::Large, Button::Red);
    text(ui, 88.0, 535.0, "IN", 9.0);
    text(ui, 88.0, 572.0, "DISTORTION", 8.0);
}
