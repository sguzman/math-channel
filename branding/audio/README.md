# Proof & Form — sonic identity / proposed standard v0.1

Status: draft for owner review and listening trials, 2026-12-04. Companion to the approved visual brand; not a rebrand. Owner has accepted visuals, thumbnail and existing motion idents, but considers silence too raw and requested warm lo-fi/ambient sound and reusable audio guidelines. Do not change any approved frames. Audio approval is a new gate before first release.

## Editorial intent

A thoughtful, human-feeling space for mathematical inquiry: warm, curious, spacious, quietly purposeful. The score supports concentration rather than demands attention. Same principle as animation: purposeful development, not constant activity. Aim for ambient music with lo-fi warmth, not deliberately low-quality recording. Avoid sinister drones, triumphal trailer music, stock corporate optimism, bombastic orchestration, novelty math beeps, vocals, relentless beat and conspicuous vinyl crackle. Silence may be a deliberate brief expressive choice, not the default bed.

## Palette

- Foundation: soft felt-piano-like tones, mellow electric keys, filtered additive/subtractive pads, gentle stereo air. Rounded attacks, slow releases, warm low mids, no dominant sub-bass.
- Accent: sparse plucked or bell-like overtones, subtle harmonic swells at genuine conceptual transitions. Never require a sound to understand a proof.
- Rhythm: optional soft brushed percussion or quiet pulse, approximately 60–80 BPM if metrically organized. Beatless allowed and preferred for dense proofs. No mandatory beat grid for editing.
- Harmony: open fifths, sixths, suspended/add-tone chords, restrained sevenths/ninths, slowly shifting voicings. No repetitive dramatic tension/release every few seconds. Major/minor not mandated; avoid gloomy or saccharine default.
- Texture: modest saturation, smooth high-frequency rolloff or very low filtered noise if useful. No audible hiss by default. Stereo width with mono-compatible fundamentals. Do not imitate a named artist or existing track.
- Phrase structure: long breathing phrases (roughly 8–20 seconds), limited motif of 2–5 notes, sparse variations. Enough evolution to avoid obvious mechanical loop. Quiet ending resolves or decays naturally.

## Episode-dependent profiles

A / Quiet inquiry: beatless ambient, soft keys, evolving pad. Dense equations, proofs, contemplative openings; default first audition.
B / Gentle momentum: warm keys with subdued pulse, sparse brushed rhythm, slow chord changes. Animated construction, experimentation, exploration.
C / Spacious discovery: airy sustained tones and occasional soft melodic notes; mild harmonic lift as a genuine insight appears. Geometric or visual exploration.

These are candidates, not fixed prescriptions or approved tracks. A single episode may combine roles without abrupt stylistic cuts. Favor a recognizable family of timbres over repeating the same track in every video.

## Audio dramaturgy

Opening: establish atmosphere promptly; 0.4–1.5 s soft fade rather than long silence. During reasoning: stable low-density bed, preserve room for reading and narration. Motion/zoom: use a modest harmonic or textural evolution across several moves, not a sound on every rectangle. Insight: mild musical lift or harmonic resolution, not a loud impact. Ending: naturally carry score through the approved visual outro and decay; no compulsory extra intro. Reusable sonic logo is optional later, separate from existing silent ident masters; not part of current scope.

## Proposed production targets (house choices, not platform requirements)

- Keep original 48 kHz stereo PCM master and music stem(s), preferably 24-bit WAV, plus per-episode cue and provenance record. Export listening previews as convenient AAC/MP3; publish AAC-LC stereo 48 kHz, 192–256 kb/s with existing H.264 MP4.
- Text-led/no narration: first mix aim around -22 LUFS integrated, audition alternatives around -24 and -20 LUFS; ceiling -2 dBTP. Quiet but readily audible on phone at normal level. Do not aggressively compress or chase a platform normalization number; measure the actual encoded delivery.
- Narrated future episodes: prioritize intelligibility; target voice-led integrated mix about -16 LUFS, music initially ~15–22 dB below dialogue in overlapping passages (adjust by listening; not a rigid LUFS subtraction). Smooth gain automation, no pumping, no masking consonants.
- Verify actual duration, stereo/mono, peak and integrated loudness with FFmpeg ebur128/loudnorm measurement; full decode; no clipping, dropouts, unintended silent sections, abrupt loop seams or cut reverb. Listen at quiet and normal volumes, on speakers/headphones, with picture. Human listening is mandatory: metrics cannot determine taste or fatigue.
- Preserve the approved video stream using stream-copy mux (-c:v copy); check video packet payload hashes/order and decoded frame hashes against source, dimensions/frame count/fps and duration; audio start/end aligned to video (within one frame for presentation after codec delay handling). Pad/trim sound explicitly to exact content duration, preserve original image timeline. Keep original silent master separate; label new mix candidate until accepted. No changes to intro/outro visuals or thumbnail.
- Original procedural composition preferred for this initial campaign (Rust/FFmpeg within pinned Nix); exact source, parameters, deterministic seed, cue sheet and rights provenance in Git. No borrowed samples, tracks or unverified external licenses. If later using licensed assets, record composition and recording rights, license version, attribution and evidence of permitted YouTube use/monetization; no promise of Content ID immunity. Rendered audio/video remain generated artifacts, not committed binaries. Avoid building a general-purpose DAW or new renderer.

## First episode audition / bounded campaign

Inside the Error: approved R2 silent source run 47133481818, artifact 15738121983, 4573 frames at 60 fps (~76.217 s). Do not rerender, add an intro or modify visuals. Earlier Gaussian Integral package.sh is a useful technical precedent for procedural sine bed and stream-copy mux, not the approved sonic identity; previous bed was extremely sparse and quiet, listening approval not established.

S00: draft sonic standard, owner feedback/approval of direction.
S01: make three matched 20–30 s original listening sketches (A/B/C), same approximate loudness and same visual excerpt or time span; provide audio previews and a brief comparison. Do not confuse loudness preference with arrangement preference. Check source/provenance and measured audio. Use one bounded audition round.
S02: owner selects or combines preferred qualities; produce one full-length score for approved video, cue-aware (read actual approved timing; derive from source/frames, not guessed scene timestamps). Warm low-density opening, gradual texture evolution through repeated zooms, gentle resolution with existing outro. Save composition and reproducible mix recipe.
S03: verify final audio/video, compare video identity to approved master, provide full mixed MP4 and silent master reference; owner listening/playback QA. On acceptance, record standard revision and approved audio settings; update publication package pointer. Public release remains a separate owner decision.

Acceptance: music is audible but not intrusive; supports sustained attention, no annoying loop or beat, natural continuity, coherent with brand, no visual change, no unresolved rights/technical issues. Do not invent owner listening approval or claim acoustic inspection from numerical checks. Stop once approved. No broad music library campaign unless requested.

## S01 audition implementation — 2026-12-04
Owner approved the proposed direction and original composition instead of sourcing existing tracks; authorized Medium iteration. Three 24-second original scores authored in audition.rs: A beatless sparse keys over C-family harmony, B 80 BPM electric-key-like voicings with soft synthetic brush/pulse, C airy D-family pad with sparse upper melody. All voices synthesized from mathematical oscillators and deterministic noise; no recordings, samples or external music. These are approximate synthesized timbres, not actual recorded felt piano or electric piano. Standalone Rust renders 48 kHz stereo 24-bit PCM, short reflections and smooth fades. audition.sh measures input loudness and applies static gain toward -22 LUFS; encoded preview gate ±1 LUFS, true peak ≤ -2 dBTP, full decode. CI pending. No subjective listening assessment yet; deliver matched audio-only sketches (same 24 s duration) for owner selection. Approved picture and existing idents untouched. No publication.

## S01 verified / owner listening handoff — 2026-12-04

[CI 47377512553](https://github.com/sguzman/math-channel/actions/runs/47377512553) on 02b80d4a7d956bd73f17c4b38740ab123015b573 passed generation, two Rust tests, gain matching, peak gates and preview decodes. [MP3 audition artifact 15862446209](https://github.com/sguzman/math-channel/actions/runs/47377512553/artifacts/15862446209); [PCM masters and reports 15862308154](https://github.com/sguzman/math-channel/actions/runs/47377512553/artifacts/15862308154). Downloaded preview ZIP; SHA256 independently verified against metadata: c2e56f31d66cb097e6ad83e5b1cab61ded9c02f970f95b5fbc12b4df1403dd84. All three MP3s extracted, independently probed and fully decoded successfully: 48 kHz stereo, 24.024 s container duration (24 s intended PCM). CI measured A -22.26 LUFS/-11.68 dBTP, B -22.27/-11.40, C -22.27/-12.10. No subjective listening claim; PCM artifact not independently downloaded. Owner receives three audio-only previews for equal-duration comparison. S00/S01 complete technically; S02 awaits selection or preference combination. No changes to approved video or publication. Retention until 2027-03-04; sources reproducible in Git.

## S01 owner selection / S02 direction — 2026-12-04
Owner selected B (Gentle Momentum), describing it as relaxing without being generic. Preserve the audition's warm electric-key-like timbre, gentle 80 BPM pulse, understated percussion and harmonic character. Develop a non-looping full-length arrangement for Inside the Error, with phrase variations, sustained continuity through recursive zooms, and a gentle resolution across the existing outro. Use original synthesis and matched audition level as the starting point; no external music. This is preference approval, not approval of a final mix or mandatory genre for every episode. A/C remain available as future options. S01 listening gate passed; S02 next, followed by stream-copy mux and S03 listening QA. No picture changes, publication or new audio render in this checkpoint.

## S02 full arrangement implemented — 2026-12-04
Preserved B audition instrument equations, initial four chord phrases and rhythmic character in dedicated episode score.rs; 13 evolving six-second phrases, occasional airy accents and quieter ending. Score exact duration 4573/60 s (3,658,400 samples), 80 BPM, percussion stops before approved ident, smooth 2.6 s decay. Cue sheet distinguishes nominal scene timing from measured frame count; no claim of frame-specific synchronization. Dedicated Nix CI renders 24-bit stereo master, MP3 preview and loudness/peak checks, with -22 LUFS static gain target. Source and score saved, actual render and technical verification pending. S03 exact picture stream-copy mux remains next. No visual changes or publication.
