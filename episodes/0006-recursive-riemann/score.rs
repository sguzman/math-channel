//! Original Proof & Form audition compositions. No external samples.
//! Standalone Rust, deterministic 48kHz stereo 24-bit PCM.
use std::{f64::consts::TAU,io::{self,Write,BufWriter},fs::File};
const SR:usize=48000;
const DUR:f64=4573.0/60.0;
#[derive(Clone,Copy)]
enum Voice { Keys, Pad, Air, Brush, Pulse }
#[derive(Clone,Copy)]
struct Note { start:f64, dur:f64, pitch:f64, gain:f64, pan:f64, voice:Voice }
fn hz(m:f64)->f64 {440.0*2_f64.powf((m-69.0)/12.0)}
fn smooth(x:f64)->f64 {let x=x.clamp(0.0,1.0);x*x*(3.0-2.0*x)}
fn env(t:f64,d:f64,a:f64,r:f64)->f64 {smooth(t/a)*smooth((d-t)/r)}
fn noise(i:u64)->f64 {
    let mut x=i.wrapping_add(0x9e3779b97f4a7c15);
    x=(x^(x>>30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x=(x^(x>>27)).wrapping_mul(0x94d049bb133111eb);
    ((x^(x>>31))>>11) as f64/(1u64<<53) as f64*2.0-1.0
}
fn tone(n:Note,t:f64,i:usize)->f64 {
    let p=TAU*hz(n.pitch)*t;
    let s=|k:f64| (p*k).sin();
    let v=match n.voice {
        Voice::Keys => env(t,n.dur,0.035,0.65)*(-t/2.4).exp()*(s(1.0)+0.27*(-t/0.85).exp()*s(2.0)+0.10*(-t/0.35).exp()*s(3.004)+0.025*(-t/0.16).exp()*s(5.01)),
        Voice::Pad => env(t,n.dur,1.5,2.0)*(0.88+0.12*(TAU*0.13*t+n.pitch).sin())*(s(1.0)+0.20*s(2.0)+0.10*(p*1.0018).sin()),
        Voice::Air => env(t,n.dur,0.45,1.8)*(-t/3.5).exp()*(s(1.0)+0.12*s(2.001)+0.06*s(3.0)),
        Voice::Brush => env(t,n.dur,0.012,0.13)*(-t/0.07).exp()*(noise(i as u64)-noise(i.saturating_sub(1) as u64))*0.45,
        Voice::Pulse => env(t,n.dur,0.018,0.17)*(-t/0.09).exp()*(TAU*(67.0*t+1.7*(1.0-(-t/0.035).exp()))).sin(),
    };
    v*n.gain
}
fn add(v:&mut Vec<Note>,start:f64,dur:f64,pitch:f64,gain:f64,pan:f64,voice:Voice) {v.push(Note{start,dur,pitch,gain,pan,voice});}
// 13 phrases, 80 BPM. First four preserve the selected audition's chord
// progression and key gestures. Later phrases vary register, rhythm and voicing.
// The final phrase is deliberately longer, with percussion withdrawn.
fn score(kind:&str)->Vec<Note> {
    assert_eq!(kind,"inside-the-error");
    let mut v=Vec::new();
    let chords:[[f64;4];13]=[
        [48.,55.,59.,64.],[45.,52.,55.,62.],[41.,53.,57.,64.],[48.,55.,62.,64.],
        [45.,55.,60.,64.],[43.,50.,57.,62.],[41.,52.,57.,60.],[48.,55.,59.,64.],
        [45.,52.,60.,64.],[41.,53.,57.,64.],[43.,50.,57.,62.],[48.,55.,59.,62.],
        [48.,55.,57.,64.]
    ];
    let original=[(0.12,0),(0.15,2),(0.19,3),(1.82,1),(2.62,2),(3.12,0),(3.15,3),(4.84,1)];
    let variant=[(0.12,0),(0.18,3),(0.23,2),(1.46,1),(2.68,3),(3.12,0),(3.88,2),(5.12,1)];
    let sparse=[(0.12,0),(0.19,2),(0.24,3),(2.23,1),(3.54,2),(4.8,3)];
    for (k,c) in chords.iter().enumerate() {
        let t=k as f64*6.0;
        let end=if k==12 {DUR} else {t+7.15};
        for (j,&p) in c.iter().enumerate() {
            let st=t-0.35;
            add(&mut v,st,end-st,p,if k>=10 {0.014}else{0.011},[-0.28,0.22,-0.4,0.4][j],Voice::Pad);
        }
        let pattern:&[(f64,usize)]=if k<4 {&original}else if k==12||k==11{&sparse}else if k%2==0{&variant}else{&original};
        for &(offset,idx) in pattern {
            if t+offset>=DUR-1.9 {continue}
            let gain=if idx==0{0.055}else{0.042};
            add(&mut v,t+offset,2.8,c[idx]+if idx==0{0.0}else{12.0},gain*if k==12{0.7}else{1.0},if idx%2==0{-0.22}else{0.22},Voice::Keys);
        }
    }
    for k in 0..96 {
        let t=k as f64*0.75;
        let phrase=k/8;
        // The groove gently thins near the conclusion, not a hard stop.
        let g=if phrase<8{1.0}else if phrase<10{0.85}else{0.65};
        if k%4==0 || k%4==2 {add(&mut v,t+0.014,0.27,0.,0.032*g,0.,Voice::Pulse);}
        if k%4==1 || k%4==3 {add(&mut v,t+0.036,0.19,0.,0.018*g,0.25,Voice::Brush);}
    }
    for (t,p) in [(26.2,76.),(32.4,74.),(39.2,72.),(49.7,76.),(55.0,74.),(62.5,72.),(68.4,71.)] {
        add(&mut v,t,4.2,p,0.012,0.35,Voice::Air);
    }
    v
}
fn render(kind:&str,path:&str)->io::Result<()> {
    let n=(DUR*SR as f64).round() as usize;
    let mut l=vec![0.0;n];let mut r=vec![0.0;n];
    for note in score(kind) {
        let from=(note.start*SR as f64).ceil().max(0.0) as usize;
        let to=((note.start+note.dur)*SR as f64).ceil().max(0.0) as usize;
        for i in from..to.min(n) {
            let t=i as f64/SR as f64-note.start;
            let y=tone(note,t,i);
            l[i]+=y*((1.0-note.pan)*0.5).sqrt();
            r[i]+=y*((1.0+note.pan)*0.5).sqrt();
        }
    }
    // Short low-level cross-channel reflections, no abrupt tail cut.
    let mut out=BufWriter::new(File::create(path)?);
    let bytes=(n*6) as u32;
    out.write_all(b"RIFF")?;out.write_all(&(36+bytes).to_le_bytes())?;out.write_all(b"WAVEfmt ")?;
    out.write_all(&16u32.to_le_bytes())?;out.write_all(&1u16.to_le_bytes())?;out.write_all(&2u16.to_le_bytes())?;
    out.write_all(&(SR as u32).to_le_bytes())?;out.write_all(&((SR*6) as u32).to_le_bytes())?;
    out.write_all(&6u16.to_le_bytes())?;out.write_all(&24u16.to_le_bytes())?;out.write_all(b"data")?;out.write_all(&bytes.to_le_bytes())?;
    for i in 0..n {
        let t=i as f64/SR as f64;
        let fade=smooth(t/0.65)*smooth((DUR-t)/2.6);
        let tap=|a:&[f64],ms:usize|if i>=SR*ms/1000{a[i-SR*ms/1000]}else{0.0};
        for x in [l[i]+0.16*tap(&r,83)+0.07*tap(&l,191),r[i]+0.16*tap(&l,113)+0.07*tap(&r,229)] {
            let q=(x*fade*8388607.0).round().clamp(-8388607.0,8388607.0) as i32;
            out.write_all(&q.to_le_bytes()[..3])?;
        }
    }
    out.flush()
}
fn main()->io::Result<()> {
    let a:Vec<_>=std::env::args().collect();
    assert_eq!(a.len(),3,"usage: inside-the-error inside-the-error output.wav");
    render(&a[1],&a[2])
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn valid_scores(){for k in ["inside-the-error"]{let s=score(k);assert!(!s.is_empty());for n in s{assert!(n.dur>0.0&&n.start+n.dur>0.0&&n.start<DUR&&n.gain>0.0&&n.pan.abs()<=1.0);}}}
    #[test] fn envelopes(){assert_eq!(env(0.0,3.,0.1,0.2),0.0);assert_eq!(env(3.,3.,0.1,0.2),0.0);assert!((hz(69.)-440.).abs()<1e-9);}
}
