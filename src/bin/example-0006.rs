//! Inside the Error — recursive residual refinement.
#[path="../recursive_riemann.rs"]
mod model;
use model::*;
use oxframe::prelude::*;
fn ivory()->Color {color!("#F3F0E8")}
fn bronze()->Color {color!("#B6844E")}
fn slate()->Color {color!("#607086")}
fn stone()->Color {color!("#B7B1A5")}
fn grid()->Color {color!("#2B3139")}
const S:f64=760.0;
const LEFT:f64=-1090.0;
const TOP:f64=-350.0;
fn px(x:f64)->f64 {LEFT+S*x}
fn py(y:f64)->f64 {TOP+S*(1.0-y)}
fn header(view:&View,chapter:&str,title:&str) {
    view.add(Txt::new().text(chapter).font_size(30).fill(bronze()).y(-605.0));
    view.add(Txt::new().text(title).font_size(76).weight(600).fill(ivory()).y(-510.0));
    view.add(Line::new().points([(-1120.0,-445.0),(1120.0,-445.0)]).stroke(grid()).line_width(2.0));
}
fn label(view:&View,t:&str,x:f64,y:f64,size:u32,c:Color) {
    view.add(Txt::new().text(t).font_size(size).fill(c).x(x).y(y));
}
// During a fractional refinement, grow the new right-half rectangle vertically.
// The slate boundary follows exactly the same partially recovered height.
fn recovered_height(c:Curve,x:f64,depth:f64)->f64 {
    let k=depth.floor().clamp(0.0,MAX_DEPTH as f64);
    let n=2_f64.powf(k);
    let a=(x*n).floor()/n;
    let m=a+0.5/n;
    let t=(depth-k).clamp(0.0,1.0);
    c.sample(a)+if x>=m && k<MAX_DEPTH as f64 {t*(c.sample(m)-c.sample(a))}else{0.0}
}
fn plot(view:&View,c:Curve,level:&Signal<f64>) {
    for i in 0..=4 {
        let t=i as f64/4.0;
        view.add(Line::new().points([(px(t),py(0.0)),(px(t),py(1.0))]).stroke(grid()).line_width(1.0));
        view.add(Line::new().points([(px(0.0),py(t)),(px(1.0),py(t))]).stroke(grid()).line_width(1.0));
    }
    // Residual strips approximate the curve visually only; rectangle boundaries and area labels are exact.
    // Every strip is clipped to its dyadic leaf baseline. No negative heights.
    for j in 0..256 {
        let x=(j as f64+0.5)/256.0;
        let h=c.sample(x);
        let strip=view.add(Rect::new().width(S/256.0).height(0.0).fill(slate()).opacity(0.55).x(px(x)));
        let d=level.clone();strip.height().bind(move||{
            S*(h-recovered_height(c,x,d.get())).max(0.0)
        });
        let d=level.clone();strip.y().bind(move||{
            py((h+recovered_height(c,x,d.get()))/2.0)
        });
    }
    for k in 1..=MAX_DEPTH {
        for cell in leaves(k-1) {
            let (r,_)=cell.split(c);
            let a=x_value(r.a);let b=x_value(r.b);
            let lo=y_value(r.lo);let hi=y_value(r.hi);
            let rect=view.add(Rect::new().width(S*(b-a)).height(0.0).x(px((a+b)/2.0)).y(py(lo)).fill(bronze()).stroke(color!("#121417")).line_width(1.0).opacity(0.0));
            let d=level.clone();rect.height().bind(move||S*(hi-lo)*(d.get()-f64::from(k-1)).clamp(0.0,1.0));
            let d=level.clone();rect.y().bind(move||py(lo+(hi-lo)*(d.get()-f64::from(k-1)).clamp(0.0,1.0)/2.0));
            let d=level.clone();rect.opacity().bind(move||if d.get()>f64::from(k-1) {0.88}else{0.0});
        }
    }
    view.add(Line::new().points((0..=256).map(|i|{let x=i as f64/256.0;(px(x),py(c.sample(x)))}).collect::<Vec<_>>()).stroke(ivory()).line_width(5.0));
    view.add(Line::new().points([(px(0.0),py(1.0)),(px(0.0),py(0.0)),(px(1.0),py(0.0))]).stroke(stone()).line_width(2.0));
    label(view,"0",px(0.0),py(0.0)+36.0,32,stone());label(view,"1",px(1.0),py(0.0)+36.0,32,stone());
}
fn counters(view:&View,c:Curve,level:&Signal<f64>,x:f64,y:f64) {
    counters_visible(view,c,level,x,y,&Signal::new(1.0));
}
fn counters_visible(view:&View,c:Curve,level:&Signal<f64>,x:f64,y:f64,visible:&Signal<f64>) {
    for k in 0..=MAX_DEPTH {
        let g=view.add(Group::new().x(x).y(y).opacity(0.0));
        g.add(Txt::new().text(format!("COMPLETED LEVEL {k}   /   {} GAPS",1u32<<k)).font_size(32).fill(stone()).y(-72.0));
        g.add(Txt::new().text(format!("Recovered  {:.6}",area_value(left_sum(c,k)))).font_size(46).fill(bronze()));
        g.add(Txt::new().text(format!("Remaining  {:.6}",area_value(remaining(c,k)))).font_size(46).fill(ivory()).y(72.0));
        let d=level.clone();let v=visible.clone();g.opacity().bind(move||if d.get().floor() as u8==k {v.get()}else{0.0});
    }
}
#[oxframe::scene]
async fn opening(view:View) {
    header(&view,"01 / THE QUESTION","Inside the Error");
    let level=Signal::new(2.0);plot(&view,Curve::Quadratic,&level);
    label(&view,"What if we integrated",390.0,-180.0,62,ivory());
    label(&view,"the error itself?",390.0,-90.0,70,bronze());
    counters(&view,Curve::Quadratic,&level,390.0,185.0);
    wait_for(1.5).await;level.to(3.0,2.0).await;wait_for(1.5).await;level.to(4.0,2.0).await;wait_for(1.0).await;
}
// A real square camera window in the linear example: both axes share the
// same scale, and the rightmost residual occupies [a,1] × [a,1] at depth z.
// Keep original rectangle identities: clip each world rectangle, not a
// freshly constructed local approximation. All branches refine globally.
fn camera_origin(z:f64)->f64 {1.0-2_f64.powf(-z)}
fn camera_x(x:f64,z:f64)->f64 {px(((x-camera_origin(z))*2_f64.powf(z)).clamp(0.0,1.0))}
fn camera_y(y:f64,z:f64)->f64 {py(((y-camera_origin(z))*2_f64.powf(z)).clamp(0.0,1.0))}
fn clip_span(lo:f64,hi:f64,z:f64)->(f64,f64) {
    let a=camera_origin(z);
    (lo.clamp(a,1.0),hi.clamp(a,1.0))
}

#[oxframe::scene]
async fn linear_continuous(view:View) {
    let c=Curve::Linear;
    let level=Signal::new(0.0_f64);
    let camera=Signal::new(0.0_f64);
    header(&view,"02 / THE RECURSIVE CONSTRUCTION","Inside the remaining area");
    // Residual coverage shares a world-coordinate baseline with the exact
    // recovered rectangles. Sampling affects display only, not the model.
    for j in 0..256 {
        let u=(j as f64+0.5)/256.0;
        let strip=view.add(Rect::new().width(S/256.0).height(0.0).fill(slate()).opacity(0.55).x(px(u)));
        let z=camera.clone();let d=level.clone();
        strip.height().bind(move||{
            let v=z.get();let a=camera_origin(v);let x=a+(1.0-a)*u;
            let lo=recovered_height(c,x,d.get()).max(a).min(x);
            (camera_y(lo,v)-camera_y(x,v)).max(0.0)
        });
        let z=camera.clone();let d=level.clone();
        strip.y().bind(move||{
            let v=z.get();let a=camera_origin(v);let x=a+(1.0-a)*u;
            let lo=recovered_height(c,x,d.get()).max(a).min(x);
            (camera_y(lo,v)+camera_y(x,v))/2.0
        });
    }
    for k in 1..=MAX_DEPTH {
        for cell in leaves(k-1) {
            let (r,_)=cell.split(c);
            let (a,b,lo,hi)=(x_value(r.a),x_value(r.b),y_value(r.lo),y_value(r.hi));
            let node=view.add(Rect::new().width(0.0).height(0.0).fill(bronze()).stroke(color!("#121417")).line_width(1.0).opacity(0.0));
            let z=camera.clone();node.width().bind(move||{let v=z.get();let (l,h)=clip_span(a,b,v);camera_x(h,v)-camera_x(l,v)});
            let z=camera.clone();node.x().bind(move||{let v=z.get();let (l,h)=clip_span(a,b,v);(camera_x(l,v)+camera_x(h,v))/2.0});
            let z=camera.clone();let d=level.clone();node.height().bind(move||{
                let v=z.get();let top=lo+(hi-lo)*(d.get()-f64::from(k-1)).clamp(0.0,1.0);
                let (l,h)=clip_span(lo,top,v);camera_y(l,v)-camera_y(h,v)
            });
            let z=camera.clone();let d=level.clone();node.y().bind(move||{
                let v=z.get();let top=lo+(hi-lo)*(d.get()-f64::from(k-1)).clamp(0.0,1.0);
                let (l,h)=clip_span(lo,top,v);(camera_y(l,v)+camera_y(h,v))/2.0
            });
            let z=camera.clone();let d=level.clone();node.opacity().bind(move||{
                let top=lo+(hi-lo)*(d.get()-f64::from(k-1)).clamp(0.0,1.0);
                if b>camera_origin(z.get()) && top>lo.max(camera_origin(z.get())) {0.88}else{0.0}
            });
        }
    }
    view.add(Line::new().points([(px(0.0),py(0.0)),(px(1.0),py(1.0))]).stroke(ivory()).line_width(5.0));
    view.add(Line::new().points([(px(0.0),py(1.0)),(px(0.0),py(0.0)),(px(1.0),py(0.0))]).stroke(stone()).line_width(2.0));
    // Highlight the actual next child in world coordinates BEFORE the camera
    // moves. Its outline expands into the main viewport during travel.
    let focus=Signal::new(0.0_f64);
    let target=Signal::new(1.0_f64);
    let guide=view.add(Line::new().points([(0.0,0.0),(0.0,0.0)]).stroke(ivory()).line_width(3.0).opacity(0.0));
    let z=camera.clone();let q=target.clone();
    guide.points().bind(move||{
        let v=z.get();let a=camera_origin(q.get());let l=camera_x(a,v);let y=camera_y(a,v);
        vec![Vec2::new(l,y),Vec2::new(px(1.0),y),Vec2::new(px(1.0),py(1.0)),Vec2::new(l,py(1.0)),Vec2::new(l,y)]
    });
    let f=focus.clone();guide.opacity().bind(move||f.get());
    for k in 0..=4 {
        let t=view.add(Txt::new().text(format!("x, y ∈ [{:.4}, 1]   ·   {}×",camera_origin(k as f64),1u32<<k)).font_size(33).fill(stone()).x(-710.0).y(475.0).opacity(0.0));
        let z=camera.clone();t.opacity().bind(move||if (z.get()-k as f64).abs()<0.0001{1.0}else{0.0});
    }
    // Quiet, stationary equation rail. Each term enters with its matching
    // global recovery; previously introduced terms remain in place.
    view.add(Math::new("f(x)=x").size(78.0).color(ivory()).x(420.0).y(-300.0));
    label(&view,"Each refinement recovers half the total gap.",420.0,-192.0,43,stone());
    let terms=[("1/4",80.0),("+ 1/8",285.0),("+ 1/16",525.0),("+ dots",790.0)];
    for (i,(term,x)) in terms.into_iter().enumerate(){
        let node=view.add(Math::new(term).size(65.0).color(bronze()).x(x).y(-85.0).opacity(0.0));
        let d=level.clone();node.opacity().bind(move|| (d.get()-i as f64).clamp(0.0,1.0));
    }
    // Persistent miniature overview, independent of the camera. This is the
    // full domain, not a claim that a single branch accounts for the integral.
    let mini_x=420.0;let mini_y=345.0;let mini=290.0;
    let mx=move |x:f64|mini_x-mini/2.0+mini*x;
    let my=move |y:f64|mini_y-mini*y;
    for j in 0..128 {
        let x=(j as f64+0.5)/128.0;
        let gap=view.add(Rect::new().width(mini/128.0).height(0.0).x(mx(x)).fill(slate()).opacity(0.55));
        let d=level.clone();gap.height().bind(move||mini*(x-recovered_height(c,x,d.get())).max(0.0));
        let d=level.clone();gap.y().bind(move||my((x+recovered_height(c,x,d.get()))/2.0));
    }
    for r in additions(c,MAX_DEPTH) {
        // Derive generation from dyadic rectangle width.
        let k=(X/(r.b-r.a)).ilog2() as f64;
        let (a,b,lo,hi)=(x_value(r.a),x_value(r.b),y_value(r.lo),y_value(r.hi));
        let node=view.add(Rect::new().width(mini*(b-a)).height(0.0).x(mx((a+b)/2.0)).fill(bronze()).opacity(0.85));
        let d=level.clone();node.height().bind(move||mini*(hi-lo)*(d.get()-k+1.0).clamp(0.0,1.0));
        let d=level.clone();node.y().bind(move||my(lo+(hi-lo)*(d.get()-k+1.0).clamp(0.0,1.0)/2.0));
    }
    view.add(Line::new().points([(mx(0.0),my(0.0)),(mx(1.0),my(1.0))]).stroke(ivory()).line_width(2.0));
    let mini_focus=view.add(Line::new().points([(0.0,0.0),(0.0,0.0)]).stroke(ivory()).line_width(2.0));
    let z=camera.clone();mini_focus.points().bind(move||{
        let a=camera_origin(z.get());let l=mx(a);let y=my(a);
        vec![Vec2::new(l,y),Vec2::new(mx(1.0),y),Vec2::new(mx(1.0),my(1.0)),Vec2::new(l,my(1.0)),Vec2::new(l,y)]
    });
    label(&view,"All branches refine together",420.0,400.0,34,stone());
    let summary=view.add(Math::new("integral_0^1 x dif x = 1/2").size(76.0).color(ivory()).x(420.0).y(510.0).opacity(0.0));
    transition(Transition::fade().duration(0.8)).await;
    wait_for(0.8).await;
    for k in 1..=4 {
        level.to(k as f64,1.65).ease(presets::LINEAR).await;
        target.set(k as f64);
        focus.to(1.0,0.35).await;
        wait_for(0.35).await;
        camera.to(k as f64,1.55).await;
        focus.to(0.0,0.3).await;
    }
    // Pull back through exactly the same world geometry, with accumulated
    // rectangles preserved, then refine the whole domain twice.
    wait_for(0.6).await;
    camera.to(0.0,2.6).await;
    level.to(5.0,1.4).await;
    level.to(6.0,1.4).await;
    summary.opacity().to(1.0,1.0).await;
    wait_for(2.5).await;
}

#[oxframe::scene]
async fn linear(view:View) {
    transition(Transition::fade().duration(0.8)).await;
    header(&view,"02 / A SIMPLE CASE","Recover a rectangle");
    let level=Signal::new(0.0);plot(&view,Curve::Linear,&level);
    view.add(Math::new("f(x)=x").size(84.0).color(ivory()).x(390.0).y(-270.0));
    label(&view,"Bisect the remaining region.",390.0,-120.0,48,ivory());
    label(&view,"Two smaller gaps remain.",390.0,-42.0,48,stone());
    counters(&view,Curve::Linear,&level,390.0,180.0);
    wait_for(1.5).await;level.to(1.0,3.0).await;wait_for(2.5).await;
}
// A local view interpolates the *world interval*, then samples the true curve.
// Equal x/y world scale; no independent stretching or fabricated curve shape.
// The plot is bounded by its own local viewport; the overview always shows all branches.
async fn zoom_impl(view:View,quadratic:bool) {
    let c=if quadratic {Curve::Quadratic}else{Curve::Linear};
    header(&view,if quadratic {"05 / CURVED RESIDUALS"}else{"03 / RECURSION"},if quadratic {"Same operation, different shapes"}else{"A smaller copy of the problem"});
    let first=if quadratic {2}else{1};
    let level=Signal::new(first as f64);plot(&view,c,&level);
    let cam=Signal::new(first as f64);
    let center=420.0;let bottom=325.0;let extent=720.0;
    let factor=if quadratic {extent/2.0}else{extent};
    let start=center-factor/2.0;
    // World viewport: right edge stays at x=1. Its width shrinks continuously.
    // While moving into a child, the existing filled rectangle remains attached
    // to world coordinates and is cropped by the new baseline, never reset on screen.
    let outline=view.add(Line::new().points([(0.0,0.0),(0.0,0.0)]).stroke(bronze()).line_width(3.0));
    let z=cam.clone();outline.points().bind(move||{
        let a=1.0-2_f64.powf(-z.get());let y=c.sample(a);
        vec![Vec2::new(px(a),py(y)),Vec2::new(px(1.0),py(y)),Vec2::new(px(1.0),py(1.0)),Vec2::new(px(a),py(1.0)),Vec2::new(px(a),py(y))]
    });
    // Use the global continuous refinement signal for the inset too.
    // Each strip's filled and residual portions share the same world baseline.
    for i in 0..192 {
        let u=(i as f64+0.5)/192.0;
        let gap=view.add(Rect::new().width(factor/192.0).height(0.0).fill(slate()).opacity(0.65).x(start+factor*u));
        let z=cam.clone();let d=level.clone();gap.height().bind(move||{
            let h=2_f64.powf(-z.get());let a=1.0-h;let x=a+h*u;
            factor*(c.sample(x)-recovered_height(c,x,d.get()).max(c.sample(a))).max(0.0)/h
        });
        let z=cam.clone();let d=level.clone();gap.y().bind(move||{
            let h=2_f64.powf(-z.get());let a=1.0-h;let x=a+h*u;let base=c.sample(a);
            bottom-factor*((c.sample(x)+recovered_height(c,x,d.get()).max(base))/2.0-base)/h
        });
        let fill=view.add(Rect::new().width(factor/192.0).height(0.0).fill(bronze()).x(start+factor*u));
        let z=cam.clone();let d=level.clone();fill.height().bind(move||{
            let h=2_f64.powf(-z.get());let a=1.0-h;
            factor*(recovered_height(c,a+h*u,d.get())-c.sample(a)).max(0.0)/h
        });
        let z=cam.clone();let d=level.clone();fill.y().bind(move||{
            let h=2_f64.powf(-z.get());let a=1.0-h;
            bottom-factor*(recovered_height(c,a+h*u,d.get())-c.sample(a)).max(0.0)/h/2.0
        });
    }
    let path=view.add(Line::new().points([(0.0,0.0),(0.0,0.0)]).stroke(ivory()).line_width(4.0));
    let z=cam.clone();path.points().bind(move||{let h=2_f64.powf(-z.get());let a=1.0-h;(0..=192).map(|i|{let u=i as f64/192.0;Vec2::new(start+factor*u,bottom-factor*(c.sample(a+h*u)-c.sample(a))/h)}).collect()});
    view.add(Line::new().points([(start,bottom-extent),(start,bottom),(start+factor,bottom)]).stroke(stone()).line_width(2.0));
    // Visible midpoint moves out of the viewport as the right child becomes the parent.
    let midpoint=view.add(Line::new().points([(0.0,0.0),(0.0,0.0)]).stroke(stone()).line_width(2.0));
    let z=cam.clone();let d=level.clone();midpoint.points().bind(move||{
        let h=2_f64.powf(-z.get());let a=1.0-h;
        let parent_depth=(d.get()-0.000001).floor().max(first as f64);
        let m=1.0-2_f64.powf(-parent_depth-1.0);
        let u=((m-a)/h).clamp(0.0,1.0);let x=start+factor*u;
        vec![Vec2::new(x,bottom),Vec2::new(x,bottom-factor*(c.sample(a+h*u)-c.sample(a))/h)]
    });
    label(&view,"GLOBAL REFINEMENT",-710.0,490.0,32,stone());
    label(&view,"FOLLOW THE RIGHT CHILD",center,400.0,36,ivory());
    label(&view,"Equal horizontal and vertical scale",center,455.0,30,stone());
    for k in first..=5 {
        let t=view.add(Txt::new().text(format!("Magnification: {}×",1u32<<k)).font_size(36).fill(bronze()).x(center).y(520.0).opacity(0.0));
        let z=cam.clone();t.opacity().bind(move||if (z.get()-k as f64).abs()<0.001 {1.0}else{0.0});
    }
    for k in first..=4 {
        level.to((k+1) as f64,1.35).ease(presets::LINEAR).await;
        wait_for(0.45).await;
        cam.to((k+1) as f64,1.4).await;
    }
    wait_for(if quadratic {1.2}else{0.45}).await;
}
#[oxframe::scene]
async fn series(view:View) {
    transition(Transition::fade().duration(0.8)).await;
    header(&view,"04 / THE LIMIT","The error halves at every level");
    let level=Signal::new(5.0);plot(&view,Curve::Linear,&level);
    counters(&view,Curve::Linear,&level,430.0,-160.0);
    view.add(Math::new("1/4 + 1/8 + 1/16 + dots").size(74.0).color(bronze()).x(430.0).y(130.0));
    let eq=view.add(Math::new("integral_0^1 x dif x = 1/2").size(90.0).color(ivory()).x(430.0).y(280.0).opacity(0.0));
    wait_for(2.0).await;level.to(6.0,2.0).await;wait_for(1.0).await;
    eq.opacity().to(1.0,1.0).await;wait_for(2.0).await;
}
#[oxframe::scene]
async fn curved(view:View) {
    transition(Transition::fade().duration(0.8)).await;
    header(&view,"05 / BEYOND STRAIGHT LINES","The same rule for a parabola");
    let level=Signal::new(1.0);plot(&view,Curve::Quadratic,&level);
    view.add(Math::new("f(x)=x^2").size(84.0).color(ivory()).x(430.0).y(-250.0));
    view.add(Math::new("E(a,b)=C(a,b)+E(a,m)+E(m,b)").size(55.0).color(bronze()).x(430.0).y(-100.0));
    label(&view,"Every gap splits into two.",430.0,25.0,46,ivory());
    label(&view,"Their shapes need not match.",430.0,105.0,46,stone());
    let show_counters=Signal::new(1.0_f64);
    counters_visible(&view,Curve::Quadratic,&level,430.0,280.0,&show_counters);
    wait_for(2.0).await;level.to(2.0,1.0).await;wait_for(2.1).await;
    show_counters.to(0.0,0.4).await;
    let compare=view.add(Group::new().opacity(0.0));
    compare.add(Rect::new().width(1370.0).height(810.0).x(430.0).y(15.0).fill(color!("#121417")));
    compare.add(Txt::new().text("NORMALIZED SHAPES").font_size(32).fill(stone()).x(430.0).y(-300.0));
    for (a,cx,name) in [(0.0,130.0,"Leftmost gap"),(0.75,730.0,"Rightmost gap")] {
        let h=0.25;let base=a*a;let dh=(a+h)*(a+h)-base;let w=380.0;let by=190.0;
        for j in 0..128 {let u=(j as f64+0.5)/128.0;let v=((a+h*u)*(a+h*u)-base)/dh;
            compare.add(Rect::new().width(w/128.0).height(w*v).x(cx-w/2.0+w*u).y(by-w*v/2.0).fill(slate()).opacity(0.65));}
        compare.add(Line::new().points((0..=128).map(|j|{let u=j as f64/128.0;(cx-w/2.0+w*u,by-w*((a+h*u)*(a+h*u)-base)/dh)}).collect::<Vec<_>>()).stroke(ivory()).line_width(4.0));
        compare.add(Line::new().points([(cx-w/2.0,by-w),(cx-w/2.0,by),(cx+w/2.0,by)]).stroke(stone()).line_width(2.0));
        compare.add(Txt::new().text(name).font_size(38).fill(ivory()).x(cx).y(245.0));
    }
    compare.add(Txt::new().text("Each axis normalized separately; not equal world scales.").font_size(30).fill(stone()).x(430.0).y(335.0));
    compare.opacity().to(1.0,1.2).await;wait_for(3.0).await;
}
#[oxframe::scene]
async fn conclusion(view:View) {
    transition(Transition::fade().duration(0.8)).await;
    header(&view,"06 / CONVERGENCE","Account for every scale");
    let level=Signal::new(5.0);plot(&view,Curve::Quadratic,&level);
    view.add(Math::new("0 <= E_k <= (f(1)-f(0))/2^k").size(72.0).color(ivory()).x(430.0).y(-245.0));
    label(&view,"The total gap is bounded.",430.0,-125.0,45,stone());
    counters(&view,Curve::Quadratic,&level,430.0,30.0);
    let limit=view.add(Math::new("lim_(k -> infinity) E_k = 0").size(76.0).color(bronze()).x(430.0).y(260.0).opacity(0.0));
    wait_for(1.5).await;level.to(6.0,2.2).await;wait_for(1.0).await;
    limit.opacity().to(1.0,0.6).await;wait_for(2.0).await;
    let result=view.add(Group::new().opacity(0.0));
    result.add(Rect::new().width(2460.0).height(1340.0).fill(color!("#121417")));
    result.add(Math::new("L_n = 1/3 - 1/(2n) + 1/(6n^2)").size(100.0).color(stone()).y(-260.0));
    result.add(Math::new("integral_0^1 x^2 dif x = 1/3").size(145.0).color(bronze()).y(0.0));
    result.add(Txt::new().text("The integral is the limit of all recovered area.").font_size(58).fill(ivory()).y(260.0));
    result.opacity().to(1.0,1.2).await;wait_for(3.5).await;
}
#[oxframe::scene]
async fn linear_zoom(view:View) { transition(Transition::fade().duration(0.8)).await; zoom_impl(view,false).await; }
#[oxframe::scene]
async fn curved_zoom(view:View) { transition(Transition::fade().duration(0.8)).await; zoom_impl(view,true).await; }
fn main() {
    let mut theme=Theme::dark().accent(bronze());
    theme.background=color!("#121417");theme.text=ivory();theme.muted=stone();
    Project::new("example-0006-recursive-riemann").size(2560,1440).fps(60).theme(theme)
      .scene(opening()).scene(linear_continuous()).scene(curved()).scene(curved_zoom()).scene(conclusion()).main();
}
