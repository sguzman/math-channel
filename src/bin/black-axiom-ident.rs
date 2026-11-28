//! Black Axiom channel ident — first motion proof, native 1440p60.
use oxframe::prelude::*;
use std::f64::consts::TAU;

fn bone()->Color {color!("#F2F2F0")}
fn silver()->Color {color!("#9A9FA6")}
fn red()->Color {color!("#FF4048")}
fn grid()->Color {color!("#202126")}

#[oxframe::scene]
async fn ident(view:View) {
    // All canonical coordinates taken from branding/assets/axiom-mark.svg.
    let field=view.add(Group::new().opacity(0.0));
    for j in -19..=19 {
        let x=64.0*j as f64;
        field.add(Line::new().points([(x,-656.0),(x,656.0)]).stroke(grid()).line_width(1.0));
    }
    for j in -10..=10 {
        let y=64.0*j as f64;
        field.add(Line::new().points([(-1216.0,y),(1216.0,y)]).stroke(grid()).line_width(1.0));
    }
    let mark=view.add(Group::new().y(-170.0));
    let s=2.5_f64;
    let cy=(135.9230485-128.0)*s;
    let radius=51.9615242*s;
    let apex=(0.0,(32.0-128.0)*s);
    let right=(90.0*s,(187.8845727-128.0)*s);
    let left=(-90.0*s,(187.8845727-128.0)*s);
    let axes=mark.add(Group::new().opacity(0.0));
    axes.add(Line::new().points([(0.0,-278.0),(0.0,270.0)]).stroke(silver()).line_width(2.0).opacity(0.6));
    axes.add(Line::new().points([(-270.0,cy),(270.0,cy)]).stroke(silver()).line_width(2.0).opacity(0.6));
    for j in 0..108 {
        let t=TAU*j as f64/108.0;
        axes.add(Circle::new().size(3.0).fill(silver()).x(101.0*s*t.cos()).y(cy+101.0*s*t.sin()).opacity(0.42));
    }
    let tri=mark.add(Group::new().opacity(0.0));
    tri.add(Line::new().points([apex,right,left,apex]).stroke(bone()).line_width(8.0).glow(bone(),7.0));
    let phase=Signal::new(0.0_f64);
    let ring=mark.add(Line::new().points([(radius,cy),(radius,cy)]).stroke(bone()).line_width(6.0));
    let p=phase.clone();
    ring.points().bind(move|| (0..=144).map(|j| {
        let t=p.get()*j as f64/144.0;
        Vec2::new(radius*t.cos(),cy+radius*t.sin())
    }).collect());
    let point=mark.add(Circle::new().size(24.0).fill(red()).glow(red(),24.0).y(cy).opacity(0.0));
    // First render uses the known Txt interface; validate display font before release.
    let title=view.add(Txt::new().text("B L A C K   A X I O M").font_size(104).weight(500).fill(bone()).y(280.0).opacity(0.0));
    let motto=view.add(Txt::new().text("A L L   E L S E   F O L L O W S .").font_size(34).fill(silver()).y(393.0).opacity(0.0));
    let bars=view.add(Group::new().opacity(0.0));
    bars.add(Line::new().points([(-670.0,393.0),(-430.0,393.0)]).stroke(red()).line_width(3.0));
    bars.add(Line::new().points([(430.0,393.0),(670.0,393.0)]).stroke(red()).line_width(3.0));
    all((field.opacity().to(0.48,0.3),axes.opacity().to(1.0,0.3))).await;
    tri.opacity().to(1.0,0.4).await;
    phase.to(TAU,0.48).ease(presets::LINEAR).await;
    all((point.opacity().to(1.0,0.18),title.opacity().to(1.0,0.44))).await;
    all((motto.opacity().to(1.0,0.3),bars.opacity().to(1.0,0.3))).await;
    wait_for(0.7).await;
    all((mark.opacity().to(0.0,0.28),title.opacity().to(0.0,0.28),motto.opacity().to(0.0,0.28),bars.opacity().to(0.0,0.28),field.opacity().to(0.0,0.28))).await;
}
fn main() {
    let mut theme=Theme::dark().accent(red());
    theme.background=color!("#0B0B0D");theme.text=bone();theme.muted=silver();
    Project::new("black-axiom-ident").size(2560,1440).fps(60).theme(theme).scene(ident()).main();
}
