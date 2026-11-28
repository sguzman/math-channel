# Black Axiom — launch handoff

## Approved and persistent
- Brand name and digital graphite / white / red direction; see [brand standard](README.md), [tokens](tokens.json), and [canonical vectors](assets/).
- User approved the generated profile picture, banner and intro keyframe. Final avatar is 800×800 PNG (534421 bytes); final banner is 2560×1440 PNG (963487 bytes); centered 1546×423 crop inspected: emblem, name, tagline and subject line all fit. The banner is a resized and softly padded version of the approved generated raster, not a native 2560×1440 generation.
- Exact original raster designs and these exports are saved in the user's persistent ChatGPT Library at **/Black Axiom/Branding/**. The GitHub connector does not have an operation accepting a container/file reference for binary upload, so the actual PNG bytes are not yet in this repository. Do not imply otherwise. Transfer the exact files into branding/raster/ when binary transfer is available; do not substitute new generated versions without approval. Library paths and identifiers:
  - approved-brand-board.png: libfile_fd585019c7c48191b08b2d621b4e1060
  - approved-avatar-source.png: libfile_9d0e62435910819186f699cf01cc455e
  - approved-banner-source.png: libfile_ef8d6000e9a48191adacc3d741647574
  - intro-keyframe.png: libfile_0373358758d88191b271984d7ebaf37e
  - avatar-800.png: libfile_fe7cd2de4f7481919df5415076f4573e
  - banner-2560x1440.png: libfile_2dfac95c28fc81918f52154e93fb4f66
  - banner-mobile-preview.png: libfile_cc10ed8927cc8191a796702bec4e841b
- YouTube official guidance: https://support.google.com/youtube/answer/10456525 — recommended banner 2560×1440, <=6 MB; avatar <=15 MB, renders at 98×98. No live Studio preview yet.
- Channel creation: user chose existing personal Google account with separate channel identity; business account has access/recovery problems, not recommended. Google received ID verification and showed In review on 2026-11-28; no approval verified. Do not store identity documents, emails, tokens or passwords in this public repo. No channel creation, handle claim, publishing or third-party authorization verified. vidIQ is a potential integration; actual permissions unverified.

## Next approved work
1. Render and inspect the channel ident, including actual typography and logo geometry, using the dedicated CI workflow. Initial source is src/bin/black-axiom-ident.rs. This is a roughly 2.9 s 1440p60 first motion proof with no audio, not yet a final rendered intro. Use Cinzel/Inter where supported, test typography against approved keyframe. Add restrained original sound only if appropriate; human QA of the actual intro required.
2. Persist exact PNGs in Git if a binary-transfer method becomes available. The Library backup already makes the originals retrievable independently of this chat; preserve it.
3. Once Google approves verification, user can create Black Axiom and upload approved assets; do not publish or authorize accounts without permission.
4. No new episode or additional brand exploration required at this checkpoint.

Resume in a new chat by reading this file, docs/STATE.md, branding/README.md and checking the actual latest ident workflow. All earlier examples are preserved.
