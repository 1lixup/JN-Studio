// Copyright (C) 2026 JN Studio
// SPDX-License-Identifier: GPL-3.0-or-later

//! TRIA Tune: native rendering of the supplied graphite/cyan three-zone interface.
use os_ui::{Font, Rect};
use super::FrameInfo;
use crate::app::{Action, State, Ui, Win};
use crate::icons::{self, Icon};

pub const SIZE: (f32, f32) = (350.0, 270.0);
pub const MIN_SIZE: (f32, f32) = (320.0, 240.0);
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

    // New TRIA Tune interface: flat graphite plugin surface, three balanced zones.
    // No legacy angled cheeks, old pitch-meter treatment, or previous panel decoration.
    ui.c.fill_rect(rr(10.0, 91.0, 660.0, 190.0), c(0x15191c));
    ui.c.stroke_rrect(rr(10.0, 91.0, 660.0, 190.0), 4.0, px(1.0), c(0x343d42));
    ui.c.fill_rect(rr(220.0, 99.0, 240.0, 174.0), c(0x101417));
    ui.c.stroke_rrect(rr(220.0, 99.0, 240.0, 174.0), 4.0, px(1.0), c(0x29343a));
    ui.c.text(fs(8.0), w.x + px(31.0), w.y + px(108.0), muted, "EXPRESSION");
    ui.c.text(fs(8.0), w.x + px(507.0), w.y + px(108.0), muted, "CHARACTER");

    // Expression controls stay on the left; Character controls (including Retune Speed) sit on the right.
    let side_knobs = [
        (82.0, 177.0, "FLEX-TUNE", format!("{}%", p.values[1]), 1usize, 200.0f32),
        (164.0, 177.0, "HUMANIZE", format!("{}%", p.values[2]), 2usize, 100.0),
        (500.0, 177.0, "NATURAL VIBRATO", format!("{:+}%", p.values[3]), 3usize, 200.0),
        (600.0, 177.0, "RETUNE SPEED", format!("{} ms", p.values[0]), 0usize, 400.0),
    ];
    for (x, y, name, value, idx, max) in side_knobs {
        let (kx, ky) = (w.x + px(x), w.y + px(y));
        let raw = if idx == 3 { (p.values[idx] + 100) as f32 } else { p.values[idx] as f32 };
        let amount = (raw / max).clamp(0.0, 1.0);
        let radius = if idx == 0 { 30.0 } else { 34.0 };
        ui.c.fill_circle(kx, ky, px(radius), c(0x0a0d0f));
        ui.c.stroke_circle(kx, ky, px(radius), px(1.5), c(0x59646a));
        ui.c.stroke_circle(kx, ky, px(radius - 5.0), px(2.0), c(0x303a40));
        ui.c.arc(kx, ky, px(radius - 5.0), -2.35, -2.35 + 4.70 * amount, px(2.8), cyan);
        ui.c.fill_circle(kx, ky, px(radius - 12.0), c(0x20272b));
        ui.c.fill_circle(kx, ky, px(radius - 17.0), c(0x151a1d));
        let a: f32 = -2.35_f32 + 4.70_f32 * amount;
        ui.c.polyline(&[(kx+a.cos()*px(radius-22.0),ky+a.sin()*px(radius-22.0)),(kx+a.cos()*px(radius-16.0),ky+a.sin()*px(radius-16.0))],px(2.0),cyan_hi);
        ui.c.text_center(fs(8.0), rr(x-42.0,y-6.0,84.0,13.0), c(0xe5e9ea), &value);
        ui.c.text_center(fs(6.5), rr(x-48.0,y+35.0,96.0,15.0), muted, name);
        ui.hit(rr(x-radius-2.0,y-radius-2.0,(radius+2.0)*2.0,(radius+2.0)*2.0), Action::AutoTune(idx), format!("{name}: adjust"));
    }

    // The display reads the meter written by the actual active TRIA Tune DSP instance.
    // Meter reads are atomic; the audio callback never waits for the UI.
    let (pitch_label, cents_label, pitch_status) =
        if let Some(meter) = p.slot.and_then(|(track, slot)| os_engine::effects::autotune::meter_for(track, slot)) {
            let pitch = meter.read().0;
            if pitch.is_finite() {
                let nearest = pitch.round() as i32;
                let cents = ((pitch - nearest as f32) * 100.0).round() as i32;
                (
                    os_dsp::plumbline::key_scale::note_name(nearest),
                    format!("{cents:+} cents"),
                    "TRACKING INPUT",
                )
            } else {
                ("—".to_string(), "— cents".to_string(), "NO PITCH")
            }
        } else {
            ("—".to_string(), "— cents".to_string(), "WAITING FOR DSP")
        };
    let (cx, cy) = (w.x + px(340.0), w.y + px(184.0));
    ui.c.fill_circle(cx, cy, px(76.0), c(0x090c0e));
    ui.c.stroke_circle(cx, cy, px(76.0), px(2.0), c(0x626d73));
    ui.c.stroke_circle(cx, cy, px(66.0), px(1.5), c(0x29343a));
    ui.c.arc(cx, cy, px(57.0), -2.35, 2.35, px(2.0), c(0x303b41));
    ui.c.fill_circle(cx, cy, px(48.0), c(0x12181b));
    ui.c.text_center(fs(8.0), rr(288.0, 143.0, 104.0, 14.0), muted, "LIVE PITCH");
    ui.c.text_center(fs(27.0), rr(286.0, 158.0, 108.0, 36.0), cyan_hi, &pitch_label);
    ui.c.text_center(fs(9.0), rr(300.0, 197.0, 80.0, 14.0), silver, &cents_label);
    ui.c.text_center(fs(7.0), rr(292.0, 218.0, 96.0, 12.0), muted, pitch_status);
    // Classic mode is a distinct character switch, as in the supplied interface.
    let classic = rr(482.0, 238.0, 128.0, 23.0);
    ui.c.fill_rrect(classic, 4.0, if p.classic { c(0x164b5b) } else { c(0x0b0f11) });
    ui.c.stroke_rrect(classic, 4.0, px(1.0), if p.classic { cyan } else { edge });
    ui.c.text_center(fs(8.0),classic,if p.classic {cyan_hi}else{muted},if p.classic {"CLASSIC  ON"}else{"CLASSIC  OFF"});
    ui.hit(classic,Action::AutoTune(10),"Toggle Classic mode");

    // Four compact advanced controls occupy their own strip, not the old button row.
    ui.c.text(fs(8.0),w.x+px(14.0),w.y+px(289.0),muted,"ADVANCED");
    for (i,(name,idx)) in [("THROAT",4usize),("TRANSPOSE",5),("VOICE",6),("AMOUNT",7)].iter().enumerate() {
        let x=12.0+i as f32*165.0;
        let r=rr(x,298.0,158.0,34.0);
        ui.c.fill_rrect(r,4.0,c(0x101518));
        ui.c.stroke_rrect(r,4.0,px(1.0),c(0x354047));
        let value=match idx {
            4=>format!("{}%",p.values[*idx]),
            5=>format!("{:+} st",p.values[*idx]),
            6=>["SOPRANO","ALTO/TENOR","LOW MALE","INSTRUMENT"][p.values[6].clamp(0,3) as usize].to_string(),
            _=>format!("{}%",p.values[*idx]),
        };
        ui.c.text(fs(7.0),w.x+px(x+8.0),w.y+px(302.0),muted,*name);
        ui.c.text(fs(10.0),w.x+px(x+8.0),w.y+px(317.0),cyan_hi,&value);
        ui.hit(r,Action::AutoTune(*idx),format!("{name}: adjust"));
    }

    // Two-octave piano: raised black keys over white keys, with active scale notes highlighted.
    let key_y = 338.0;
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

    ui.c.text(fs(7.5), w.x + px(13.0), w.y + px(418.0), muted, "TRIA TUNE  •  MONOPHONIC VOCAL CORRECTION");
    let grip = rr(650.0, 400.0, 28.0, 28.0);
    ui.c.stroke_circle(grip.cx(), grip.cy(), px(7.0), px(2.0), cyan);
    ui.hit(grip, Action::WinResize(Win::AutoTune, crate::app::EDGE_R | crate::app::EDGE_B), "Drag to resize Auto-Tune");
}
