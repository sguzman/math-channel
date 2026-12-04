# First publication candidate — owner review required

Title: Inside the Error: Riemann Sums, Recursively

Description:

What happens when we zoom into the error left behind by a Riemann sum, and repeat the same construction?

This visual explanation explores dyadic refinement for the line y = x and the parabola y = x². Each split recovers another rectangle, leaving smaller residual regions. As the process continues, the total remaining area tends to zero.

This is a geometric interpretation of left Riemann sums, not a claim of a new integration algorithm.

Proof & Form — Mathematics · Structure · Inquiry

#Mathematics #Calculus #RiemannSums

Category: Education. Language: English. Audience: not specifically made for children (owner confirms in Studio). Upload as private first; no public release without owner approval. Approved silent episode: https://github.com/sguzman/math-channel/actions/runs/47133481818/artifacts/15738121983 . Do not prepend intro or alter content. Thumbnail source: thumbnail.svg. Export via branding workflow. No publication performed.

## Publication assets verified — 2026-12-04

Branding CI [47365408807](https://github.com/sguzman/math-channel/actions/runs/47365408807) succeeded, including export checks. All four workflows on 8cb72de479e12b37bdace81a8f2fab9191854085 succeeded. [Graphics artifact 15856467096](https://github.com/sguzman/math-channel/actions/runs/47365408807/artifacts/15856467096), SHA256 c1f9dafca753e30dad80c0879093427a835f3c317acf247c0014b557b01592ba; approved [episode artifact 15738121983](https://github.com/sguzman/math-channel/actions/runs/47133481818/artifacts/15738121983), SHA256 4074281352f78259d542962375f7225571d7a28618a8bf73a89b9160e78ad487. Both downloaded ZIP hashes independently matched metadata; extracted and inspected actual watermark (150x150 RGBA, alpha extrema 0–255, 5049 bytes) and thumbnail (1280x720 RGB, 42366 bytes); no apparent clipping, dyadic rectangles correct. Original approved video extracted unchanged, ffprobe confirms H.264 yuv420p, 2560x1440, 60 fps, 4573 frames, 76.216667 s. Delivery provided to owner for private upload. Await profile publish confirmation, watermark placement and private Studio playback review, then separate owner decision on public visibility. No YouTube actions performed. No further creative work required for this package.

## Audio gate — 2026-12-04
Visuals approved; owner requested ambient/lo-fi soundtrack before publication. Silent R2 remains the approved picture master, not the intended final public mix. See ../../branding/audio/README.md. Private review/publication handoff pauses for sound design, mux preserving the video stream, and owner listening approval. No visual edits or public release.

## S02 rendered / S03 first scored candidate — 2026-12-04
Soundtrack [CI 47387323807](https://github.com/sguzman/math-channel/actions/runs/47387323807) succeeded: 2 tests passed, preview -22.26 LUFS/-10.89 dBTP. [PCM master](https://github.com/sguzman/math-channel/actions/runs/47387323807/artifacts/15867203288), [MP3 preview](https://github.com/sguzman/math-channel/actions/runs/47387323807/artifacts/15866673819). Independently downloaded PCM and approved video ZIPs; both SHA256 matched metadata. Locally muxed exact R2 and 3,658,400-sample 48 kHz stereo PCM via FFmpeg stream-copy video + AAC 256k. Candidate SHA256 64316531fe55234456b8dd5fa242ae2eb04f0abfe8a3e698e0be000c198efb07. Probe confirms 4573 video frames, 2560x1440 60fps, video duration 76.216667 s, audio 76.216000 s, both start at zero; all 4573 video packet payload SHA256 hashes match in order. Audio full decode passes; measured final AAC -22.00 LUFS, -10.64 dBTP, LRA 2.10. Independent full decoded-frame hash attempt timed out; NOT yet verified. Added reproducible mux script and pinned-input CI with full frame hash comparison, decode and loudness gates; CI pending. Candidate provided for owner listening; final approval and durable CI artifact pending. No visual re-encoding or public release. Input artifact retention finite; original renderer and score remain in Git. Do not claim subjective listening or full decoded-frame verification until evidence.


## Owner audiovisual approval / reusable opening campaign — 2026-12-04
Owner watched the scored episode and explicitly approved audio and visuals ("that was really good"). The scored-master workflow [47389213631](https://github.com/sguzman/math-channel/actions/runs/47389213631) completed successfully, including strict packet and decoded-frame identity checks; [approved scored body](https://github.com/sguzman/math-channel/actions/runs/47389213631/artifacts/15869178592), archive digest sha256:26a15ecff54bde0c50dab95b4e0d0e1b35e41c87d9b055c7bc11b8039a9af442. Preserve that 4573-frame audiovisual body and existing closing ident unchanged. Owner now explicitly requests a distinct general-purpose intro before publication, superseding the earlier no-intro restriction only for a separate opening segment. Do not publish.

Opening campaign O01: Form Emerging, independent native Oxframe 1440p60 ~3.6 s opening: staged tangent-line construction of y=x², bronze curve reveal, asymmetric wordmark and existing descriptor, ending on fully formed lockup rather than fading away. Original five-note Cmaj9 warm-key motif, deterministic 48 kHz stereo PCM and static level matching to -22 LUFS. These specific creative details and length are implementation choices for owner audition, not preapproved. Source [proof-form-opening.rs](../../src/bin/proof-form-opening.rs), [render script](../../branding/opening/render.sh), [CI workflow](../../.github/workflows/proof-form-opening.yml). Existing closing ident remains distinct. O01 source committed; render, measured QA and owner opening audition pending. O02 after approval: assemble intro plus exact approved scored body, verify no change to body picture/audio (preserve packet payloads where compatible; explicitly disclose if audio boundary or codec constraints require alternatives); provide final review copy. No account actions or publication. Stop at QA gate before public release. Do not rerender episode or alter soundtrack.

## O01 rendered — 2026-12-04
[Opening CI 47394222585](https://github.com/sguzman/math-channel/actions/runs/47394222585) succeeded at 8e03e887e62da60213c7464deb4f9e6a76eb9438. Job logs confirm 217 frames at 2560x1440, 60 fps (3.616667 s), final mix -22.02 LUFS, -12.66 dBTP. Full decode and scripted format/duration checks passed. [Opening delivery ZIP](https://github.com/sguzman/math-channel/actions/runs/47394222585/artifacts/15875834181) exists, 1223989 bytes, SHA256 reported by GitHub 3abb9ba8945ab68feb725429ddddf0100e5773b2699b44e21637bb0a6f8a5807, expires 2027-03-04. Archive not independently downloaded or visually/listening inspected in this turn. Await owner's standalone opening audition before O02; approved scored body unchanged. No publication.

## O01 owner acceptance — 2026-12-04
Owner explicitly approved both the standalone opening video and its musical sting. Form Emerging is the accepted reusable opening master (217 frames, artifact 15875834181). O01 closed. O02 next: prepend opening to the accepted scored body, preserve body decoded picture exactly and avoid changing its musical arrangement; verify boundary timing and disclose any necessary audio encoding. No creative revision or publication authorized. Final expected frame count 4790 at 60 fps (79.833333 s). Retain both original approved masters separately.
