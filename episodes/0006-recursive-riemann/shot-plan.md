# Shot plan — Inside the Error

Proposed runtime 86.87 s including the verified 2.87 s silent Proof & Form ident. Timing can be adjusted for readability; preserve the logical sequence. Keep exposition independent of renderer source. Text-led, not a voiceover requirement.

| Time | Visual | On-screen explanation |
|---|---|---|
| 0–8 s | Cold open on quadratic curve and a coarse lower sum with highlighted residual pockets. Push toward one pocket; keep established coordinate context. | What if we integrate the error itself? |
| 8–17 s | Switch explicitly to y=x on [0,1] to isolate the mechanism. Show triangle; mark midpoint; fill recovered central rectangle in bronze. Two remaining slate triangles. | Recover a rectangle. Two smaller gaps remain. |
| 17–29 s | Split view: parent and two child triangles. Zoom smoothly into one, repeat the exact construction, then pull out to show the same operation on both children. Animate all leaves at depths 1–4. | Same construction, smaller scale. Each child has one quarter of the parent's area. |
| 29–40 s | View every recovered rectangle and residual; persistent counter and matching geometric-series terms 1/4, 1/8, 1/16, …; total residual halves. End with limit of series = 1/2, not a forced fill. | The error never needs to be declared zero. It tends to zero. |
| 40–53 s | Return to y=x². Highlight coarse error pockets; isolate a selected right-hand cell with its baseline and original coordinates a,m,b. Rectangle grows from baseline inside actual residual; show both children. | E(a,b) = C(a,b) + E(a,m) + E(m,b). |
| 53–65 s | Recursively zoom 3–4 levels into a nested residual. Maintain a small overview with active cell and show sibling refinement at each level; use a split view for leftmost and right descendants to show different curvature. Use labeled normalized inset only if needed. | Same operation. Not necessarily the same shape. |
| 65–76 s | Pull back to entire curve. Refine every cell up to n=64. Show leaf bounding rectangles and telescoping height differences; display E_k ≤ [f(1)-f(0)]/2^k → 0. Keep gaps visible until proof explains limit. | The total remaining area is bounded, and the bound vanishes. |
| 76–84 s | Clean conclusion on quadratic plot: L_n = 1/3 − 1/(2n) + 1/(6n²), limit 1/3. Small continuing branch motif and final question/theme. | An integral is what remains after accounting for every scale. (Prefer precise closing: The integral is the limit of all recovered area.) |
| 84–86.87 s | Approved silent Proof & Form ident, or identical lockup if video concatenation complicates the render. | Mathematics · Structure · Inquiry |

## Motion and graphics constraints

- Hero: the error zone, not the conventional rectangular grid. Use the camera to preserve parent/child correspondence. Highlight parent bounds and child intervals; show overview before/after zoom. Do not suggest a selected branch represents the whole integral.
- Show all children simultaneously at shallow levels and all leaves in overview; no exponential camera tour. Limit live geometry to 64 leaves, with local high-resolution sampling. Recursion is conceptual beyond the displayed depth.
- Keep accumulated rectangles separate from current additions: muted bronze for recovered area, stronger bronze for new rectangles, slate translucent residuals, ivory curve, clear boundary lines or hatching. Never use color alone.
- Do not fake geometry during zoom. Use world-coordinate transforms (prefer aspect-preserving), true clipping, labeled local coordinates and distinct inset if anisotropic normalization is used. Crossfade labels separately from geometry.
- Use actual Typst equations and verified text values. No invented empirical claims. A finite rendered animation does not compute infinitely many levels.
- Review all transitions and mobile readability. If zoom gets too dense, simplify the overlay; don't hide errors by increasing opacity of the filled region.
