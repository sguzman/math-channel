//! Proof & Form — native 1440p60 editorial channel ident.
use oxframe::prelude::*;
use std::f64::consts::TAU;
fn ivory()->Color {color!("#F3F0E8")}
fn bronze()->Color {color!("#B6844E")}
fn stone()->Color {color!("#B7B1A5")}
fn slate()->Color {color!("#607086")}
fn grid()->Color {color!("#2B3139")}
#[oxframe::scene]
async fn ident(view:View) {
    let field=view.add(Group::new().opacity(0.0));
    for j in -18..=18 {let x=64.0*j as f64;field.add(Line::new().points([(x,-600.0),(x,600.0)]).stroke(grid()).line_width(1.0));}
    for j in -9..=9 {let y=64.0*j as f64;field.add(Line::new().points([(-1152.0,y),(1152.0,y)]).stroke(grid()).line_width(1.0));}
    let trace=view.add(Group::new().y(-240.0));
    let p=Signal::new(0.0_f64);
    for j in 0..9 {
        let shift=j as f64*0.07;
        let path=trace.add(Line::new().points([(310.0,0.0),(310.0,0.0)]).stroke(if j==4 {bronze()}else{slate()}).line_width(if j==4{4.0}else{1.8}).opacity(if j==4{1.0}else{0.45}));
        let q=p.clone();path.points().bind(move|| (0..=240).map(|i|{let t=q.get()*i as f64/240.0;Vec2::new(310.0*(3.0*t+shift).cos(),170.0*(2.0*t).sin())}).collect());
    }
    let rule=view.add(Line::new().points([(-580.0,30.0),(580.0,30.0)]).stroke(grid()).line_width(2.0).opacity(0.0));
    let title=view.add(Txt::new().rich([span("Proof "),span("&").color(bronze()),span(" Form")]).family("EB Garamond").font_size(194).weight(400).fill(ivory()).y(170.0).opacity(0.0));
    let desc=view.add(Txt::new().text("MATHEMATICS · STRUCTURE · INQUIRY").font_size(35).weight(500).fill(stone()).y(340.0).opacity(0.0));
    all((field.opacity().to(0.5,0.28),rule.opacity().to(1.0,0.28),p.to(TAU,0.7).ease(presets::LINEAR))).await;
    title.opacity().to(1.0,0.4).await;
    desc.opacity().to(1.0,0.28).await;
    wait_for(1.12).await;
    all((trace.opacity().to(0.0,0.35),title.opacity().to(0.0,0.35),desc.opacity().to(0.0,0.35),rule.opacity().to(0.0,0.35),field.opacity().to(0.0,0.35))).await;
}
fn main() {
    let path=std::env::var("PROOF_FORM_FONT").expect("run through branding/ident/render.sh (sets PROOF_FORM_FONT)");
    let bytes=std::fs::read(path).expect("read EB Garamond");
    // Oxframe retains font data for the process lifetime. Register once.
    static FONT_BYTES: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    let bytes=FONT_BYTES.get_or_init(|| bytes);
    let families=oxframe::register_font(bytes.as_slice());
    assert!(families.iter().any(|f|f=="EB Garamond"),"EB Garamond registration failed: {families:?}");
    let mut theme=Theme::dark().accent(bronze());
    theme.background=color!("#121417");theme.text=ivory();theme.muted=stone();
    Project::new("proof-form-ident").size(2560,1440).fps(60).theme(theme).scene(ident()).main();
}
