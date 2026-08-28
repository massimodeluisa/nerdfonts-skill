# Agents: nerd-fonts skill

Entrypoint for agentic tooling working on this repository.

## Read these first (mandatory)

| Doc | Why |
|-----|-----|
| **[CONVENTIONS.md](./CONVENTIONS.md)** | Skill format, data provenance, prose, git, versioning, validation |
| **[CONTRIBUTING.md](./CONTRIBUTING.md)** | Change workflow and data refresh procedure |
| **[skills/nerd-fonts/SKILL.md](./skills/nerd-fonts/SKILL.md)** | The skill itself |
| **[CHANGELOG.md](./CHANGELOG.md)** | Release history |

Follow **CONVENTIONS.md** for every change. This file is a short checklist only.

## Language policy

- Markdown, data headers, commits: English only.

## Non-negotiables

1. No glyph name, codepoint, family name or package name from memory. Source it, or look it up in `skills/nerd-fonts/data/glyphs.tsv`.
2. `SKILL.md` stays under 500 lines with a single-line description.
3. `data/glyphs.tsv` is generated; regenerate it, never edit it.
4. Every glyph in Markdown carries `nf-<set>-<name>` and `U+XXXX`; the validator must pass.
5. Bump `version` in `plugin.json` and `SKILL.md` together on every user-visible change.
6. No em dash, no filler, no co-author trailers.

## Commands

```bash
cargo run --manifest-path tools/nfskill/Cargo.toml -- validate
npx -y skills@latest add . -l
claude plugin validate .
```

## Data refresh

See `skills/nerd-fonts/data/README.md` and CONVENTIONS.md section 3.
