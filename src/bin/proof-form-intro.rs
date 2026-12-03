//! Proof & Form opening ident — a forward-moving companion to the approved closing.
use oxframe::prelude::*;
use std::f64::consts::TAU;
fn ivory()->Color {color!("#F3F0E8")}
fn bronze()->Color {color!("#B6844E")}
fn stone()->Color {color!("#B7B1A5")}
fn slate()->Color {color!("#607086")}
fn grid()->Color {color!("#2B3139")}

#[oxframe::scene]
async fn intro(view:View) {
    // A quiet construction field, same as the closing but with outward-moving guides.
    let field=view.add(Group::new().opacity(0.0));
    for j in -18..=18 {let x=64.0*j as f64;field.add(Line::new().points([(x,-600.0),(x,600.0)]).stroke(grid()).line_width(1.0));}
    for j in -9..=9 {let y=64.0*j as f64;field.add(Line::new().points([(-1152.0,y),(1152.0,y)]).stroke(grid()).line_width(1.0));}
    let progress=Signal::new(0.0_f64);
    let spread=Signal::new(0.0_f64);
    let lift=Signal::new(0.0_f64);
    let traces=view.add(Group::new());
    let q=lift.clone();traces.y().bind(move||-240.0*q.get());
    // Interpolate frequencies as a visual construction, not an asserted identity.
    // At completion the family is exactly the closing ident's 3:2 motif.
    for j in 0..9 {
        let shift=(j as f64-4.0)*0.07;
        let path=traces.add(Line::new().points([(155.0,0.0),(155.0,0.0)])
            .stroke(if j==4{bronze()}else{slate()})
            .line_width(if j==4{4.0}else{1.8})
            .opacity(if j==4{1.0}else{0.0}));
        let p=progress.clone();let s=spread.clone();
        path.points().bind(move||{
            let a=s.get();
            (0..=240).map(|i|{
                let t=TAU*p.get()*i as f64/240.0;
                Vec2::new((155.0+155.0*a)*((1.0+2.0*a)*t+shift*a).cos(),
                    (85.0+85.0*a)*((1.0+a)*t).sin())
            }).collect()
        });
        if j!=4 {let s=spread.clone();path.opacity().bind(move||0.45*s.get());}
    }
    let rule=view.add(Line::new().points([(0.0,30.0),(0.0,30.0)]).stroke(grid()).line_width(2.0));
    let q=lift.clone();rule.points().bind(move||vec![Vec2::new(-580.0*q.get(),30.0),Vec2::new(580.0*q.get(),30.0)]);
    let title=view.add(Txt::new().rich([span("Proof "),span("&").color(bronze()),span(" Form")]).family("EB Garamond").font_size(194).weight(400).fill(ivory()).y(170.0).opacity(0.0));
    let desc=view.add(Txt::new().text("MATHEMATICS · STRUCTURE · INQUIRY").font_size(35).weight(500).fill(stone()).y(340.0).opacity(0.0));
    all((field.opacity().to(0.5,0.3),progress.to(1.0,0.88).ease(presets::LINEAR),spread.to(1.0,0.88),lift.to(1.0,0.88))).await;
    all((title.opacity().to(1.0,0.35),desc.opacity().to(1.0,0.45))).await;
    wait_for(1.15).await;
    // A clean handoff; nothing bounces or loops after the reveal.
    all((traces.opacity().to(0.0,0.38),title.opacity().to(0.0,0.38),desc.opacity().to(0.0,0.38),rule.opacity().to(0.0,0.38),field.opacity().to(0.0,0.38))).await;
}
fn main() {
    let path=std::env::var("PROOF_FORM_FONT").expect("run through branding/ident/render-intro.sh");
    let bytes=std::fs::read(path).expect("read EB Garamond");
    static FONT_BYTES: std::sync::OnceLock<Vec<u8>>=std::sync::OnceLock::new();
    let bytes=FONT_BYTES.get_or_init(||bytes);
    let families=oxframe::register_font(bytes.as_slice());
    assert!(families.iter().any(|f|f=="EB Garamond"),"EB Garamond registration failed: {families:?}");
    let mut theme=Theme::dark().accent(bronze());
    theme.background=color!("#121417");theme.text=ivory();theme.muted=stone();
    Project::new("proof-form-intro").size(2560,1440).fps(60).theme(theme).scene(intro()).main();
}
