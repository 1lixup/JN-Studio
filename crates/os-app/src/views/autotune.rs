// Copyright (C) 2026 JN Studio
// SPDX-License-Identifier: GPL-3.0-or-later

//! TRIA Tune: native rendering of the supplied graphite/cyan three-zone interface.
use os_ui::{Font, Rect};
use super::FrameInfo;
use crate::app::{Action, State, Ui, Win};
use crate::icons::{self, Icon};

pub const SIZE: (f32, f32) = (860.0, 520.0);
pub const MIN_SIZE: (f32, f32) = (680.0, 440.0);
pub fn rect(s: &State) -> Rect { Rect::new(s.autotune.pos.0, s.autotune.pos.1, s.autotune.size.0, s.autotune.size.1) }
pub fn bounds(s: &State) -> Rect { rect(s).outset(2.0) }

pub fn paint(ui: &mut Ui, s: &State, _f: &FrameInfo) {
    let t = ui.t;
    let w = rect(s);
    let p = &s.autotune;
    let k = (w.w / 680.0).min(w.h / 430.0);
    let px = |v: f32| v * k;
    let rr = |x: f32, y: f32, ww: f32, hh: f32| Rect::new(w.x + px(x), w.y + px(y), px(ww), px(hh));
    let fs = |v: f32| Font::new((v * k).max(8.0) as u16);
    let c = |v| t.s(v);
    let cyan = c(0x36c4e5);
    let cyan_hi = c(0x55d8ef);
    let cyan_low = c(0x1c7187);
    let silver = c(0x778188);
    let muted = c(0x92999d);
    let black = c(0x080a0b);
    let inset = c(0x0b0d0f);
    let edge = c(0x41484c);

    // TRIA Tune graphite/cyan panel: branded header, tonal selectors, hero retune dial, four performance controls and piano keyboard.
    ui.c.fill_rect(w, black);
    ui.c.fill_rect(w.inset(px(2.0)), c(0x24282b));
    ui.c.fill_rect(rr(2.0, 2.0, 676.0, 36.0), c(0x111416));
    ui.c.fill_rect(rr(2.0, 36.0, 676.0, 1.0), c(0x050607));
    ui.hit(w, Action::Swallow, "");
    ui.hit(rr(2.0, 2.0, 630.0, 34.0), Action::WinDrag(Win::AutoTune), "Drag to move Auto-Tune");
    ui.c.text(fs(16.0), w.x + px(14.0), w.y + px(12.0), c(0xe0e4e5), "TRIA");
    ui.c.text(fs(10.0), w.x + px(53.0), w.y + px(16.0), muted, "TUNE  /  VOCAL PITCH CORRECTION");
    let close = rr(654.0, 12.0, 13.0, 13.0);
    let hov = ui.hit(close.outset(px(4.0)), Action::CloseWin(Win::AutoTune), "Close Auto-Tune");
    icons::draw(ui.c, Icon::Close, close, if hov { cyan } else { muted });

    // Compact selector strip, like a studio plugin's top control rail.
    let top = [
        ("INPUT TYPE", ["SOPRANO", "ALTO / TENOR", "LOW MALE", "INSTRUMENT"][p.values[6].clamp(0, 3) as usize]),
        ("KEY", ["C","C#","D","D#","E","F","F#","G","G#","A","A#","B"][p.key]),
        ("SCALE", ["MAJOR","MINOR","HARM. MINOR","CHROMATIC"][p.scale]),
    ];
    for (i, (name, value)) in top.iter().enumerate() {
        let x = 12.0 + i as f32 * 220.0;
        let r = rr(x, 48.0, 210.0, 35.0);
        ui.c.fill_rect(r, inset);
        ui.c.stroke_rrect(r, 0.0, px(1.0), edge);
        ui.c.text(fs(8.0), w.x + px(x + 7.0), w.y + px(53.0), muted, *name);
        ui.c.text(fs(12.0), w.x + px(x + 7.0), w.y + px(68.0), cyan_hi, *value);
        let action_index = match i { 0 => 6, 1 => 8, _ => 9 };
        ui.hit(r, Action::AutoTune(action_index), "Tap to change setting");
    }

    // Sculpted central control bed with angled side cheeks.
    ui.c.fill_rect(rr(10.0, 91.0, 660.0, 205.0), c(0x111416));
    ui.c.fill_polygon(&[
        (w.x + px(12.0),w.y + px(101.0)),(w.x + px(150.0),w.y + px(101.0)),
        (w.x + px(215.0),w.y + px(288.0)),(w.x + px(12.0),w.y + px(288.0))
    ], c(0x252a2e));
    ui.c.fill_polygon(&[
        (w.x + px(668.0),w.y + px(101.0)),(w.x + px(530.0),w.y + px(101.0)),
        (w.x + px(465.0),w.y + px(288.0)),(w.x + px(668.0),w.y + px(288.0))
    ], c(0x252a2e));
    ui.c.fill_rect(rr(212.0, 100.0, 256.0, 188.0), c(0x171b1e));
    ui.c.polyline(&[(w.x+px(150.0),w.y+px(101.0)),(w.x+px(215.0),w.y+px(288.0))],px(1.0),c(0x41484d));
    ui.c.polyline(&[(w.x+px(530.0),w.y+px(101.0)),(w.x+px(465.0),w.y+px(288.0))],px(1.0),c(0x41484d));
    ui.c.stroke_rrect(rr(10.0, 91.0, 660.0, 205.0), 1.0, px(1.0), c(0x30383d));

    // Large central tuning dial with engraved ticks and a restrained cyan scale.
    let (cx, cy) = (w.x + px(340.0), w.y + px(190.0));
    ui.c.fill_circle(cx, cy, px(91.0), c(0x090b0d));
    ui.c.stroke_circle(cx, cy, px(91.0), px(2.0), c(0x555d62));
    ui.c.fill_circle(cx, cy, px(82.0), c(0x161b1e));
    ui.c.stroke_circle(cx, cy, px(77.0), px(5.0), c(0x30383d));
    ui.c.arc(cx, cy, px(77.0), -2.42, 1.50, px(3.0), cyan_low);
    ui.c.arc(cx, cy, px(77.0), -0.92, 1.28, px(3.0), cyan);
    ui.c.fill_circle(cx, cy, px(65.0), c(0x0d1114));
    ui.c.stroke_circle(cx, cy, px(64.0), px(1.0), c(0x46545b));
    for i in 0..25 {
        let a = -2.45 + i as f32 * (4.90 / 24.0);
        let r0 = if i % 2 == 0 { 83.0 } else { 85.0 };
        let r1 = 89.0;
        let x0 = cx + a.cos() * px(r0);
        let y0 = cy + a.sin() * px(r0);
        let x1 = cx + a.cos() * px(r1);
        let y1 = cy + a.sin() * px(r1);
        ui.c.polyline(&[(x0,y0),(x1,y1)],px(if i % 2 == 0 {1.4} else {0.8}), if i % 4 == 0 { cyan } else { silver });
    }
    ui.c.text_center(fs(21.0), rr(292.0, 174.0, 96.0, 28.0), cyan_hi, "TRIA");
    ui.c.text_center(fs(8.0), rr(294.0, 202.0, 92.0, 16.0), muted, "PITCH METER");
    ui.c.fill_rrect(rr(312.0, 265.0, 56.0, 15.0), 3.0, c(0x090b0d));
    ui.c.text_center(fs(8.0), rr(312.0, 265.0, 56.0, 15.0), silver, "HOLD");

    // Expression controls at left and Character at right; Retune Speed remains the hero dial.
    ui.c.text(fs(8.0), w.x + px(34.0), w.y + px(105.0), muted, "EXPRESSION");
    ui.c.text(fs(8.0), w.x + px(518.0), w.y + px(105.0), muted, "CHARACTER");
    let knobs = [
        (82.0, 174.0, "FLEX-TUNE", format!("{} ct", p.values[1]), 1usize, 200.0f32),
        (165.0, 174.0, "HUMANIZE", format!("{}%", p.values[2]), 2usize, 100.0),
        (515.0, 174.0, "NATURAL VIBRATO", format!("{:+}%", p.values[3]), 3usize, 200.0),
    ];
    for (x, y, name, value, idx, max) in knobs {
        let (kx, ky) = (w.x + px(x), w.y + px(y));
        ui.c.fill_circle(kx, ky, px(39.0), c(0x101316));
        ui.c.stroke_circle(kx, ky, px(39.0), px(2.0), c(0x606a70));
        ui.c.stroke_circle(kx, ky, px(34.0), px(2.0), c(0x303a40));
        let rotary_value = if idx == 3 { (p.values[idx] + 100) as f32 } else { p.values[idx] as f32 };
        let rotary = (rotary_value / max).clamp(0.0, 1.0);
        ui.c.arc(kx, ky, px(33.0), -2.35, 3.85 * rotary, px(3.0), cyan);
        ui.c.fill_circle(kx, ky, px(28.0), c(0x090b0d));
        ui.c.stroke_circle(kx, ky, px(26.0), px(1.0), c(0x4b555b));
        ui.c.fill_circle(kx, ky, px(22.0), c(0x242a2e));
        ui.c.fill_circle(kx, ky, px(17.0), c(0x1a2024));
        let angle = -2.35 + 3.85 * rotary;
        ui.c.polyline(&[(kx + angle.cos()*px(18.0),ky + angle.sin()*px(18.0)),(kx + angle.cos()*px(24.0),ky + angle.sin()*px(24.0))],px(2.0),cyan_hi);
        ui.c.text_center(fs(10.0), rr(x - 36.0, y - 7.0, 72.0, 15.0), c(0xe0e4e5), &value);
        ui.c.text_center(fs(8.0), rr(x - 61.0, y + 42.0, 122.0, 14.0), muted, name);
        ui.hit(rr(x - 40.0, y - 40.0, 80.0, 80.0), Action::AutoTune(idx), format!("{name}: drag vertically to adjust"));
    }

    // Advanced controls already supported by the native engine.
    // Detune and independent Tracking are not exposed in its current parameter state.
    ui.c.text(fs(8.0), w.x + px(14.0), w.y + px(294.0), muted, "ADVANCED");
    for (i, (name, idx)) in [("THROAT",4usize),("TRANSPOSE",5),("INPUT TYPE",6),("AMOUNT",7)].iter().enumerate() {
        let x = 12.0 + i as f32 * 165.0;
        let r = rr(x, 302.0, 158.0, 31.0);
        ui.c.fill_rect(r, inset);
        ui.c.stroke_rrect(r, 0.0, px(1.0), edge);
        let value = match idx {
            4 | 7 => format!("{}%", p.values[*idx]),
            5 => format!("{:+} st", p.values[*idx]),
            _ => ["SOPRANO","ALTO/TENOR","LOW MALE","INSTRUMENT"][p.values[6].clamp(0,3) as usize].to_string(),
        };
        ui.c.text(fs(7.5), w.x + px(x + 7.0), w.y + px(306.0), muted, *name);
        ui.c.text(fs(10.0), w.x + px(x + 7.0), w.y + px(319.0), cyan_hi, &value);
        ui.hit(r, Action::AutoTune(*idx), "Tap to adjust");
    }
    let classic = rr(535.0, 238.0, 105.0, 24.0);
    ui.c.fill_rrect(classic, 3.0, if p.classic { cyan_low } else { inset });
    ui.c.stroke_rrect(classic, 3.0, px(1.0), if p.classic { cyan } else { edge });
    ui.c.text_center(fs(8.0), classic, if p.classic { cyan_hi } else { muted }, if p.classic { "CLASSIC  ON" } else { "CLASSIC  OFF" });
    ui.hit(classic, Action::AutoTune(10), "Toggle Classic mode");

    // Two-octave piano: raised black keys over white keys, with active scale notes highlighted.
    let key_y = 340.0;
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
        let r = rr(x, key_y, white_w - 1.0, 64.0);
        ui.c.fill_rect(r, if enabled { c(0xe4e6e7) } else { c(0x9ba2a5) });
        ui.c.stroke_rrect(r, 0.0, px(1.0), c(0x4b5155));
        if enabled { ui.c.fill_rect(Rect::new(r.x + px(1.0), r.bottom() - px(4.0), r.w - px(2.0), px(3.0)), cyan); }
        ui.hit(r, Action::AutoTune(11 + pc), "Toggle note in correction scale");
    }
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
            let r = rr(x, key_y, 14.0, 39.0);
            ui.c.fill_rect(r, if enabled { c(0x101316) } else { c(0x343b40) });
            ui.c.stroke_rrect(r, 0.0, px(1.0), black);
            if enabled { ui.c.fill_rect(Rect::new(r.x + px(1.0), r.bottom() - px(3.0), r.w - px(2.0), px(2.0)), cyan_low); }
            ui.hit(r, Action::AutoTune(11 + pc), "Toggle note in correction scale");
        }
    }

    ui.c.text(fs(7.5), w.x + px(13.0), w.y + px(418.0), muted, "TRIA PITCH ENGINE  •  MONOPHONIC VOCAL CORRECTION");
    let grip = rr(650.0, 400.0, 28.0, 28.0);
    ui.c.stroke_circle(grip.cx(), grip.cy(), px(7.0), px(2.0), cyan);
    ui.hit(grip, Action::WinResize(Win::AutoTune, crate::app::EDGE_R | crate::app::EDGE_B), "Drag to resize Auto-Tune");
}
