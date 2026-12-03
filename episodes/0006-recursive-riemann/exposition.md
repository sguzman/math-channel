# Recursive residual refinement — mathematical exposition

## Definition and invariant

Take a continuous nonnegative nondecreasing function f on [0,1]. For any interval [a,b], the left lower rectangle has area (b-a)f(a). The residual region is the portion between y=f(a) and y=f(x) over that interval. Let E(a,b)=∫_a^b [f(x)-f(a)] dx. Boundary overlaps are measure zero.

Set m=(a+b)/2. The next recovered rectangle spans x∈[m,b] and y∈[f(a),f(m)]. Its area is C(a,b)=(b-m)(f(m)-f(a)). The two child residual regions have baselines f(a) on [a,m] and f(m) on [m,b], respectively. All interiors are disjoint. Exact identity:

E(a,b)=C(a,b)+E(a,m)+E(m,b).

Previously recovered rectangles remain unchanged. This is an area decomposition, not numerical subtraction of an unknown integral. Rectangles are computed entirely from function evaluations.

Starting with one left rectangle, refine every leaf at each level. At level k, n=2^k and x_i=i/n. The accumulated recovered area is exactly the usual uniform left Riemann sum L_n=(1/n)Σ_{i=0}^{n-1} f(i/n). Refinement adds L_{2n}-L_n≥0. All residuals are processed, even when the camera isolates one branch.

## Convergence

The residual in a leaf lies within the bounding rectangle of width b-a and height f(b)-f(a). Hence E(a,b)≤(b-a)(f(b)-f(a)). At level k the total E_k=∫_0^1 f(x)dx-L_n satisfies

0≤E_k≤(f(1)-f(0))/2^k.

The sum of vertical differences telescopes. The bound tends to zero; consequently the infinite accumulated area equals the integral. Any displayed finite depth is still an approximation unless the function is constant on the cells. This specific lower-rectangle construction uses monotonicity; arbitrary continuous functions would require minimum-based Darboux lower rectangles or a more general signed-error analysis, outside the episode scope.

## Exact self-similarity: f(x)=x

The initial left rectangle has zero area. The residual is a triangle with area 1/2. At the first split recover a 1/2 by 1/2 rectangle of area 1/4; the remaining two triangles each have area 1/8. Each child is a half-scale copy of the parent, so its area is one quarter of its parent. At each full refinement, half the total residual is recovered and half remains.

At depth k, L_n=1/2-1/(2n), E_k=1/(2n). For k≥1, the added area at level k is 2^(-k-1). Thus the integral is 1/4+1/8+1/16+…=1/2. The equality is an infinite-series result, not a finite visual claim.

## Curved case: f(x)=x²

The same recurrence and bounds hold. The initial error is not a triangle. Some normalized descendants differ in shape; only the leftmost descendant retains the same normalized quadratic. For h=b-a>0, use local coordinates u=(x-a)/h, v=(y-f(a))/(f(b)-f(a)). The normalized upper boundary is

v=(2au+hu²)/(2a+h).

This is quadratic at a=0 and approaches linear for h/a→0 when a>0. Do not say all error regions are self-similar or fractal. If the animation uses independent horizontal and vertical normalization, label it and show scales; prefer aspect-preserving physical zoom plus a labeled inset when necessary. Normalized area is not original area: multiply by h(f(b)-f(a)).

The exact recovered area follows from the sum of squares:

L_n=(n-1)n(2n-1)/(6n³)=1/3-1/(2n)+1/(6n²).

The residual is E_k=1/(2n)-1/(6n²). Its limit is zero and L_n→1/3. Use the exact table as a model-test oracle. The explicit value 1/3 is derived from the finite sum and its limit, not assumed via antiderivatives for the convergence proof.

## Interpretation and claims

This is dyadic Riemann refinement visualized as successive nonoverlapping additions to the filled area. It is related to subdivision trees, not a new integration formula or a claim of infinite computation. Refinement of selected branches alone would not guarantee convergence across the full interval; the video processes every leaf at each level. Visual zoom explores a representative path; it does not discard the other branches.

A renderer necessarily stops at finite depth. Use a visible continuation cue and a separate mathematical limit argument, rather than filling residuals by fiat.
