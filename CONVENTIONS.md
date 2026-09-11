# CONVENTIONS: nerd-fonts skill

Mandatory rules for humans and agents working on this repository. When any other document disagrees, this file wins.

Related: [AGENTS.md](./AGENTS.md), [CONTRIBUTING.md](./CONTRIBUTING.md), [skills/nerd-fonts/SKILL.md](./skills/nerd-fonts/SKILL.md), [CHANGELOG.md](./CHANGELOG.md), [LICENSE](./LICENSE).

---

## 1. Language

- Everything in this repository is English: Markdown, comments, commit messages, PR titles, data headers.
- Product names keep their upstream spelling (`Nerd Fonts`, `JetBrainsMono Nerd Font`, `CaskaydiaCove Nerd Font`).

---

## 2. Skill format

The skill follows the [Agent Skills specification](https://agentskills.io/specification) and the discovery rules of the [skills CLI](https://github.com/vercel-labs/skills).

| Rule | Value |
|------|-------|
| Skill directory | `skills/nerd-fonts/` (the directory name equals the frontmatter `name`) |
| `name` | `nerd-fonts`: lowercase letters, digits, single hyphens, 64 chars max |
| `description` | One line, 1 to 1024 chars, wrapped in double quotes (it contains `: `), says what the skill does and when to use it, ends with a `Triggers:` list; never summarizes the workflow |
| Body | Under 500 lines; rules as short `MUST / SHOULD / NEVER` bullets grouped by topic; tables for data; fenced code for runnable commands |
| References | One level deep: `references/*.md` and `data/*`; linked with relative paths from `SKILL.md` |
| Executable code | None inside `skills/nerd-fonts/`. Repository tooling lives in `tools/nfskill` (Rust); lookup recipes in the docs are `grep`, `awk`, `jq` and `curl` one-liners |
| Plugin manifests | `.claude-plugin/plugin.json` (name, version, description, author, license, keywords) and `.claude-plugin/marketplace.json` with a single entry `source: "./"` and no `version` field |

---

## 3. Data provenance

- Allowed sources for any font, package, family, glyph, codepoint, range or count: the upstream [releases API](https://api.github.com/repos/ryanoasis/nerd-fonts/releases/latest), the upstream [README](https://github.com/ryanoasis/nerd-fonts#readme) and wiki, `glyphnames.json` from the upstream repo, the Homebrew cask index (`brew search --cask nerd-font`), the Scoop bucket `matthewjberger/scoop-nerd-fonts`, and <https://www.nerdfonts.com/font-downloads>.
- Nothing is written from memory. A fact without a source is a bug.
- `skills/nerd-fonts/data/glyphs.tsv` is generated, never edited by hand. Regenerate with the command in `skills/nerd-fonts/data/README.md`.
- Every reference file starts with a provenance header: upstream release, retrieval date, exact source.
- Every glyph shown in Markdown appears with its `nf-<set>-<name>` and `U+XXXX`; `nfskill validate` checks each pair against the TSV.
- When Nerd Fonts publishes a new release: regenerate the TSV, recompute `references/glyph-sets.md`, rebuild `references/common-icons.md` from `data/common-icons.txt`, refresh `references/fonts.md` from the release assets and README table, update `nerd-fonts-release` in the `SKILL.md` frontmatter, bump the version (section 7), and record it in `CHANGELOG.md`.

---

## 4. Prose

- No em dash (U+2014). Use commas, colons, or periods.
- No filler: "seamless", "robust", "leverage", "not only... but also", "it's important to note".
- No strawman antithesis ("X is not because of Y, it is because of Z" when nobody claimed Y).
- Terse. Tables for scannable data, numbered steps for procedures, one idea per bullet.
- Code blocks are runnable as written. Paths in `SKILL.md` are relative to the skill directory.

---

## 5. File naming

- Markdown and data files: `kebab-case.md`, `kebab-case.tsv`.
- Root policy docs: `UPPERCASE.md` (`README.md`, `AGENTS.md`, `CONVENTIONS.md`, `CONTRIBUTING.md`, `CHANGELOG.md`).
- Do not keep historical implementation plans or design dumps in this repository.

---

## 6. Git and changelog

- Commits: `type: summary`, lowercase, imperative, subject only. No body, no trailers, never `Co-Authored-By` or any LLM attribution. Types: `feat`, `fix`, `chore`, `refactor`, `docs`, `ci`, `test`.
- One logical change per commit.
- `CHANGELOG.md` follows [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/) with `### Added`, `### Changed`, `### Removed`, `### Fixed`. Work accumulates under `## [Unreleased]`, one short past-simple line per commit, until a release moves it under a version heading.
- No force-push to `main`. No secrets in the repository.

---

## 7. Versioning

- SemVer. The version lives in `.claude-plugin/plugin.json` and in `metadata.version` of `SKILL.md`; both change together. The marketplace entry carries no version so `plugin.json` wins.
- Bump on every user-visible change: patch for wording and data refresh, minor for new sections or references, major for a changed policy.

---

## 8. Validation checklist

Run before every commit that touches the skill:

```bash
cargo run --manifest-path tools/nfskill/Cargo.toml -- validate
npx -y skills@latest add . -l
claude plugin validate .
```

Expected: the validator prints `OK`, the skills CLI lists exactly one skill (`nerd-fonts`), the plugin validator passes. CI runs `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, the validator, and the skills CLI discovery on every push. Repository tooling is Rust (`tools/nfskill`); no other language is used for scripts.

---

## 9. Safety

- The skill never instructs destructive operations. Install commands are run by the user, on the user's machine.
- `sudo` appears only where the OS requires it (system-wide font directories, Arch `pacman`) and is stated explicitly.
- The skill does not collect or send data; the skills CLI telemetry is the user's choice.
