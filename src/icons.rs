//! Small inline vector icons used by the native Lenz UI.
use crate::groups::Group;
use eframe::egui::{self, Color32, Pos2, Rect, Stroke};
use std::f32::consts::TAU;

fn pt(r: Rect, x: f32, y: f32) -> Pos2 {
    Pos2::new(r.left() + r.width() * x, r.top() + r.height() * y)
}
fn line(p: &egui::Painter, a: Pos2, b: Pos2, w: f32, c: Color32) {
    p.line_segment([a, b], Stroke::new(w, c));
}
fn poly(p: &egui::Painter, pts: &[Pos2], w: f32, c: Color32, closed: bool) {
    for pair in pts.windows(2) { line(p, pair[0], pair[1], w, c); }
    if closed && pts.len() > 2 { line(p, *pts.last().unwrap(), pts[0], w, c); }
}
fn circle(p: &egui::Painter, c: Pos2, r: f32, w: f32, color: Color32) {
    p.circle_stroke(c, r, Stroke::new(w, color));
}

pub fn camera_outline(p: &egui::Painter, r: Rect, c: Color32, w: f32) {
    p.rect_stroke(r.shrink2(egui::vec2(r.width()*0.2, r.height()*0.25)), 2.0, Stroke::new(w,c), egui::StrokeKind::Inside);
    poly(p, &[pt(r,0.62,0.36), pt(r,0.88,0.22), pt(r,0.88,0.78), pt(r,0.62,0.64)], w, c, true);
}

pub fn group_icon(g: Group) -> fn(&egui::Painter, Rect, Color32, f32) {
    match g {
        Group::All => |p,r,c,w| {
            for y in 0..2 { for x in 0..2 {
                p.rect_stroke(Rect::from_min_max(pt(r,0.08+x as f32*0.48,0.08+y as f32*0.48),pt(r,0.42+x as f32*0.48,0.42+y as f32*0.48)),2.0,Stroke::new(w,c),egui::StrokeKind::Inside);
            }}
        },
        Group::Indoor => |p,r,c,w| {
            poly(p,&[pt(r,0.08,0.48),pt(r,0.5,0.1),pt(r,0.92,0.48)],w,c,false);
            poly(p,&[pt(r,0.2,0.42),pt(r,0.2,0.9),pt(r,0.8,0.9),pt(r,0.8,0.42)],w,c,true);
            p.rect_stroke(Rect::from_min_max(pt(r,0.43,0.62),pt(r,0.58,0.9)),1.0,Stroke::new(w,c),egui::StrokeKind::Inside);
        },
        Group::Outdoor => |p,r,c,w| {
            let center=r.center(); let rad=r.width().min(r.height())*0.32;
            circle(p,center,rad,w,c); p.circle_filled(center,rad*0.22,c);
            for i in 0..8 { let a=i as f32*TAU/8.0; line(p,center+egui::vec2(a.cos(),a.sin())*rad*1.25,center+egui::vec2(a.cos(),a.sin())*rad*1.65,w,c); }
        },
        Group::Utility => |p,r,c,w| {
            poly(p,&[pt(r,0.58,0.04),pt(r,0.2,0.55),pt(r,0.46,0.55),pt(r,0.38,0.96),pt(r,0.82,0.38),pt(r,0.55,0.38)],w,c,true);
        },
    }
}

pub fn grid_layout(p: &egui::Painter, r: Rect, cols: usize, rows: usize, c: Color32, w: f32) {
    let gx=0.12; let gy=0.12; let gapx=0.08; let gapy=0.08;
    let cw=(1.0-2.0*gx-gapx*(cols.saturating_sub(1)) as f32)/cols.max(1) as f32;
    let ch=(1.0-2.0*gy-gapy*(rows.saturating_sub(1)) as f32)/rows.max(1) as f32;
    for y in 0..rows { for x in 0..cols {
        let x0=gx+x as f32*(cw+gapx); let y0=gy+y as f32*(ch+gapy);
        p.rect_stroke(Rect::from_min_max(pt(r,x0,y0),pt(r,x0+cw,y0+ch)),1.5,Stroke::new(w,c),egui::StrokeKind::Inside);
    }}
}

pub fn sliders(p: &egui::Painter, r: Rect, c: Color32, w: f32) {
    for (y,x) in [(0.22,0.68),(0.50,0.34),(0.78,0.58)] {
        line(p,pt(r,0.08,y),pt(r,x-0.13,y),w,c); line(p,pt(r,x+0.13,y),pt(r,0.92,y),w,c);
        p.circle_filled(pt(r,x,y),r.width().max(r.height())*0.085+w*0.4,c);
    }
}
pub fn chevrons_left(p: &egui::Painter,r:Rect,c:Color32,w:f32) {
    poly(p,&[pt(r,0.48,0.16),pt(r,0.20,0.5),pt(r,0.48,0.84)],w,c,false);
    poly(p,&[pt(r,0.80,0.16),pt(r,0.52,0.5),pt(r,0.80,0.84)],w,c,false);
}
pub fn chevrons_right(p: &egui::Painter,r:Rect,c:Color32,w:f32) {
    poly(p,&[pt(r,0.20,0.16),pt(r,0.48,0.5),pt(r,0.20,0.84)],w,c,false);
    poly(p,&[pt(r,0.52,0.16),pt(r,0.80,0.5),pt(r,0.52,0.84)],w,c,false);
}
pub fn search(p:&egui::Painter,r:Rect,c:Color32,w:f32) {
    circle(p,pt(r,0.42,0.42),r.width().min(r.height())*0.27,w,c); line(p,pt(r,0.63,0.63),pt(r,0.88,0.88),w,c);
}
pub fn close(p:&egui::Painter,r:Rect,c:Color32,w:f32) {
    line(p,pt(r,0.24,0.24),pt(r,0.76,0.76),w,c); line(p,pt(r,0.76,0.24),pt(r,0.24,0.76),w,c);
}
pub fn eye(p:&egui::Painter,r:Rect,c:Color32,w:f32,off:bool) {
    let mut top=Vec::new(); let mut bot=Vec::new();
    for i in 0..=12 { let t=i as f32/12.0; let x=0.08+0.84*t; let d=(t*std::f32::consts::PI).sin()*0.30; top.push(pt(r,x,0.5-d)); bot.push(pt(r,x,0.5+d)); }
    poly(p,&top,w,c,false); poly(p,&bot,w,c,false); circle(p,pt(r,0.5,0.5),r.width().min(r.height())*0.125,w,c);
    if off { line(p,pt(r,0.16,0.16),pt(r,0.84,0.84),w,c); }
}
