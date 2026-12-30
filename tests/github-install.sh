#!/bin/sh
# Exercise Cargo's Git installer without contacting GitHub or using a real profile.
set -eu

project=$(CDPATH= cd "$(dirname "$0")/.." && pwd -P)
work=$(mktemp -d "${TMPDIR:-/tmp}/eos-git.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
work=$(cd "$work" && pwd -P)
export RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
export HOME="$work/home" CARGO_HOME="$work/cargo" CARGO_TARGET_DIR="$work/target"
export PATH="$HOME/.local/bin:$PATH"
unset GIT_DIR GIT_COMMON_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY
export GIT_CONFIG_GLOBAL="$work/gitconfig" GIT_CONFIG_NOSYSTEM=1
export CARGO_NET_GIT_FETCH_WITH_CLI=true GIT_ALLOW_PROTOCOL=file
mkdir "$HOME" "$work/source"
cd "$work/source"
cp -R "$project/Cargo.toml" "$project/Cargo.lock" "$project/README.md" \
    "$project/src" "$project/skills" .
git init -q -b main
git add .
git -c user.name=EOS -c user.email=test@example.invalid commit -qm "Installation fixture"

# Only file:// transport is allowed. Map the actual installation URL to the
# fixture so both the README command and eos update exercise real Cargo.
repo=https://github.com/TypoCreative/CLI-eos.git
git config --file "$GIT_CONFIG_GLOBAL" "url.file://$work/source.insteadOf" "$repo"
cd "$HOME"
cargo install --git "$repo" --branch main --locked --bin eos --root "$HOME/.local"
rm -rf "$CARGO_HOME" "$CARGO_TARGET_DIR"

test "$(command -v eos)" = "$HOME/.local/bin/eos"
eos setup
cmp "$project/skills/eos/SKILL.md" "$HOME/.agents/skills/eos/SKILL.md"
eos doctor
eos help > "$work/help"
grep -q 'setup' "$work/help"
grep -q 'update' "$work/help"

# A new commit should be fetched even if the version number did not change.
printf '\nGit update fixture\n' >> "$work/source/skills/eos/SKILL.md"
git -C "$work/source" -c user.name=EOS -c user.email=test@example.invalid commit -qam "Skill update"
eos update
cmp "$work/source/skills/eos/SKILL.md" "$HOME/.agents/skills/eos/SKILL.md"

# Switch to an offline build, then return to the Git branch.
cp -R "$work/source" "$HOME/local checkout"
printf '\nLocal-only change\n' >> "$HOME/local checkout/skills/eos/SKILL.md"
eos update --path "$HOME/local checkout"
cmp "$HOME/local checkout/skills/eos/SKILL.md" "$HOME/.agents/skills/eos/SKILL.md"
eos update --github
cmp "$work/source/skills/eos/SKILL.md" "$HOME/.agents/skills/eos/SKILL.md"
eos doctor
echo "EOS Git install and update smoke test passed."
