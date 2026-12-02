# Proof & Form — launch handoff

Active identity approved 2026-12-02; read [brand standard](README.md) and [tokens](tokens.json). Previous Black Axiom identity is superseded, not a second active channel. Historical vectors, spec, intro source and workflow are archived in [archive/black-axiom](archive/black-axiom/). Prior raster designs remain in the historical Library folder /Black Axiom/Branding/ and must not be used as current assets. Existing example episodes are unchanged. Do not rename the repository or publish anything without permission.

## Current production

- Wordmark, monogram, banner, title, theorem card and thumbnail SVG source authored in assets/. Exact PNG export and dimensional checks in export.sh.
- Native 1440p60 short ident in src/bin/proof-form-ident.rs. Dedicated CI exports graphics then builds, renders, decodes and checks ident. Typography must resolve EB Garamond; bundled Inter for support text.
- All current exports and renders pending CI and human visual review; no claim of final asset approval. First ident is silent. The ampersand is colored with the title reveal rather than independently timed to preserve coherent spacing. No account/handle verification, trademark clearance, or publication performed. The new name is owner-approved, not legally cleared.
- After successful CI, inspect actual avatar at small sizes, banner safe crop, title and ident frames, deliver artifacts and record evidence. No new episode work until the user describes the idea. Previous Google channel creation status is unverified; do not publish or change accounts without permission.

Resume from this document and docs/STATE.md; do not resurrect the archived identity.

## CI correction — 2026-12-02

[Initial run](https://github.com/sguzman/math-channel/actions/runs/46935284877) failed before graphics export: Fontconfig returned `EB Garamond,EB Garamond 08`, a valid comma-separated family alias list. Both font checks now test exact family membership, not whole-string equality; no fallback accepted. Corrected CI pending. No rendered assets or intro QA claimed.

## Graphics export verified; ident lifetime correction — 2026-12-02

[Run 46935548118](https://github.com/sguzman/math-channel/actions/runs/46935548118) passed font validation, nine PNG exports, dimensions and file-size checks, and [graphics artifact upload](https://github.com/sguzman/math-channel/actions/runs/46935548118/artifacts/15634913976). Visual inspection remains outstanding. Ident compilation failed with E0597 because register_font requires a static byte slice. Store the font bytes in a process-lifetime OnceLock instead of borrowing a local Vec. Corrected compilation/render pending CI. No design change, no font fallback, no new scope.

## Production verification — 2026-12-02

[CI 46936291866](https://github.com/sguzman/math-channel/actions/runs/46936291866) on 80207ae159e0c2f23b065669fe0d73862bf03a67 passed all steps, including graphics export, locked build, font registration, full decode and automated check (0 issues, 0 errors). [Graphics ZIP](https://github.com/sguzman/math-channel/actions/runs/46936291866/artifacts/15634874440), [ident ZIP](https://github.com/sguzman/math-channel/actions/runs/46936291866/artifacts/15638870088), [diagnostics](https://github.com/sguzman/math-channel/actions/runs/46936291866/artifacts/15635808919). Both downloaded delivery ZIP SHA256 digests matched GitHub metadata. Independent ffprobe/decode: H.264 yuv420p, 2560x1440, 60 fps, 172 frames, 2.866667 s, silent, no decode errors. All nine PNG dimensions inspected; avatar 800x800 (33157 bytes), banner 2560x1440 (342729 bytes), centered crop 1546x423. Actual graphics contact sheet, banner safe crop, avatar circular 98/48/32px samples and ident storyboard visually inspected: coherent wordmark, bronze accent, correct sample formula, no apparent clipping of essential text. Avatar lettering is small at 32px; descriptor is deliberately secondary and small in the intro. Human visual/playback approval and live YouTube Studio crop still outstanding; no publication. All sources durable in Git and outputs reproducible with locked Nix. CI artifacts expire 2027-03-02; regenerate as needed. No further implementation scope unless review identifies an issue.

## Owner visual approval — 2026-12-02

Owner approved the delivered Proof & Form branding and intro, and asked to close the rebrand campaign and move on to a new video idea. Branding implementation and available verification complete. No further branding work required. Live YouTube Studio preview/account setup and publication are not part of this completed engineering scope; no publication performed. Await the new video concept before starting episode work.
