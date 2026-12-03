//! Exact dyadic geometry for episode 0006. No renderer dependencies.
//! All coordinates are integer multiples of 1/64 in x and 1/4096 in y.
//! All areas are integer multiples of 1/(6*64^3).
pub const MAX_DEPTH: u8 = 6;
pub const X: i64 = 1 << MAX_DEPTH;
pub const Y: i64 = X * X;
pub const AREA: i64 = 6 * X * Y;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Curve { Linear, Quadratic }
impl Curve {
    pub fn height(self, x: i64) -> i64 {
        assert!((0..=X).contains(&x));
        match self { Self::Linear => x * X, Self::Quadratic => x * x }
    }
    // Integral in area units. Exact antiderivatives used only as test/label oracles.
    pub fn integral(self, a: i64, b: i64) -> i64 {
        match self {
            Self::Linear => 3 * X * (b*b-a*a),
            Self::Quadratic => 2 * (b*b*b-a*a*a),
        }
    }
    pub fn total(self) -> i64 { self.integral(0,X) }
    pub fn sample(self, x: f64) -> f64 {
        match self { Self::Linear => x, Self::Quadratic => x*x }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell { pub depth: u8, pub index: u32 }
impl Cell {
    pub fn new(depth: u8, index: u32) -> Self {
        assert!(depth <= MAX_DEPTH && index < (1u32 << depth));
        Self { depth, index }
    }
    pub fn bounds(self) -> (i64,i64) {
        let h = X >> self.depth;
        let a = i64::from(self.index)*h;
        (a,a+h)
    }
    pub fn baseline(self, curve: Curve) -> i64 { curve.height(self.bounds().0) }
    pub fn residual(self, curve: Curve) -> i64 {
        let (a,b)=self.bounds();
        curve.integral(a,b)-6*(b-a)*curve.height(a)
    }
    pub fn bound(self, curve: Curve) -> i64 {
        let (a,b)=self.bounds();
        6*(b-a)*(curve.height(b)-curve.height(a))
    }
    pub fn split(self, curve: Curve) -> (Rectangle,[Self;2]) {
        assert!(self.depth < MAX_DEPTH);
        let (a,b)=self.bounds();
        let m=(a+b)/2;
        (Rectangle { a:m,b,lo:curve.height(a),hi:curve.height(m) },
         [Self::new(self.depth+1,2*self.index),Self::new(self.depth+1,2*self.index+1)])
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Rectangle { pub a:i64,pub b:i64,pub lo:i64,pub hi:i64 }
impl Rectangle {
    pub fn area(self)->i64 { 6*(self.b-self.a)*(self.hi-self.lo) }
}
pub fn leaves(depth:u8)->Vec<Cell> {
    assert!(depth<=MAX_DEPTH);
    (0..1u32<<depth).map(|i|Cell::new(depth,i)).collect()
}
pub fn additions(curve:Curve,depth:u8)->Vec<Rectangle> {
    assert!(depth<=MAX_DEPTH);
    (0..depth).flat_map(|k|leaves(k).into_iter().map(move |c|c.split(curve).0)).collect()
}
pub fn left_sum(curve:Curve,depth:u8)->i64 {
    leaves(depth).into_iter().map(|c| {
        let (a,b)=c.bounds();6*(b-a)*curve.height(a)
    }).sum()
}
pub fn remaining(curve:Curve,depth:u8)->i64 {
    leaves(depth).into_iter().map(|c|c.residual(curve)).sum()
}
pub fn area_value(units:i64)->f64 { units as f64/AREA as f64 }
pub fn x_value(units:i64)->f64 { units as f64/X as f64 }
pub fn y_value(units:i64)->f64 { units as f64/Y as f64 }

#[cfg(test)]
mod tests {
    use super::*;
    const LINEAR:[(i64,i64);7]=[(0,1),(1,4),(3,8),(7,16),(15,32),(31,64),(63,128)];
    const QUADRATIC:[(i64,i64);7]=[(0,1),(1,8),(7,32),(35,128),(155,512),(651,2048),(2667,8192)];
    const LINEAR_ERR:[(i64,i64);7]=[(1,2),(1,4),(1,8),(1,16),(1,32),(1,64),(1,128)];
    const QUADRATIC_ERR:[(i64,i64);7]=[(1,3),(5,24),(11,96),(23,384),(47,1536),(95,6144),(191,24576)];
    #[test]
    fn exact_reference_table() {
        for (curve, sums, errors) in [(Curve::Linear,LINEAR,LINEAR_ERR),(Curve::Quadratic,QUADRATIC,QUADRATIC_ERR)] {
            for k in 0..=MAX_DEPTH {
                let (p,q)=sums[k as usize];let (r,s)=errors[k as usize];
                assert_eq!(left_sum(curve,k)*q,p*AREA);
                assert_eq!(remaining(curve,k)*s,r*AREA);
            }
        }
    }
    #[test]
    fn each_split_conserves_and_contains() {
        for curve in [Curve::Linear,Curve::Quadratic] {
            for k in 0..MAX_DEPTH {
                for parent in leaves(k) {
                    let (a,b)=parent.bounds();let m=(a+b)/2;
                    let (r,[l,h])=parent.split(curve);
                    assert_eq!(l.bounds(),(a,m));assert_eq!(h.bounds(),(m,b));
                    assert_eq!((r.a,r.b),(m,b));
                    assert_eq!(r.lo,l.baseline(curve));assert_eq!(r.hi,h.baseline(curve));
                    assert!(r.area()>0);
                    for x in r.a..=r.b {assert!(r.hi<=curve.height(x));}
                    assert_eq!(parent.residual(curve),r.area()+l.residual(curve)+h.residual(curve));
                }
            }
        }
    }
    #[test]
    fn every_level_covers_domain_and_conserves_area() {
        for curve in [Curve::Linear,Curve::Quadratic] {
            let mut previous=0;
            for k in 0..=MAX_DEPTH {
                let cells=leaves(k);
                let mut end=0;let mut bound=0;
                for c in cells {
                    let (a,b)=c.bounds();assert_eq!(a,end);assert!(b>a);end=b;
                    assert!(c.residual(curve)>0 && c.residual(curve)<=c.bound(curve));
                    bound+=c.bound(curve);
                }
                assert_eq!(end,X);assert_eq!(bound,AREA/(1i64<<k));
                let recovered=left_sum(curve,k);
                assert!(recovered>=previous);
                assert_eq!(recovered+remaining(curve,k),curve.total());
                assert_eq!(additions(curve,k).iter().map(|r|r.area()).sum::<i64>(),recovered);
                previous=recovered;
            }
        }
    }
    #[test]
    fn recovered_rectangles_have_disjoint_interiors() {
        for curve in [Curve::Linear,Curve::Quadratic] {
            let rs=additions(curve,MAX_DEPTH);
            assert_eq!(rs.len(),63);
            for (i,r) in rs.iter().enumerate() {
                for s in &rs[i+1..] {
                    assert!(r.b.min(s.b)<=r.a.max(s.a) || r.hi.min(s.hi)<=r.lo.max(s.lo));
                }
            }
        }
    }
    #[test]
    fn linear_children_are_quarter_area() {
        for k in 0..MAX_DEPTH {
            for c in leaves(k) {
                let (_,children)=c.split(Curve::Linear);
                for child in children {assert_eq!(4*child.residual(Curve::Linear),c.residual(Curve::Linear));}
            }
        }
    }
}
