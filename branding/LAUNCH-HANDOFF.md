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
