# Contributing

Rules live in [CONVENTIONS.md](./CONVENTIONS.md). Agent entrypoint: [AGENTS.md](./AGENTS.md).

## Before you start

1. Read CONVENTIONS.md.
2. Branch from an up-to-date `main`: `fix/...`, `feat/...`, `docs/...`, `data/...`.
3. Confirm the toolchain: Rust stable (`cargo`), Node 22 (`npx`), `claude` CLI (optional, for `claude plugin validate`).

## What to contribute

| Welcome | Needs an issue first |
|---------|----------------------|
| Corrections with a cited upstream source | Changing the icon policy (MUST/NEVER rules) |
| New terminal or editor snippets, verified against the tool's docs | Adding executable scripts to the skill |
| Data refresh for a new Nerd Fonts release | Splitting the skill into several skills |
| Shorter, clearer wording | Non-English content |

## Data refresh for a new Nerd Fonts release

1. Regenerate `skills/nerd-fonts/data/glyphs.tsv` with the command in `skills/nerd-fonts/data/README.md`; update the release tag there.
2. Recompute `references/glyph-sets.md` counts and ranges with `cargo run --manifest-path tools/nfskill/Cargo.toml -- sets`.
3. Update `EXPECTED_ROWS` in `tools/nfskill/src/tsv.rs` if the glyph count changed.
4. Rebuild `references/common-icons.md` from `data/common-icons.txt` if any listed name disappeared: `cargo run --manifest-path tools/nfskill/Cargo.toml -- icons skills/nerd-fonts/data/common-icons.txt skills/nerd-fonts/references/common-icons.md`.
5. Refresh `references/fonts.md` from the release assets, the upstream README table, `brew search --cask nerd-font`, and the Scoop bucket.
6. Update `nerd-fonts-release` in the `SKILL.md` frontmatter and every provenance header.
7. Bump the version in `.claude-plugin/plugin.json` and `SKILL.md`; add a `CHANGELOG.md` line.

## Verify

```bash
cargo run --manifest-path tools/nfskill/Cargo.toml -- validate
npx -y skills@latest add . -l
claude plugin validate .
```

## Pull request

- One topic per PR.
- English description: what changed and the source of every new fact.
- CI must be green.

## License

Contributions are licensed under the repository [MIT license](./LICENSE). Nerd Fonts, its patcher and its glyph sets belong to their respective authors; see the upstream repository for their licenses.
