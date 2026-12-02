# Proof & Form — Brand standard v1.0

Approved 2026-12-02. Supersedes Black Axiom; the prior identity is historical only. This is a premium, digital-first editorial mathematics channel: mature appreciation rather than worship, design-conscious explanation rather than spectacle. The owner approved the name, descriptor, palette, type direction, wordmark-first system and restrained editorial motion. The specific layouts and marks below are implementation choices for review.

## Identity and editorial principles

**Proof & Form** — **Mathematics · Structure · Inquiry**

Mathematics as a human practice of proof, structure, abstraction and form, with care for both rigor and beauty.

1. Rigor before spectacle.
2. Form clarifies thought.
3. Beauty without mystification.
4. Mathematics as inquiry, not doctrine.
5. Restraint over theatricality.

Distinguish definitions, assumptions, proven results, conjectures, empirical observations, approximations and limitations. Failed approaches and counterexamples are as worth presenting as successes. Never infer universal explanatory power from a mathematical model. Avoid hype, mystical imagery, fabricated citations and unsupported claims. Mathematical satire remains welcome, clearly distinct from research evidence. Write plainly; let the mathematics supply the interest.

## Palette

| Token | Hex | Function |
|---|---|---|
| Charcoal | #121417 | Main dark field |
| Ink | #1E232A | Panels and deep surfaces |
| Ivory | #F3F0E8 | Main text and formulas |
| Stone | #B7B1A5 | Secondary text |
| Bronze | #B6844E | Selective emphasis, ampersand, active trace |
| Slate | #607086 | Secondary diagram geometry |
| Grid | #2B3139 | Construction guides |
| Mist | #D9D6CF | Light-background material |

Use ivory on charcoal for core text; stone for secondary labels. Bronze is an accent, not a metallic texture. Slate on charcoal is reserved for larger strokes and nonessential guides; use stone or ivory for small labels. On light paper backgrounds use charcoal or ink for text, and test bronze against the chosen background. Do not depend on color alone. Avoid aggressive black/red contrasts, ominous pulses, faux occult symbols and excessive glow. Light editorial figures are legitimate alternatives.

## Typography and marks

- Display: EB Garamond regular; wordmark title case, ampersand bronze. Body: Inter regular/medium; UI labels may use tabular numerals and spaced uppercase.
- Math: Libertinus Math is the preferred future equation typeface where supported. The pinned Oxframe math renderer currently uses bundled New Computer Modern Math; keep it until integration is verified. Do not claim a font is installed or in use merely from a token.
- Use open-licensed font packages pinned through Nix. Do not distribute font files from this repository. Actual wordmark exports must resolve the display family; no silent fallback.
- Primary wordmark: [proof-form-wordmark.svg](assets/proof-form-wordmark.svg). Secondary: [proof-form-monogram.svg](assets/proof-form-monogram.svg), P&F in a square charcoal field. Avatar and wordmark use the same typography and accent, with generous clear space. Do not bring back the triangle/incircle or the old tagline.
- Use one clear mathematical curve, grid, or construction motif per design. Decorative parametric traces are not evidence or illustrations of a theorem unless explicitly labeled and justified.

At 1440p: headline 112–148 px, chapter 76–100 px, formula 64–180 px depending on length, prose 48–64 px, labels 32–44 px, captions 52–64 px. Simplify dense compositions rather than reducing type below mobile legibility.

## Digital composition and delivery

Native 2560×1440 at 60 fps by default; optional native 4K only after validation. H.264 yuv420p, faststart, Rec.709 SDR target for delivery. Maintain 128 px horizontal and 96 px vertical safe margins at 1440p. A disciplined 12-column grid and 8 px spacing rhythm guide composition. Keep axes and labels clear of data and avoid decorative clutter. Hero result first, brand secondary. Use restrained framing, architectural spacing, fine curves, mathematical diagrams and controlled depth.

- [Banner](assets/banner.svg): 2560×1440, essential typography inside centered 1546×423 design-safe area; inspect mobile crop and actual platform preview.
- [Avatar](assets/proof-form-monogram.svg): 800×800, circular crop safe.
- [Title composition](assets/title-composition.svg): 2560×1440 sample opening.
- [Theorem card](assets/theorem-card.svg): 2560×1440, sample accurate result and interpretation.
- [Thumbnail](assets/thumbnail-template.svg): 1280×720 sample; one subject, short text, clear timestamp corner.
- Square 1080×1080 and vertical 1080×1920 exports are appropriate for social content. Academic humor may use light paper styling as in Example 0005.
- Use the assets as source, not as fixed text baked into every episode. Render through the brand-assets workflow; generated PNGs and MP4s stay out of Git.

## Motion and sound

Ident: construction lines and a parametric curve resolve; Proof and Form appear; bronze ampersand and descriptor finish the lockup. Target 2.5–3 seconds. Smooth, exact motion; no dark pulse, mystic emblem, or compulsory extended intro. Default transition 0.8–1.4 s, small changes 0.25–0.5 s, reading holds 2–5 s or longer as needed. Linear parametric time where mathematically appropriate. Steady camera, comprehensible orientation cues. Sound optional; favor subtle original accents and clear narration if used. No audio required for the first ident.

## Acceptance

Review exact dimensions, safe crops, font resolution, equation correctness, contrast, layout, motion and full video decoding. Review sound/captions if present. Obtain owner visual QA before use in published episodes. Name/handle availability and trademark clearance not verified; no account change or publication authorized. Previous episodes and the pinned production environment remain preserved. Update tokens and this standard together. See [launch handoff](LAUNCH-HANDOFF.md) for current work.
