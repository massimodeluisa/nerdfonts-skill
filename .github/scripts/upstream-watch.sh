#!/usr/bin/env bash
# Weekly upstream watch: a new Nerd Fonts release, and Homebrew cask names in fonts.md that stopped resolving.
set -u

root="$(cd "$(dirname "$0")/../.." && pwd)"
skill="$root/skills/nerd-fonts/SKILL.md"
fonts="$root/skills/nerd-fonts/references/fonts.md"
repo="${GITHUB_REPOSITORY:-massimodeluisa/nerdfonts-skill}"
dry_run=0
[ "${1:-}" = "--dry-run" ] && dry_run=1

pinned="$(sed -n 's/^  nerd-fonts-release: //p' "$skill" | head -1)"
latest="${NF_LATEST_OVERRIDE:-$(gh api repos/ryanoasis/nerd-fonts/releases/latest --jq .tag_name)}"
printf 'pinned %s, upstream %s\n' "$pinned" "$latest"

open_issue() {
  local title="$1" body="$2"
  if gh issue list --repo "$repo" --state open --search "in:title \"$title\"" --json title --jq '.[].title' | grep -Fxq "$title"; then
    printf 'issue already open: %s\n' "$title"
    return
  fi
  if [ "$dry_run" = 1 ]; then
    printf 'would open issue: %s\n---\n%s\n---\n' "$title" "$body"
    return
  fi
  gh issue create --repo "$repo" --title "$title" --body "$body"
}

if [ -n "$latest" ] && [ "$latest" != "$pinned" ]; then
  open_issue "Nerd Fonts $latest released: refresh the data snapshot" "$(cat <<EOF
Upstream published $latest; the skill pins $pinned.

Refresh checklist (CONTRIBUTING.md, Data refresh):

- [ ] Regenerate \`skills/nerd-fonts/data/glyphs.tsv\` with \`nfskill snapshot\` and update \`data/README.md\`
- [ ] Recompute \`references/glyph-sets.md\` with \`nfskill sets\`
- [ ] Update \`EXPECTED_ROWS\` in \`tools/nfskill/src/tsv.rs\` if the glyph count changed
- [ ] Refresh \`references/fonts.md\` from the release assets, the upstream README table, \`brew search --cask nerd-font\` and the Scoop bucket
- [ ] Update \`nerd-fonts-release\` in \`SKILL.md\`, every provenance header, and the counts quoted in \`SKILL.md\`
- [ ] Bump the version in \`.claude-plugin/plugin.json\` and \`SKILL.md\`, add a \`CHANGELOG.md\` entry

Release notes: https://github.com/ryanoasis/nerd-fonts/releases/tag/$latest
EOF
)"
fi

missing=""
while read -r cask; do
  code="$(curl -s -o /dev/null -w '%{http_code}' "https://formulae.brew.sh/api/cask/$cask.json")"
  if [ "$code" != "200" ]; then
    missing="$missing- \`$cask\` (HTTP $code)
"
  fi
done < <(grep -o -E 'font-[a-z0-9+-]+-nerd-font' "$fonts" | sort -u)

if [ -n "$missing" ]; then
  open_issue "Homebrew casks in fonts.md need review" "$(printf 'These cask names from references/fonts.md are not served by formulae.brew.sh:\n\n%s\nCheck them with `brew search --cask nerd-font` and fix the table.' "$missing")"
else
  printf 'all Homebrew casks in fonts.md resolve\n'
fi
