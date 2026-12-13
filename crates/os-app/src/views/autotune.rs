// Copyright (C) 2026 JN Studio
// SPDX-License-Identifier: GPL-3.0-or-later

//! TRIA Auto-Tune: classic graphite panel, cyan accents and a piano keyboard.
use os_ui::{Font, Rect};
use super::FrameInfo;
use crate::app::{Action, State, Ui, Win};
use crate::icons::{self, Icon};

pub const SIZE: (f32, f32) = (680.0, 430.0);
pub fn rect(s: &State) -> Rect { Rect::new(s.autotune.pos.0, s.autotune.pos.1, SIZE.0, SIZE.1) }
pub fn bounds(s: &State) -> Rect { rect(s).outset(2.0) }

pub fn paint(ui: &mut Ui, s: &State, _f: &FrameInfo) {
    let t=ui.t; let w=rect(s); let p=&s.autotune;
    let cyan=t.s(0x55c9e8); let muted=t.s(0x8b969d);
    ui.c.fill_rect(w,t.s(0x111518)); ui.c.fill_rect(w.inset(1.0),t.s(0x20272b));
    ui.c.fill_rect(Rect::new(w.x+1.0,w.y+1.0,w.w-2.0,30.0),t.s(0x171d21));
    ui.hit(w,Action::Swallow,"");
    ui.hit(Rect::new(w.x+1.0,w.y+1.0,w.w-44.0,29.0),Action::WinDrag(Win::AutoTune),"Drag to move Auto-Tune");
    ui.c.text(Font::new(17),w.x+14.0,w.y+7.0,t.text,"TRIA  |  AUTO-TUNE");
    let close=Rect::new(w.right()-25.0,w.y+7.0,14.0,14.0);
    let hov=ui.hit(close.outset(4.0),Action::CloseWin(Win::AutoTune),"Close Auto-Tune");
    icons::draw(ui.c,Icon::Close,close,if hov{cyan}else{muted});
    ui.c.text(Font::new(12),w.x+14.0,w.y+39.0,muted,"PITCH CORRECTION");
    // Top setup strip
    for (i,(name,value)) in [( "INPUT TYPE","ALTO / TENOR"),("KEY",["C","C#","D","D#","E","F","F#","G","G#","A","A#","B"][p.key]),("SCALE",["MAJOR","MINOR","HARM. MINOR","CHROMATIC"][p.scale]),("MODE",if p.classic{"CLASSIC"}else{"STANDARD"})].iter().enumerate() {
        let x=w.x+14.0+i as f32*164.0; let r=Rect::new(x,w.y+58.0,154.0,43.0);
        ui.c.fill_rect(r,t.s(0x141a1e)); ui.c.stroke_rrect(r,0.0,1.0,t.s(0x38434a));
        ui.c.text(Font::new(10),x+8.0,w.y+63.0,muted,*name);
        ui.c.text(Font::new(14),x+8.0,w.y+79.0,cyan,*value);
        if i>0 {ui.hit(r,Action::AutoTune( if i==1{8}else if i==2{9}else{10}),"Tap to change setting");}
    }
    // Four classic knobs, plus two lower controls. Circular dials use the approved restrained hardware style.
    let knobs=[("RETUNE SPEED",format!("{} ms",p.values[0]),0usize),("FLEX-TUNE",format!("{} ct",p.values[1]),1),("HUMANIZE",format!("{}%",p.values[2]),2),("NATURAL VIBRATO",format!("{}%",p.values[3]),3)];
    for (i,(name,value,idx)) in knobs.iter().enumerate(){
        let cx=w.x+100.0+i as f32*160.0; let cy=w.y+190.0;
        ui.c.fill_circle(cx,cy,43.0,t.s(0x101518)); ui.c.stroke_circle(cx,cy,43.0,3.0,t.s(0x4b5960));
        ui.c.stroke_circle(cx,cy,35.0,2.0,cyan);
        ui.c.fill_circle(cx,cy,29.0,t.s(0x252e33));
        ui.c.text_center(Font::new(14),Rect::new(cx-34.0,cy-7.0,68.0,18.0),t.text,&value);
        ui.c.text_center(Font::new(10),Rect::new(cx-70.0,cy+51.0,140.0,15.0),muted,*name);
        ui.hit(Rect::new(cx-48.0,cy-48.0,96.0,96.0),Action::AutoTune(*idx),format!("{name}: tap to adjust"));
    }
    for (i,(name,idx)) in [("THROAT",4usize),("TRANSPOSE",5),("VOICE",6),("AMOUNT",7)].iter().enumerate(){
        let x=w.x+14.0+i as f32*164.0; let r=Rect::new(x,w.y+276.0,154.0,38.0);
        ui.c.fill_rect(r,t.s(0x151c20)); ui.c.stroke_rrect(r,0.0,1.0,t.s(0x39464d));
        let value=match idx {4|7=>format!("{}%",p.values[*idx]),5=>format!("{:+} st",p.values[*idx]),_=>["SOPRANO","ALTO/TENOR","LOW MALE","INSTRUMENT"][p.values[6].clamp(0,3) as usize].to_string()};
        ui.c.text(Font::new(10),x+8.0,w.y+281.0,muted,*name);
        ui.c.text(Font::new(13),x+8.0,w.y+296.0,cyan,&value);
        ui.hit(r,Action::AutoTune(*idx),"Tap to adjust");
    }
    // Piano keyboard, chromatic; active scale tones are cyan.
    let ky=w.y+332.0; let kw=(w.w-28.0)/24.0;
    for n in 0..24 {
        let pc=(n+p.key)%12; let black=[1,3,6,8,10].contains(&pc);
        let r=Rect::new(w.x+14.0+n as f32*kw,ky,kw-1.0,if black{49.0}else{65.0});
        let enabled=match p.scale{0=>[0,2,4,5,7,9,11].contains(&pc),1=>[0,2,3,5,7,8,10].contains(&pc),2=>[0,2,3,5,7,8,11].contains(&pc),_=>p.notes & (1 << pc) != 0};
        ui.c.fill_rect(r,if black{t.s(0x101416)}else if enabled{t.s(0xdde6e9)}else{t.s(0x8c999f)});
        if enabled{ui.c.fill_rect(Rect::new(r.x+1.0,r.bottom()-4.0,r.w-2.0,3.0),cyan);}
        ui.hit(r,Action::AutoTune(11+pc),"Toggle note in correction scale");
    }
    ui.c.text(Font::new(10),w.x+14.0,w.y+409.0,muted,"TRIA PITCH ENGINE  •  MONOPHONIC VOCAL CORRECTION");
}
