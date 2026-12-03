# Current identity checkpoint — 2026-12-02

**Proof & Form is the active identity.** The user approved the complete rebrand plan: name, descriptor, mature editorial principles, charcoal/ivory/bronze/slate palette, EB Garamond/Inter type, wordmark and P&F avatar, new banner and intro. Previous Black Axiom direction superseded; historical notes below are not instructions. See [launch handoff](../branding/LAUNCH-HANDOFF.md) for actual current scope. New SVGs, export pipeline and ident source authored; build, exports and visual QA pending. No new episode scope until user supplies idea. No account actions or publication.

---

# Project state

## Decisions

- Working repository name: math-channel. Final channel name and branding deferred.
- Rust, Typst, Nix flakes, Git, PCL 1.0 Draft 2.
- Oxframe 0.24.3 is the first dogfood candidate; Manim remains a valid fallback.
- Public GitHub Actions for trial builds and preview artifacts. No automated YouTube publication.

## Current checkpoint

- Bootstrap commit 10bba2da349e13906516ecaea9e6fa5d975fe680: [CI passed](https://github.com/sguzman/math-channel/actions/runs/45919333312), including dependency resolution, compilation, headless render and FFmpeg probe. Exact Cargo.lock and flake.lock now committed in 785e63a73819f1114484c0ea6a16f6c9a7cac2e8; [persistence CI passed](https://github.com/sguzman/math-channel/actions/runs/46040311193). Original smoke visual QA remains unestablished.
- Example 0001: square-cube law, text-led five-scene demo. Separate Rust binary with Oxframe math and 3d features; CI now renders the original smoke and new episode and exports a contact sheet. [First episode CI](https://github.com/sguzman/math-channel/actions/runs/45922381331) compiled but failed the layout check before rendering: overlapping scale-factor label, safe-area warnings and static pauses. The subsequent fix reduces the chart dimensions, moves labels into the safe area, shortens pauses, and renders/decodes/uploads the MP4 before the layout check. [Corrected CI run](https://github.com/sguzman/math-channel/actions/runs/46025896423) passed compilation, render, full FFmpeg decode and layout check (zero errors, one dead-time warning at 9.80–13.70 seconds). Downloaded [video artifact](https://github.com/sguzman/math-channel/actions/runs/46025896423/artifacts/15212895179) and independently decoded the MP4: H.264, 1280×720, 30 fps, 834 frames, 27.8 s, silent. Inspected the actual contact sheet: all five scenes present, labels legible, cube visibly rotates between sampled frames, and graph endpoint matches the cubic curve. Eight sampled frames of the 3D region during the warning interval had distinct hashes, supporting that the checker misses 3D movement. This is sampled QA, not a full editorial viewing. User viewed the actual MP4 on 2026-11-27 and liked the overall visual quality; scene transitions were too abrupt. Keep Oxframe as the preferred dogfood engine. Next visual refinement: smoother, intentional transitions between scenes, without sacrificing readability.
- No branding or upload selected. No audio recorded.

## Next steps

Examples 0001–0003 are accepted; user said Example 0003 was good. Example 0004 rendered and packaged; sampled visual QA, caption timing and audio signal checks completed. User viewing/listening is pending.

No local install required for the CI trial.

## Example 0002

The Circle Hidden in Exponentials: cinematic Euler-formula episode, one continuous circle/wave scene with shared angle, native mesh helix with projection traces, matched crossfade and half-turn identity finale. Initial [CI run](https://github.com/sguzman/math-channel/actions/runs/46048654670) compiled, rendered, fully decoded and uploaded [the playable draft](https://github.com/sguzman/math-channel/actions/runs/46048654670/artifacts/15222829935). Independently decoded all 1684 frames, H.264 1280×720 at 30 fps, 56.133 s. Actual storyboard inspected: title, unit circle, synchronized traces, 3D helix/projections and identity finale all present. Checker errors were three oversized decorative concentric rings intentionally cropped by frame; changed them to mathematically clipped arcs within safe margins. The sole dead-time warning at 30.70–40.10 s is contradicted by eight distinct decoded frame hashes of the 3D region at one-second intervals (31–38 s) and visible motion in storyboard. Corrected render/check pending; draft delivered as a preview, not final QA. See [episode notes](../episodes/0002-euler-circle/README.md).

### Example 0002 acceptance — 2026-11-27

- User watched the playable initial render and approved the overall visual quality, smooth movement and transitions.
- Corrected render at 22611eb5c39f688259eeaefc8e4dbc63339f6571 passed [all CI steps](https://github.com/sguzman/math-channel/actions/runs/46049091156), including locked build, render, full decode and layout check: zero errors, one previously investigated 3D dead-time warning. [Final video and storyboard](https://github.com/sguzman/math-channel/actions/runs/46049091156/artifacts/15222904344).
- Only decorative background arc clipping changed between the approved preview and corrected render; corrected render is CI-verified, not separately viewed by the user. The earlier preview supplied the human visual QA.
- Example 0002 accepted; Oxframe remains the primary renderer. Preserve both examples. No further work on this episode required absent new direction. Narration and channel branding remain deferred.

## Example 0003

An Orchestra of Circles: Fourier **series** of a square wave (not the continuous Fourier transform). Continuous linked epicycles, wave trace, native 3D separated harmonic sculpture, amplitude spectrum and convergence from 1 to 17 odd harmonics. Source and dedicated locked CI configured; compilation, render and actual QA pending. Silent prototype; previous episodes preserved.

- First Example 0003 [CI](https://github.com/sguzman/math-channel/actions/runs/46052481962) failed compilation: palette helper was named `mut`, a Rust reserved keyword. Renamed helper and all calls to `muted_color`; corrected compile/render pending.


## Render verification

[Successful CI run 46053096376](https://github.com/sguzman/math-channel/actions/runs/46053096376) at commit ac0786e0ac33ecbc685d105e67394670949c1064. [Playable MP4 and storyboard artifact](https://github.com/sguzman/math-channel/actions/runs/46053096376/artifacts/15224894017). Independently downloaded and decoded all 1908 frames without errors: H.264, 1280×720, 30 fps, 63.6 seconds. Actual storyboard inspected: title, linked epicycles and waveform, rotating 3D harmonic sculpture and spectrum, convergence and final equation all present. Layout checker: zero errors, two dead-time warnings at 31.00–41.10 and 51.70–56.30 seconds. Decoded 760×400 region hashes at each integer second 31–40 and 52–56 are all distinct within their respective intervals, and contact sheet shows changes in sculpture and plot; these warnings do not establish frozen footage. Sampled visual QA is not full human editorial review. Await user feedback on the actual video; no other work required unless defects are identified.

## Example 0004

Gaussian integral: five continuous scenes covering graph, square, density, native 3D radial Gaussian wire sculpture, polar area element and evaluation. Target 2560×1440 at 60 fps; original procedural stereo ambient audio, 720p preview, captions, thumbnail, upload copy. All source committed; first compile/render pending. Captions are provisional until actual scene timestamps are measured. No narration or permanent branding; no upload authorized. Prior examples preserved.


## Render verification — 2026-11-27

[Successful production CI](https://github.com/sguzman/math-channel/actions/runs/46058319141) at f418ec61141d1459c9435504c832a9e5ff27b18f. [Master and production package](https://github.com/sguzman/math-channel/actions/runs/46058319141/artifacts/15228086387). CI passed native rendering, audio mux, full master decode and layout check. Downloaded artifact; independent ffprobe confirms H.264 2560×1440 60 fps, 4901 frames, duration 81.683333 s, stereo AAC. Independently decoded 720p preview without errors. Inspected actual storyboard, one-second timeline contact sheet and thumbnail; all proof stages appear and final formula is legible. Adjusted standalone captions to sampled scene timing. Original CI ZIP contains provisional captions; use updated repository SRT until new package CI completes. Audio measurements mean −33.1 dBFS, peak −24.6 dBFS (quiet ambient bed, no clipping; subjective listening QA pending). Layout checker zero errors and one 3D dead-time warning at 34.50–45.40 s; 11 distinct decoded crop hashes from 35–45 s confirm movement. Human viewing/listening remains pending. No upload performed.

### Example 0004 visual feedback

User viewed the Gaussian integral example and described it as beautiful. Visual direction accepted. No separate listening assessment was stated; do not infer one. User requested a concept for a short cute mathematical joke video for Twitter/X. Concept only at this point: hairy ball theorem, deadpan scientific presentation with a spherical creature and an unavoidable tangent-vector zero. No joke-video production or publication authorized yet.

## Example 0005 — On the Linear Growth of Progress

User approved this separate joke episode, not the hairy ball concept. Square 1080×1080 60 fps, ~11 s, silent, one persistent academic graph. Elapsed integer years and cumulative progress both equal j, 0 through 12; labels and endpoint advance in lockstep; final exact-fit diagnostics and deadpan conclusion. Synthetic definitional data, no empirical study. Twitter-compatible H.264/yuv420p MP4 with faststart, plus source and storyboard. No posting authorized. First compilation/render/QA pending. Earlier examples preserved.

### Example 0005 render verification

[Initial CI passed](https://github.com/sguzman/math-channel/actions/runs/46062656708), zero layout errors and warnings. [Playable artifact](https://github.com/sguzman/math-channel/actions/runs/46062656708/artifacts/15229950023). Independently decoded X-ready H.264 yuv420p MP4 without errors: 1080×1080, 60 fps, 658 frames, 10.966667 s, 231804 bytes. Actual contact sheet confirms incremental years and final exact-fit conclusion. Sampled visual QA revealed diagnostics panel partly occluded the final diagonal despite the passing checker. Moved panel from y=-242 to y=30 into empty space; corrected render pending. Initial playable clip delivered. No posting performed.

## Black Axiom identity — 2026-11-27

Owner approved name Black Axiom and the digital-first revision of concept II, explicitly highlighting black and red. Brand standard v1.0, tokens and editable geometric mark variants plus title composition are in branding/. This is the durable source of truth for new visual work. Exact construction, typography defaults and production rules are assistant implementation decisions based on the approved concept; no claim of installed fonts, rendered ident, finalized banner exports, trademark clearance or account creation. Existing episodes remain untouched. User requested the spec and repository persistence; no further brand implementation or publishing approved at this checkpoint.


## Black Axiom launch assets — 2026-11-28

User approved profile picture, banner and intro keyframe; corrected avatar and banner exports inspected for dimensions and safe crop. Exact raster originals and exports backed up in persistent Library, not in Git; see [launch handoff](../branding/LAUNCH-HANDOFF.md) for paths, limits and next actions. Source for short animated ident and dedicated workflow committed, build/render pending. YouTube identity review pending as last observed; no publishing or account credentials stored. Resume from launch handoff.

## Proof & Form initial CI correction — 2026-12-02

Initial branding run 46935284877 failed on the strict Fontconfig family equality check, not a missing font. Updated export.sh and ident/render.sh to accept exact requested family membership in a comma-separated alias list. Retry via push-triggered CI; render and human QA remain pending.

## Graphics export verified; ident lifetime correction — 2026-12-02

[Run 46935548118](https://github.com/sguzman/math-channel/actions/runs/46935548118) passed font validation, nine PNG exports, dimensions and file-size checks, and [graphics artifact upload](https://github.com/sguzman/math-channel/actions/runs/46935548118/artifacts/15634913976). Visual inspection remains outstanding. Ident compilation failed with E0597 because register_font requires a static byte slice. Store the font bytes in a process-lifetime OnceLock instead of borrowing a local Vec. Corrected compilation/render pending CI. No design change, no font fallback, no new scope.

## Production verification — 2026-12-02

[CI 46936291866](https://github.com/sguzman/math-channel/actions/runs/46936291866) on 80207ae159e0c2f23b065669fe0d73862bf03a67 passed all steps, including graphics export, locked build, font registration, full decode and automated check (0 issues, 0 errors). [Graphics ZIP](https://github.com/sguzman/math-channel/actions/runs/46936291866/artifacts/15634874440), [ident ZIP](https://github.com/sguzman/math-channel/actions/runs/46936291866/artifacts/15638870088), [diagnostics](https://github.com/sguzman/math-channel/actions/runs/46936291866/artifacts/15635808919). Both downloaded delivery ZIP SHA256 digests matched GitHub metadata. Independent ffprobe/decode: H.264 yuv420p, 2560x1440, 60 fps, 172 frames, 2.866667 s, silent, no decode errors. All nine PNG dimensions inspected; avatar 800x800 (33157 bytes), banner 2560x1440 (342729 bytes), centered crop 1546x423. Actual graphics contact sheet, banner safe crop, avatar circular 98/48/32px samples and ident storyboard visually inspected: coherent wordmark, bronze accent, correct sample formula, no apparent clipping of essential text. Avatar lettering is small at 32px; descriptor is deliberately secondary and small in the intro. Human visual/playback approval and live YouTube Studio crop still outstanding; no publication. All sources durable in Git and outputs reproducible with locked Nix. CI artifacts expire 2027-03-02; regenerate as needed. No further implementation scope unless review identifies an issue.

## Owner visual approval — 2026-12-02

Owner approved the delivered Proof & Form branding and intro, and asked to close the rebrand campaign and move on to a new video idea. Branding implementation and available verification complete. No further branding work required. Live YouTube Studio preview/account setup and publication are not part of this completed engineering scope; no publication performed. Await the new video concept before starting episode work.

## Episode 0006 — recursive Riemann residuals (planning, 2026-12-02)

Owner proposed recursively zooming into each Riemann-sum error region and repeating the integration procedure indefinitely. Planning interpretation: incremental dyadic left-sum refinement for nondecreasing functions, exact residual recurrence, linear self-similarity demonstration then curved quadratic main case; all branches refine, zoom visits representative descendants, limit proof avoids pretending finite termination is exact. [Episode plan](../episodes/0006-recursive-riemann/README.md), separate exposition, shot plan and exact reference data recorded. Proposed 86.87 s silent text-led 1440p60, existing Proof & Form style and pinned engine. No implementation or publication authorized yet; owner confirmation of plan / Continue starts bounded production. Previous branding campaign closed.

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

## R1 owner playback feedback / R2 direction — 2026-12-03

[R1 CI 47119516360](https://github.com/sguzman/math-channel/actions/runs/47119516360) passed all five exact model tests, compilation, render, full decode and automated checks (two issues, zero errors, down from nine issues); [video artifact](https://github.com/sguzman/math-channel/actions/runs/47119516360/artifacts/15730450322). 4420 content frames plus 172 ident frames at 60 fps. Independent R1 visual inspection was not completed; owner watched the delivered revision and reported a major improvement, particularly the more lively diagrams. Owner strongly praised the closing ident: preserve it unchanged. Residual feedback: still somewhat slideshow-like; owner does not want gratuitous motion or continuously moving text/equations. This is positive feedback, not unconditional final acceptance.

Proposed next bounded motion pass (R2): prioritize continuity over motion quantity. Preserve the same visual objects across mathematical beats rather than replacing complete compositions; animate focus and camera from overview into an actual selected region, then recover the rectangle, descend into its child, and return to overview. Keep the equation and its relevant geometry spatially linked: introduce terms when their geometric counterparts become salient, preserve shared terms on subsequent equations, and hold completed expressions still for reading. Use a stable text area, restrained fades only for genuine topic changes, and no idle oscillation, decorative text motion, or unnecessary parallax. The linear-to-quadratic change should preserve a coordinate reference and clearly identify the new function; do not imply area conservation across different functions. Keep exact model, monotonic partial recovery, labeled scale, accessible text, brand, ident, and no-publication constraint unchanged. Prefer one focused continuous hero sequence first, followed by integration with existing exposition and actual render QA. Avoid endless polish cycles: after R2 render and verification, solicit a single owner playback assessment. R2 is a proposed implementation direction within the authorized motion revision; no renderer change made in this feedback checkpoint. Next Continue starts R2 implementation.

## R2 continuous linear hero — 2026-12-03

Owner approved continuity-led direction and authorized iteration. First implementation replaces the three separate linear scenes (initial construction, local zoom, series) with a single persistent scene. World-coordinate square camera zooms into actual selected right-child bounds and returns to overview; each original recovered rectangle is clipped against the camera bounds, not recreated or erased. Global refinement remains continuous and monotone. Small persistent map shows all branches and camera footprint. Stationary series terms enter as their corresponding global additions occur, and the concluding integral appears after pullback. Preserves exact model and all existing quadratic scenes for this first verification pass. Old linear scene functions retained temporarily as R1 reference in source; no additional engine or dependencies. This is the first R2 render candidate, not proven visually successful. CI and actual motion inspection pending; verify transient clipping, term legibility, camera correspondence and pacing, then decide whether to integrate the same continuous approach into quadratic sequence. Outro unchanged. No publication.

## R2 linear hero verification — 2026-12-03

[CI 47129563646](https://github.com/sguzman/math-channel/actions/runs/47129563646) passed every step, all five model tests, and layout checker with zero errors. Both downloaded artifact ZIP hashes match metadata. Independent ffprobe confirms H.264 yuv420p, 2560×1440, 60 fps, 4425 frames, 73.75 s, 3544102 bytes; independent full FFmpeg decode passed. Actual five-second storyboard inspected: persistent linear canvas, accumulating series terms, miniature map and camera footprint are visible; no apparent clipping or overlap in sampled images. Remaining two dead_time warnings concern quadratic shape comparison (42.3–46.4 s) and concluding formula (66.2–70.87 s), not linear hero. Still samples cannot establish subjective smoothness. Next: integrate persistent camera into quadratic segment and retain shape comparison, convergence and ident. No owner QA requested for intermediate candidate. [Video](https://github.com/sguzman/math-channel/actions/runs/47129563646/artifacts/15733824084), [diagnostics](https://github.com/sguzman/math-channel/actions/runs/47129563646/artifacts/15733174326). No publication.

## R2 quadratic integration — 2026-12-03

Confirmed prior verification commit a0b2532ec372853bf96a8d10f1da1185a5f0ad3a on main. Replaced quadratic comparison, zoom and conclusion slides with one persistent world-coordinate canvas. Square isotropic viewport covers rightmost quadratic residual using a side length twice the selected interval width, bounded by unit domain; actual child rectangle outlined before camera motion. All recovered rectangles remain in world coordinates and are clipped against view; global miniature map tracks viewport. Residual identity terms appear with the initial split; explicitly normalized left/right shape comparison temporarily replaces map without removing main geometry. Pullback preserves all refinement, then convergence bound, limit and exact quadratic value appear alongside the same plot rather than a new full-frame title card. Retired R1-only scene functions removed (recoverable from history). Episode now three content scenes plus unchanged ident, instead of seven. Need CI and sampled actual frames: verify square clipping, identity widths, map/comparison handoff, result text, timing and no transient layout issues. This is implementation, not final playback acceptance. No publication.

## R2 integrated layout correction — 2026-12-03

[CI 47132112263](https://github.com/sguzman/math-channel/actions/runs/47132112263) passed 5/5 model tests, compilation, 4401-frame content render, 172-frame ident, concatenation, full decode and artifact upload; failed checker (one too_fast error and two dead_time warnings). Downloaded actual diagnostics ZIP 15739165399 and inspected report.json. Error: quadratic world-window label appears for only 0.3 s around 60.5 s, versus estimated 1.8 s reading requirement. Replaced transient numerical labels with a stationary equal-axis world-coordinate caption; miniature map retains the moving footprint. No mathematical or timing changes. Remaining static holds 3.6 s and 3.9 s are comparison/result reading time; retain rather than introduce gratuitous movement. Corrected render and independent playback sampling pending. No publication.
