//! Reusable opening identity; intentionally separate from the closing ident.
use oxframe::prelude::*;
fn ivory()->Color {color!("#F3F0E8")}
fn bronze()->Color {color!("#B6844E")}
fn stone()->Color {color!("#B7B1A5")}
fn slate()->Color {color!("#607086")}
fn grid()->Color {color!("#2B3139")}

#[oxframe::scene]
async fn opening(view:View) {
    // Model coordinates: x in [-1.2,1.2], y=x². Screen y increases down.
    let diagram=view.add(Group::new().x(-640.0).y(85.0));
    let guides=diagram.add(Group::new().opacity(0.0));
    for j in -6..=6 {
        let x=72.0*j as f64;
        guides.add(Line::new().points([(x,-520.0),(x,360.0)]).stroke(grid()).line_width(1.0));
    }
    for j in -6..=5 {
        let y=72.0*j as f64;
        guides.add(Line::new().points([(-432.0,y),(432.0,y)]).stroke(grid()).line_width(1.0));
    }
    let progress=Signal::new(0.0_f64);
    // Each segment is tangent to the parabola, y = 2tx - t², with
    // equal scales on the two axes. Clip analytically to the diagram bounds.
    for j in 0..9 {
        let t: f64=-1.0+0.25*j as f64;
        // Clip against both horizontal limits rather than overflow the field.
        let (lo,hi)=if t.abs()<1e-9 {(-1.2,1.2)} else {
            let a=(-1.0+t*t)/(2.0*t);
            let b=(1.44+t*t)/(2.0*t);
            ((-1.2_f64).max(a.min(b)),1.2_f64.min(a.max(b)))
        };
        let y=|x:f64| -360.0*(2.0*t*x-t*t);
        let line=diagram.add(Line::new().points([(360.0*lo,y(lo)),(360.0*lo,y(lo))]).stroke(slate()).line_width(2.4).opacity(0.7));
        let p=progress.clone();
        line.points().bind(move|| {
            let f=((p.get()-j as f64*0.055)/0.55).clamp(0.0,1.0);
            let x=lo+(hi-lo)*f;
            vec![Vec2::new(360.0*lo,-360.0*(2.0*t*lo-t*t)),Vec2::new(360.0*x,-360.0*(2.0*t*x-t*t))]
        });
    }
    let draw=Signal::new(0.0_f64);
    let curve=diagram.add(Line::new().points([(-432.0,-518.4),(-432.0,-518.4)]).stroke(bronze()).line_width(6.0));
    let q=draw.clone();
    curve.points().bind(move|| (0..=160).map(|i|{
        let x=-1.2+2.4*q.get()*i as f64/160.0;
        Vec2::new(360.0*x,-360.0*x*x)
    }).collect());
    let rule=view.add(Line::new().points([(-80.0,-330.0),(-80.0,330.0)]).stroke(grid()).line_width(2.0).opacity(0.0));
    let title=view.add(Txt::new().rich([span("Proof "),span("&").color(bronze()),span(" Form")]).family("EB Garamond").font_size(152).weight(400).fill(ivory()).x(565.0).y(0.0).opacity(0.0));
    let desc=view.add(Txt::new().text("MATHEMATICS · STRUCTURE · INQUIRY").font_size(32).weight(500).fill(stone()).x(565.0).y(132.0).opacity(0.0));
    let title_rule=view.add(Line::new().points([(345.0,91.0),(785.0,91.0)]).stroke(bronze()).line_width(2.0).opacity(0.0));

    all((guides.opacity().to(0.8,0.32),progress.to(0.18,0.32).ease(presets::LINEAR))).await;
    progress.to(1.0,0.70).ease(presets::LINEAR).await;
    all((draw.to(1.0,0.72).ease(presets::LINEAR),rule.opacity().to(1.0,0.72),title.opacity().to(1.0,0.72))).await;
    all((desc.opacity().to(1.0,0.36),title_rule.opacity().to(1.0,0.36))).await;
    // End on the fully formed lockup, not a closing fade. Editorial cut into episode.
    wait_for(1.50).await;
}

fn sting(path:&str,frames:u32) {
    use std::io::{BufWriter,Write};
    use std::f64::consts::TAU;
    let n=frames.checked_mul(800).expect("sample count");
    let duration=n as f64/48000.0;
    let mut w=BufWriter::new(std::fs::File::create(path).expect("create WAV"));
    let data=n*6;
    w.write_all(b"RIFF").unwrap();w.write_all(&(36+data).to_le_bytes()).unwrap();
    w.write_all(b"WAVEfmt ").unwrap();w.write_all(&16u32.to_le_bytes()).unwrap();
    w.write_all(&1u16.to_le_bytes()).unwrap();w.write_all(&2u16.to_le_bytes()).unwrap();
    w.write_all(&48000u32.to_le_bytes()).unwrap();w.write_all(&288000u32.to_le_bytes()).unwrap();
    w.write_all(&6u16.to_le_bytes()).unwrap();w.write_all(&24u16.to_le_bytes()).unwrap();
    w.write_all(b"data").unwrap();w.write_all(&data.to_le_bytes()).unwrap();
    // Original five-note warm-key signature: a growing Cmaj9 sonority.
    // No samples, recordings, noise or borrowed music.
    let notes:[(i32,f64,f64,f64);5]=[(48,0.12,0.065,-0.15),(60,0.37,0.062,-0.32),(64,0.65,0.052,0.18),(67,1.02,0.049,-0.08),(74,1.45,0.038,0.32)];
    for i in 0..n {
        let t=i as f64/48000.0;
        let end=((duration-t)/0.65).clamp(0.0,1.0);
        let fade=end*end*(3.0-2.0*end);
        let mut stereo=[0.0;2];
        for &(midi,on,amp,pan) in &notes {
            let a=t-on;
            if a<0.0 {continue}
            let f=440.0*2.0_f64.powf((midi as f64-69.0)/12.0);
            let attack=1.0-(-a/0.025).exp();
            let env=attack*(-a/1.25).exp();
            let phase=TAU*f*a+0.21*(-a/0.18).exp()*(TAU*f*2.0*a).sin();
            let s=amp*env*(phase.sin()+0.16*(2.0*phase).sin()+0.045*(3.0*phase).sin());
            stereo[0]+=s*(1.0-pan).sqrt();
            stereo[1]+=s*(1.0+pan).sqrt();
        }
        for x in stereo {
            let v=(x*fade*8388607.0).round().clamp(-8388608.0,8388607.0) as i32;
            w.write_all(&v.to_le_bytes()[..3]).unwrap();
        }
    }
    w.flush().unwrap();
}
fn main() {
    let args:Vec<String>=std::env::args().collect();
    if args.get(1).map(String::as_str)==Some("--sting") {
        assert_eq!(args.len(),4,"--sting out.wav frame-count");
        sting(&args[2],args[3].parse().expect("frame count"));return
    }
    let path=std::env::var("PROOF_FORM_FONT").expect("run with PROOF_FORM_FONT");
    let bytes=std::fs::read(path).expect("read EB Garamond");
    static FONT_BYTES:std::sync::OnceLock<Vec<u8>>=std::sync::OnceLock::new();
    let families=oxframe::register_font(FONT_BYTES.get_or_init(||bytes).as_slice());
    assert!(families.iter().any(|f|f=="EB Garamond"),"font registration failed: {families:?}");
    let mut theme=Theme::dark().accent(bronze());
    theme.background=color!("#121417");theme.text=ivory();theme.muted=stone();
    Project::new("proof-form-opening").size(2560,1440).fps(60).theme(theme).scene(opening()).main();
}
