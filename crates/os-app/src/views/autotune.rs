// Copyright (C) 2026 JN Studio
// SPDX-License-Identifier: GPL-3.0-or-later

//! TRIA Auto-Tune: classic Antares-inspired studio layout, retaining the existing controls.
use os_ui::{Font, Rect};
use super::FrameInfo;
use crate::app::{Action, State, Ui, Win};
use crate::icons::{self, Icon};

pub const SIZE: (f32, f32) = (680.0, 430.0);
pub const MIN_SIZE: (f32, f32) = (480.0, 330.0);
pub fn rect(s: &State) -> Rect { Rect::new(s.autotune.pos.0, s.autotune.pos.1, s.autotune.size.0, s.autotune.size.1) }
pub fn bounds(s: &State) -> Rect { rect(s).outset(2.0) }

pub fn paint(ui: &mut Ui, s: &State, _f: &FrameInfo) {
    let t = ui.t;
    let w = rect(s);
    let p = &s.autotune;
    // Keep the complete studio-style panel proportional when the floating window is resized.
    let k = (w.w / 680.0).min(w.h / 430.0);
    let px = |v: f32| v * k;
    let rr = |x: f32, y: f32, ww: f32, hh: f32| Rect::new(w.x + px(x), w.y + px(y), px(ww), px(hh));
    let fs = |v: f32| Font::new((v * k).max(8.0) as u16);
    let cyan = t.s(0x36c4e5);
    let cyan_dim = t.s(0x267f98);
    let muted = t.s(0x89949a);
    let panel = t.s(0x171a1d);
    let inset = t.s(0x0d1012);
    let edge = t.s(0x343b40);

    // Main chassis and restrained, non-futuristic header.
    ui.c.fill_rect(w, t.s(0x080a0b));
    ui.c.fill_rect(w.inset(px(2.0)), t.s(0x202428));
    ui.c.fill_rect(rr(2.0, 2.0, 676.0, 34.0), t.s(0x111518));
    ui.c.fill_rect(rr(2.0, 35.0, 676.0, 1.0), t.s(0x050607));
    ui.hit(w, Action::Swallow, "");
    ui.hit(rr(2.0, 2.0, 632.0, 32.0), Action::WinDrag(Win::AutoTune), "Drag to move Auto-Tune");
    ui.c.text(fs(17.0), w.x + px(14.0), w.y + px(10.0), t.text, "TRIA  |  AUTO-TUNE");
    let close = rr(654.0, 10.0, 13.0, 13.0);
    let hov = ui.hit(close.outset(px(4.0)), Action::CloseWin(Win::AutoTune), "Close Auto-Tune");
    icons::draw(ui.c, Icon::Close, close, if hov { cyan } else { muted });

    // Existing four top-level selectors remain unchanged and fully interactive.
    ui.c.text(fs(10.0), w.x + px(14.0), w.y + px(44.0), muted, "PITCH CORRECTION");
    let top = [
        ("INPUT TYPE", "ALTO / TENOR"),
        ("KEY", ["C","C#","D","D#","E","F","F#","G","G#","A","A#","B"][p.key]),
        ("SCALE", ["MAJOR","MINOR","HARM. MINOR","CHROMATIC"][p.scale]),
        ("MODE", if p.classic { "CLASSIC" } else { "STANDARD" }),
    ];
    for (i, (name, value)) in top.iter().enumerate() {
        let x = 14.0 + i as f32 * 164.0;
        let r = rr(x, 56.0, 154.0, 38.0);
        ui.c.fill_rect(r, inset);
        ui.c.stroke_rrect(r, 0.0, px(1.0), edge);
        ui.c.text(fs(9.0), w.x + px(x + 8.0), w.y + px(61.0), muted, *name);
        ui.c.text(fs(13.0), w.x + px(x + 8.0), w.y + px(76.0), cyan, *value);
        if i > 0 {
            ui.hit(r, Action::AutoTune(if i == 1 { 8 } else if i == 2 { 9 } else { 10 }), "Tap to change setting");
        }
    }

    // Dark, sculpted control bed: four existing knobs flank a large central tuning display.
    ui.c.fill_rect(rr(12.0, 105.0, 656.0, 180.0), t.s(0x121619));
    ui.c.stroke_rrect(rr(12.0, 105.0, 656.0, 180.0), 2.0, px(1.0), t.s(0x2c3439));
    ui.c.fill_rect(rr(14.0, 106.0, 652.0, 2.0), t.s(0x252d32));

    // Central circular meter. The current engine exposes the parameters here, not a live note
    // telemetry value, so the centre is deliberately branded rather than showing a false pitch.
    let cx = w.x + px(340.0);
    let cy = w.y + px(194.0);
    ui.c.fill_circle(cx, cy, px(83.0), t.s(0x090c0e));
    ui.c.stroke_circle(cx, cy, px(83.0), px(3.0), t.s(0x424b50));
    ui.c.stroke_circle(cx, cy, px(73.0), px(5.0), t.s(0x273239));
    ui.c.stroke_circle(cx, cy, px(66.0), px(2.0), cyan_dim);
    ui.c.fill_circle(cx, cy, px(56.0), t.s(0x17232a));
    ui.c.stroke_circle(cx, cy, px(55.0), px(1.0), t.s(0x3d5964));
    ui.c.text_center(fs(22.0), rr(286.0, 178.0, 108.0, 28.0), cyan, "TRIA");
    ui.c.text_center(fs(9.0), rr(290.0, 207.0, 100.0, 16.0), muted, "PITCH ENGINE");
    ui.c.fill_rrect(rr(311.0, 248.0, 58.0, 16.0), 3.0, t.s(0x20282d));
    ui.c.text_center(fs(8.0), rr(311.0, 248.0, 58.0, 16.0), muted, "TUNING");

    // Knobs retain their original parameter indices, values, labels and tap actions.
    let knobs = [
        (100.0, 157.0, "RETUNE SPEED", format!("{} ms", p.values[0]), 0usize),
        (215.0, 235.0, "FLEX-TUNE", format!("{} ct", p.values[1]), 1usize),
        (465.0, 157.0, "HUMANIZE", format!("{}%", p.values[2]), 2usize),
        (580.0, 235.0, "NATURAL VIBRATO", format!("{}%", p.values[3]), 3usize),
    ];
    for (x, y, name, value, idx) in knobs {
        let c_x = w.x + px(x);
        let c_y = w.y + px(y);
        ui.c.fill_circle(c_x, c_y, px(36.0), t.s(0x090c0e));
        ui.c.stroke_circle(c_x, c_y, px(36.0), px(3.0), t.s(0x4a555b));
        ui.c.stroke_circle(c_x, c_y, px(29.0), px(2.0), cyan_dim);
        ui.c.fill_circle(c_x, c_y, px(25.0), t.s(0x252c31));
        ui.c.fill_circle(c_x, c_y, px(19.0), t.s(0x1b2226));
        ui.c.text_center(fs(11.0), rr(x - 39.0, y - 7.0, 78.0, 16.0), t.text, &value);
        ui.c.text_center(fs(8.5), rr(x - 65.0, y + 40.0, 130.0, 15.0), muted, name);
        ui.hit(rr(x - 39.0, y - 39.0, 78.0, 78.0), Action::AutoTune(idx), format!("{name}: tap to adjust"));
    }

    // Existing secondary parameters stay in the same order and remain editable.
    for (i, (name, idx)) in [("THROAT",4usize),("TRANSPOSE",5),("VOICE",6),("AMOUNT",7)].iter().enumerate() {
        let x = 14.0 + i as f32 * 164.0;
        let r = rr(x, 294.0, 154.0, 34.0);
        ui.c.fill_rect(r, inset);
        ui.c.stroke_rrect(r, 0.0, px(1.0), edge);
        let value = match idx {
            4 | 7 => format!("{}%", p.values[*idx]),
            5 => format!("{:+} st", p.values[*idx]),
            _ => ["SOPRANO","ALTO/TENOR","LOW MALE","INSTRUMENT"][p.values[6].clamp(0,3) as usize].to_string(),
        };
        ui.c.text(fs(8.5), w.x + px(x + 7.0), w.y + px(298.0), muted, *name);
        ui.c.text(fs(11.0), w.x + px(x + 7.0), w.y + px(312.0), cyan, &value);
        ui.hit(r, Action::AutoTune(*idx), "Tap to adjust");
    }

    // Two-octave piano keyboard: white keys first, then raised black keys, preserving note toggles.
    let key_y = 342.0;
    let white_w = 652.0 / 14.0;
    let semitones = [0usize,2,4,5,7,9,11];
    for n in 0..14 {
        let octave = n / 7;
        let degree = semitones[n % 7];
        let pc = (octave * 12 + degree + p.key) % 12;
        let x = 14.0 + n as f32 * white_w;
        let enabled = match p.scale {
            0 => [0,2,4,5,7,9,11].contains(&pc),
            1 => [0,2,3,5,7,8,10].contains(&pc),
            2 => [0,2,3,5,7,8,11].contains(&pc),
            _ => p.notes & (1 << pc) != 0,
        };
        let r = rr(x, key_y, white_w - 1.0, 62.0);
        ui.c.fill_rect(r, if enabled { t.s(0xdce3e5) } else { t.s(0x8c969b) });
        ui.c.stroke_rrect(r, 0.0, px(1.0), t.s(0x50585d));
        if enabled { ui.c.fill_rect(Rect::new(r.x + px(1.0), r.bottom() - px(4.0), r.w - px(2.0), px(3.0)), cyan); }
        ui.hit(r, Action::AutoTune(11 + pc), "Toggle note in correction scale");
    }
    // Black-key positions between the corresponding white keys.
    for octave in 0..2 {
        for (between, pc0) in [(0usize,1usize),(1,3),(3,6),(4,8),(5,10)] {
            let x = 14.0 + (octave * 7) as f32 * white_w + (between as f32 + 1.0) * white_w - 7.0;
            let pc = (octave * 12 + pc0 + p.key) % 12;
            let enabled = match p.scale {
                0 => [0,2,4,5,7,9,11].contains(&pc),
                1 => [0,2,3,5,7,8,10].contains(&pc),
                2 => [0,2,3,5,7,8,11].contains(&pc),
                _ => p.notes & (1 << pc) != 0,
            };
            let r = rr(x, key_y, 14.0, 38.0);
            ui.c.fill_rect(r, if enabled { t.s(0x111518) } else { t.s(0x343b40) });
            ui.c.stroke_rrect(r, 0.0, px(1.0), t.s(0x050607));
            if enabled { ui.c.fill_rect(Rect::new(r.x + px(1.0), r.bottom() - px(3.0), r.w - px(2.0), px(2.0)), cyan_dim); }
            ui.hit(r, Action::AutoTune(11 + pc), "Toggle note in correction scale");
        }
    }

    ui.c.text(fs(8.5), w.x + px(14.0), w.y + px(414.0), muted, "TRIA PITCH ENGINE  •  MONOPHONIC VOCAL CORRECTION");
    let grip = rr(650.0, 400.0, 28.0, 28.0);
    ui.c.stroke_circle(grip.cx(), grip.cy(), px(7.0), px(2.0), cyan);
    ui.hit(grip, Action::WinResize(Win::AutoTune, crate::app::EDGE_R | crate::app::EDGE_B), "Drag to resize Auto-Tune");
}
