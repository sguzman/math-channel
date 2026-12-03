# Episode 0006 — Inside the Error (working title)

## Owner concept and scope

2026-12-02: the owner proposed Riemann sums without a finite stopping point: zoom into each error zone and repeat the procedure indefinitely. Requested high-reasoning planning and interpretation before production.

Interpretation proposed for approval: preserve the already recovered area; treat each remaining region as a new local integration problem; bisect, recover an additional rectangle, and recursively process both child residuals. All branches are refined at each displayed level. Camera visits selected descendants and an overview shows every branch. No claim of a novel quadrature algorithm: this is an incremental geometric interpretation of dyadic left Riemann sums for increasing functions.

## Editorial / production decisions proposed

- Working title: Inside the Error. Alternate: Riemann Sums: Inside the Error.
- Begin with y=x for exact self-similarity and an elementary geometric series; use y=x² as the main curved example. Both on [0,1]. Show the area as a limit, never imply that a finite partition equals the integral.
- Proof & Form visual standard: ivory curve, bronze recovered rectangles, slate residuals with distinct boundaries. Maintain clear contrast and scale labels. Smooth camera transformations, not jump cuts.
- Target 80–90 seconds, native 2560×1440, 60 fps, silent text-led exposition by default (narration not selected). Short approved ident at end rather than before the hook. No upload or publication.
- Use existing pinned Oxframe/Rust/Typst and Nix environment. No custom engine, new dependency campaign or retroactive changes to other videos.
- Detailed [mathematics](exposition.md), [shot plan](shot-plan.md), [exact reference data](reference-data.json).

## Production acceptance / handoff

P00 — Plan and exact mathematics recorded; owner confirmed interpretation and authorized production.
P01 — Implement pure Rust residual/refinement model and tests against exact rational identities and reference table. Test child residual partition, rectangle containment, unique interval coverage, monotonic area increase and area conservation; distinguish coordinates from display camera.
P02 — Implement storyboard in a dedicated src/bin/example-0006.rs; bounded camera zoom and dynamic overlays, branch overview, labels and formula reveal. At most 64 live residuals; finite rendering is illustration of infinite recursion. Use exact dyadic geometry; do not interpolate between incompatible area states.
P03 — Dedicated CI, locked Nix build, model tests, native render, H.264/yuv420p/faststart delivery, ffprobe, full decode, layout checks, storyboard and artifact upload. Preserve prior episodes and lockfiles. If an automated check cannot certify geometry or motion, verify separately rather than ignoring it.
P04 — Inspect actual rendered sequence, sample each recursive level, confirm zoom targets and true scaling, legibility and math values. Record exact commit/run/artifact and limitations. Deliver playable file and ask for one owner visual QA pass. No publication.

Owner authorized P01–P04; proceed within this bounded campaign. No need to invent additional shots or episodes.

## P01 — production authorized; model implementation

Owner approved P00 and authorized P01–P04. Exact integer geometry implemented in src/recursive_riemann.rs, with 1/64 horizontal, 1/4096 vertical and 1/(6·64³) area units. Tests cover both reference tables, every split, partition coverage, area conservation, bound, monotone recovery, pairwise rectangle interior disjointness and linear child scale. Standalone pinned Rust test workflow added; no new dependencies or lock changes. Test execution pending. P02 animation remains next after verification; do not claim rendered video.

## P01 verified / P02 first animation implementation

Exact model CI [47007164722](https://github.com/sguzman/math-channel/actions/runs/47007164722): five tests passed, zero failures. First renderer source and dedicated episode workflow implemented. The overview uses exact accumulated rectangles and sampled residual strips; area counters use integer model. Local view follows rightmost dyadic descendants with a continuously varying world interval and isotropic coordinate scaling; global outline tracks selected interval. Local rectangle grows within the selected residual, global level advances at completed recovery. This first pass is a render candidate, not verified visual acceptance. Remaining QA includes local transition consistency, comparison of leftmost versus rightmost quadratic shape, mathematical label placement, timing, and review of actual output. Dedicated workflow renders approved ident and concatenates to final MP4. No dependency changes. P02/P03 pending CI; P04 pending actual visual inspection.

## First render review / P04 corrections

[CI 47007557793](https://github.com/sguzman/math-channel/actions/runs/47007557793) passed exact tests, build, native render, concatenation and full decode. [First delivery artifact](https://github.com/sguzman/math-channel/actions/runs/47007557793/artifacts/15673791861) downloaded; ffprobe confirms H.264 yuv420p 2560x1440 60 fps 5177 frames 86.283333 s. Actual 5-second storyboard and diagnostic JSON inspected. Nine warnings: eight reading/static intervals (some checker misses discrete refinement), one full-frame conclusion cover exceeding safe area; zero errors. First storyboard shows correct general geometry but quadratic overview restarted at coarser levels, shape comparison missing, and local view transition visibly removed recovered fill. Corrected candidate aligns quadratic scene depths 1→2→5→6, includes explicitly normalized leftmost/rightmost comparison, shrinks conclusion cover, and retains recovered area in global overview while local view switches to right child. Local crop interpolation is still a simplified magnification rather than a seamless full-screen camera; detailed frame review pending. Reading holds intentional but pacing still requires owner review. Corrected render not verified yet; do not present draft as final.

## Comparison layout correction — 2026-12-02

[Run 47014701749](https://github.com/sguzman/math-channel/actions/runs/47014701749) passed geometry tests, build, rendering, full decode and artifact upload, but failed layout check: one text_overlap (comparison normalization caption overlaps the old Remaining counter), nine dead_time warnings. Downloaded diagnostic ZIP and inspected report.json and issue crop. Fixed by fading counters out before the comparison card appears, without changing the displayed partition, mathematical values or runtime. Corrected CI pending. Static reading holds remain a pacing consideration; not claimed as zero warnings. No publication.

## P04 — corrected production render delivered for owner QA

[Run 47019609092](https://github.com/sguzman/math-channel/actions/runs/47019609092) on 37c527ae550901344d22185e57a65edc6892248d passed all steps and five exact-model tests. [Video ZIP](https://github.com/sguzman/math-channel/actions/runs/47019609092/artifacts/15677933798), [diagnostics](https://github.com/sguzman/math-channel/actions/runs/47019609092/artifacts/15677493966). Downloaded both ZIPs; SHA256 matches GitHub metadata. Independently probed final MP4: H.264 yuv420p, 2560×1440, 60 fps, 5177 frames, 86.283333 s, silent, 2969160 bytes. Full independent FFmpeg decode exited zero. Inspected rendered five-second contact sheet and diagnostics report: normalized shape comparison and conclusion visible, no apparent remaining counter overlap; checker zero errors and nine dead_time warnings. Still-image sampling is not full subjective playback review. Local zoom uses side-by-side world-coordinate magnification, not a full-screen camera; normalized comparison uses explicitly independent axis scaling. Some static holds (up to about 7.5 s in the comparison) are intentional reading time but pacing is subject to owner QA. No further unapproved work or publishing. P00–P03 complete, P04 automated/independent file checks and sampled visual inspection complete; owner playback approval pending. Artifact retention until 2027-03-03; all source in Git, regenerate via workflow.

## Owner motion feedback / revision R1 — 2026-12-03

Owner reviewed 47019609092: mathematics/visuals mostly fine, but movement too stiff and slideshow-like; initially requested no edits, then explicitly authorized resuming revision on Dec 3. Scope: motion, camera and pacing only; existing math model, brand, output pipeline and dependencies preserved. R1 replaces discrete global rectangle pop-in with continuous vertical growth inside each valid residual, updates residual boundaries from the same fractional level signal, and labels exact counters as completed-level values. Inset now uses a shared world-coordinate field and continuous refinement signal; camera moves into the right child without deleting a recovered rectangle in place (filled region leaves viewport via rising baseline). Added scene fades, reduced static holds and avoided linear recap resetting to a smaller partition. Shorter runtime is an intentional editorial decision subject to owner approval. Inset remains side-by-side, with isotropic scaling; not claiming full-screen camera travel. Need CI compilation/render, compare warning durations and inspect motion sequence, verify no transient geometry or text overlap before delivery. Prior render preserved in Git history. No publication.
