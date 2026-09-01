# Changelog

All notable changes to this project are documented here. The format follows [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/) and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [1.0.1] - 2026-08-29

### Added

- Added baseline alignment guidance for web pages and terminal fallback fonts.
- Added the social preview image, its HTML source and the Nerd Fonts logo under assets/.
- Added THIRD-PARTY-NOTICES.md with the Nerd Fonts MIT notice and the icon set licenses.

### Changed

- Bumped actions/checkout and actions/setup-node to v7 in the validation workflow.
- Noted that WezTerm bundles the Nerd Font Symbols like Ghostty.

## [1.0.0] - 2026-08-28

### Added

- Added the `nerd-fonts` skill with the icon policy, review mode, font selection, install, verification and lookup guidance.
- Added the glyph snapshot `data/glyphs.tsv` from Nerd Fonts v3.5.1 (10,995 named glyphs).
- Added `references/common-icons.md`, `references/glyph-sets.md`, `references/fonts.md`, `references/terminals.md`, and `references/font-patcher.md`.
- Added Claude Code plugin and marketplace manifests exposing the repository as the `nerd-fonts` plugin.
- Added the validation script and the GitHub Actions workflow.
