// Copyright (C) 2026 JN Studio
// SPDX-License-Identifier: GPL-3.0-or-later

//! TRIA Auto-Tune: classic graphite panel, cyan accents and a piano keyboard.
use os_ui::{Font, Rect};
use super::FrameInfo;
use crate::app::{Action, State, Ui, Win};
use crate::icons::{self, Icon};

pub const SIZE: (f32, f32) = (560.0, 354.0);
pub const MIN_SIZE: (f32, f32) = (360.0, 230.0);
pub fn rect(s: &State) -> Rect { Rect::new(s.autotune.pos.0, s.autotune.pos.1, s.autotune.size.0, s.autotune.size.1) }
pub fn bounds(s: &State) -> Rect { rect(s).outset(2.0) }

pub fn paint(ui: &mut Ui, s: &State, _f: &FrameInfo) {
    let t=ui.t; let w=rect(s); let p=&s.autotune;
    // Scale the complete approved layout uniformly to the current floating-window size.
    let k=(w.w/680.0).min(w.h/430.0);
    let px=|v:f32| v*k;
    let rr=|x:f32,y:f32,ww:f32,hh:f32| Rect::new(w.x+px(x),w.y+px(y),px(ww),px(hh));
    let fs=|v:f32| Font::new((v*k).max(8.0) as u16);
    let cyan=t.s(0x55c9e8); let muted=t.s(0x8b969d);
    ui.c.fill_rect(w,t.s(0x111518)); ui.c.fill_rect(w.inset(1.0),t.s(0x20272b));
    ui.c.fill_rect(rr(1.0,1.0,678.0,30.0),t.s(0x171d21));
    ui.hit(w,Action::Swallow,"");
    ui.hit(rr(1.0,1.0,630.0,29.0),Action::WinDrag(Win::AutoTune),"Drag to move Auto-Tune");
    ui.c.text(fs(17.0),w.x+px(14.0),w.y+px(7.0),t.text,"TRIA  |  AUTO-TUNE");
    let close=rr(655.0,7.0,14.0,14.0);
    let hov=ui.hit(close.outset(px(4.0)),Action::CloseWin(Win::AutoTune),"Close Auto-Tune");
    icons::draw(ui.c,Icon::Close,close,if hov{cyan}else{muted});
    ui.c.text(fs(12.0),w.x+px(14.0),w.y+px(39.0),muted,"PITCH CORRECTION");
    for (i,(name,value)) in [("INPUT TYPE","ALTO / TENOR"),("KEY",["C","C#","D","D#","E","F","F#","G","G#","A","A#","B"][p.key]),("SCALE",["MAJOR","MINOR","HARM. MINOR","CHROMATIC"][p.scale]),("MODE",if p.classic{"CLASSIC"}else{"STANDARD"})].iter().enumerate() {
        let x=14.0+i as f32*164.0; let r=rr(x,58.0,154.0,43.0);
        ui.c.fill_rect(r,t.s(0x141a1e)); ui.c.stroke_rrect(r,0.0,px(1.0),t.s(0x38434a));
        ui.c.text(fs(10.0),w.x+px(x+8.0),w.y+px(63.0),muted,*name);
        ui.c.text(fs(14.0),w.x+px(x+8.0),w.y+px(79.0),cyan,*value);
        if i>0 {ui.hit(r,Action::AutoTune(if i==1{8}else if i==2{9}else{10}),"Tap to change setting");}
    }
    let knobs=[("RETUNE SPEED",format!("{} ms",p.values[0]),0usize),("FLEX-TUNE",format!("{} ct",p.values[1]),1),("HUMANIZE",format!("{}%",p.values[2]),2),("NATURAL VIBRATO",format!("{}%",p.values[3]),3)];
    for (i,(name,value,idx)) in knobs.iter().enumerate(){
        let cx=w.x+px(100.0+i as f32*160.0); let cy=w.y+px(190.0);
        ui.c.fill_circle(cx,cy,px(43.0),t.s(0x101518)); ui.c.stroke_circle(cx,cy,px(43.0),px(3.0),t.s(0x4b5960));
        ui.c.stroke_circle(cx,cy,px(35.0),px(2.0),cyan); ui.c.fill_circle(cx,cy,px(29.0),t.s(0x252e33));
        ui.c.text_center(fs(14.0),rr(100.0+i as f32*160.0-34.0,183.0,68.0,18.0),t.text,&value);
        ui.c.text_center(fs(10.0),rr(100.0+i as f32*160.0-70.0,241.0,140.0,15.0),muted,*name);
        ui.hit(rr(52.0+i as f32*160.0,142.0,96.0,96.0),Action::AutoTune(*idx),format!("{name}: tap to adjust"));
    }
    for (i,(name,idx)) in [("THROAT",4usize),("TRANSPOSE",5),("VOICE",6),("AMOUNT",7)].iter().enumerate(){
        let x=14.0+i as f32*164.0; let r=rr(x,276.0,154.0,38.0);
        ui.c.fill_rect(r,t.s(0x151c20)); ui.c.stroke_rrect(r,0.0,px(1.0),t.s(0x39464d));
        let value=match idx {4|7=>format!("{}%",p.values[*idx]),5=>format!("{:+} st",p.values[*idx]),_=>["SOPRANO","ALTO/TENOR","LOW MALE","INSTRUMENT"][p.values[6].clamp(0,3) as usize].to_string()};
        ui.c.text(fs(10.0),w.x+px(x+8.0),w.y+px(281.0),muted,*name);
        ui.c.text(fs(13.0),w.x+px(x+8.0),w.y+px(296.0),cyan,&value);
        ui.hit(r,Action::AutoTune(*idx),"Tap to adjust");
    }
    let ky=332.0; let kw=(680.0-28.0)/24.0;
    for n in 0..24 {
        let pc=(n+p.key)%12; let black=[1,3,6,8,10].contains(&pc);
        let r=rr(14.0+n as f32*kw,ky,kw-1.0,if black{49.0}else{65.0});
        let enabled=match p.scale{0=>[0,2,4,5,7,9,11].contains(&pc),1=>[0,2,3,5,7,8,10].contains(&pc),2=>[0,2,3,5,7,8,11].contains(&pc),_=>p.notes & (1 << pc) != 0};
        ui.c.fill_rect(r,if black{t.s(0x101416)}else if enabled{t.s(0xdde6e9)}else{t.s(0x8c999f)});
        if enabled{ui.c.fill_rect(Rect::new(r.x+px(1.0),r.bottom()-px(4.0),r.w-px(2.0),px(3.0)),cyan);}
        ui.hit(r,Action::AutoTune(11+pc),"Toggle note in correction scale");
    }
    ui.c.text(fs(10.0),w.x+px(14.0),w.y+px(409.0),muted,"TRIA PITCH ENGINE  •  MONOPHONIC VOCAL CORRECTION");
    // Large touch target for resizing the floating panel from its bottom-right corner.
    let grip=rr(650.0,400.0,28.0,28.0);
    ui.c.stroke_circle(grip.cx(),grip.cy(),px(7.0),px(2.0),cyan);
    ui.hit(grip,Action::WinResize(Win::AutoTune,crate::app::EDGE_R|crate::app::EDGE_B),"Drag to resize Auto-Tune");
}
