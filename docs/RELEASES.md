# YouTube release registry

This is the canonical distinction between repository production assets and actual releases on the Proof & Form YouTube channel. A render, CI artifact, approved master, or private upload is not a public release. Episode numbers are internal production IDs, not public release sequence numbers.

| Production ID | Title | YouTube status | Public release date | YouTube URL |
|---|---|---|---|---|
| 0001 | Square-cube law | Repository prototype; no known YouTube release | — | — |
| 0002 | The Circle Hidden in Exponentials | Repository prototype; no known YouTube release | — | — |
| 0003 | An Orchestra of Circles | Repository prototype; no known YouTube release | — | — |
| 0004 | The Gaussian Integral | Repository example; no known YouTube release | — | — |
| 0005 | On the Linear Growth of Progress | Repository/social clip; no known YouTube release | — | — |
| 0006 | Inside the Error: Riemann Sums, Recursively | Released as public premiere (owner Studio/player evidence) | 2026-12-04 | [Watch](https://youtu.be/1vD-t3r7wJc) |

## Release 001 — Inside the Error

- Internal episode: [0006](../episodes/0006-recursive-riemann/publication.md).
- YouTube video ID: 1vD-t3r7wJc.
- Owner uploaded approved final master, confirmed 1440p60 playback option and no copyright issues reported by initial checks, then saved public visibility. Player screenshot showed premiere in progress on 2026-12-04. Post-premiere public playback has not been independently checked.
- Approved master: [CI 47408691488, artifact 15881537183](https://github.com/sguzman/math-channel/actions/runs/47408691488/artifacts/15881537183), source commit 850bcd0b7e9736cf0f1770956b9093afa07dce3e. Artifact retention is finite; source and build recipes are in Git.
- Thumbnail: generated video frame in use; custom thumbnail deferred due to YouTube phone verification quota. Replace when eligible without reuploading.
- Owner preference: allow video/audio remixing, eligible live reactions and embedding. Do not impose restrictive sharing settings by default. This preference does not independently alter repository license terms.

## Maintenance rule

For every future episode, add a row at creation, distinguishing repository-only draft/prototype, approved master, private/unlisted upload, scheduled/premiere, public release, and withdrawn/private-after-release as applicable. Record actual release date, video URL/ID, approved master commit or artifact and supporting evidence when available. Never infer publication from a successful render or an approved upload candidate. Update this registry and the episode's publication record when visibility changes; keep historical release information if a video is later withdrawn. Non-YouTube publication belongs in a separate field or note and does not establish a YouTube release. No automated publication is authorized by this registry.
