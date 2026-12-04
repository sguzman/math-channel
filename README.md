# Proof & Form

*Mathematics · Structure · Inquiry*

A design-conscious mathematics channel and public production repository for rigorous exposition, visual explanation, research-adjacent inquiry and occasional mathematical satire. Mathematics is a practice of reasoning, structure and form, appreciated critically rather than mythologized. See the [approved brand standard](branding/README.md) and [design tokens](branding/tokens.json).

## Status

Oxframe is the first engine under evaluation, not an irreversible commitment. The first public YouTube premiere was launched on 2026-12-04. See the [YouTube release registry](docs/RELEASES.md) for released videos versus repository-only prototypes. See [project state](docs/STATE.md) and the [engine trial](docs/ENGINE-TRIAL.md).

## Development

The environment is defined by [flake.nix](flake.nix). Use Nix for all project tooling; no global Cargo installation, npm, or Python is required for this trial.

```sh
nix develop
cargo run --release -- check
cargo run --release -- render --out out/trial.mp4
```

The first build downloads and compiles dependencies. Reuse the Nix store and Cargo cache between runs. Both flake.lock and Cargo.lock are committed; use locked builds. Do not delete caches to troubleshoot routine errors.

The original smoke animation remains a technical test. A separate [example episode](episodes/0001-square-cube/README.md) exercises 2D graphics, true 3D meshes, plots and Typst typography. Render it with:

```sh
nix develop -c cargo run --release --bin example-0001 -- render --out out/example-0001.mp4
```

The example is a silent, text-led visual prototype; no permanent branding or publication is implied.

## Organization

- `src/`: renderer-specific scene code.
- `episodes/`: renderer-independent exposition, narration, shot plans, references and mathematical data.
- `docs/`: production decisions, engine acceptance criteria, current state.
- `branding/`: active identity, design tokens, editable SVGs and export pipeline.
- `branding/archive/`: superseded historical branding, not production assets.
- `out/`: generated previews, reports and videos; ignored by Git.

## License

Original source and creative materials explicitly included in this repository are released under the [Permissive Commercial License, version 1.0 — Draft 2](LICENSE). This is a custom source-available license, not an OSI-approved open-source license. Third-party dependencies and assets retain their own licenses. No trademark rights or rights in third-party media are granted. The [canonical license project](https://github.com/sguzman/permissive-commercial-license) documents the license's draft and review status.

## Example 0002

[The Circle Hidden in Exponentials](episodes/0002-euler-circle/README.md) — a more ambitious Euler-formula visual prototype with continuous 2D motion and native 3D geometry. Render with `nix develop --no-update-lock-file -c cargo run --locked --release --bin example-0002 -- render --out out/example-0002.mp4`. See the dedicated [CI workflow](.github/workflows/example-0002.yml). Initial render unverified.

## Example 0003

[An Orchestra of Circles](episodes/0003-fourier-orchestra/README.md) — Fourier series, rotating phasors, spectral sculpture and convergence. Render via the dedicated example-0003 binary and workflow.

## Example 0004

[The Gaussian Integral](episodes/0004-gaussian-integral/README.md) — native 1440p60 production example, proof, 3D Gaussian sculpture and YouTube delivery package.

## Example 0005

[On the Linear Growth of Progress](episodes/0005-linear-progress/README.md) — a short academic-figure meme for social media.

## Channel presentation

See the [launch handoff](branding/LAUNCH-HANDOFF.md) for brand assets, ident and verification status. Examples 0001–0005 are historical prototypes, not known YouTube releases. Episode 0006 is the first public premiere; see the [release registry](docs/RELEASES.md).
