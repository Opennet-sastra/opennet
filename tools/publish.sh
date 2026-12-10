#!/usr/bin/env bash
# Publish the private dev repo's `main` to the public repo as ONE commit.
#
#   just publish            # checks, shows what will be pushed, asks before pushing
#   just publish --dry-run  # checks and shows, pushes nothing
#
# Remotes (override with DEV_REMOTE / PUBLIC_REMOTE):
#   origin   = private dev repo, where `main` holds the real history
#   upstream = public repo, whose `master` gets one squashed commit per publish
#
# The public commit has exactly the tree of dev `main`, on top of public
# `master` (a normal fast-forward, never a force push). Its message lists the
# dev commits since the last publish and credits their authors with
# Co-authored-by. When the version in Cargo.toml is new, the public Release
# workflow then builds and publishes it.
#
# Each publish is recorded in the dev repo as an annotated tag
# `published/v<version>` on the dev commit, with the public commit in its message.
set -euo pipefail
cd "$(dirname "$0")/.."

DEV_REMOTE="${DEV_REMOTE:-origin}"
PUBLIC_REMOTE="${PUBLIC_REMOTE:-upstream}"
dry=false
[[ "${1:-}" == "--dry-run" ]] && dry=true

die() { echo "publish: $*" >&2; exit 1; }
slug() { git remote get-url "$1" | sed -E 's#^(https://github.com/|git@github.com:)##; s#\.git$##'; }

# ── 1. A clean `main` that matches the dev repo ─────────────────────────────
[[ "$(git symbolic-ref --short HEAD)" == main ]] || die "switch to main first"
git diff --quiet && git diff --cached --quiet || die "commit or stash your changes first"
git fetch -q "$DEV_REMOTE" --tags
git fetch -q "$PUBLIC_REMOTE"
head=$(git rev-parse HEAD)
[[ "$head" == "$(git rev-parse "$DEV_REMOTE/main")" ]] || die "main differs from $DEV_REMOTE/main: push (or pull) first"

# ── 2. A new version ────────────────────────────────────────────────────────
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
tag="v$version"
if git ls-remote --exit-code --tags "$PUBLIC_REMOTE" "refs/tags/$tag" >/dev/null; then
  die "$tag is already released publicly: bump version in Cargo.toml"
fi

# ── 3. Green CI on this exact commit in the dev repo ────────────────────────
dev_repo=$(slug "$DEV_REMOTE")
ci=$(gh run list -R "$dev_repo" --workflow ci.yml --commit "$head" --json status,conclusion \
       -q '.[0] | "\(.status)/\(.conclusion)"' 2>/dev/null || true)
[[ "$ci" == "completed/success" ]] || die "CI for $(git rev-parse --short HEAD) in $dev_repo is '${ci:-not run}': wait for it to pass"

# ── 4. Public master is where we left it ───────────────────────────────────
last=$(git tag -l 'published/v*' --sort=-v:refname | head -1)
[[ -n "$last" ]] || die "no published/v* tag in the dev repo: cannot tell what is already public"
last_public=$(git tag -l --format='%(contents)' "$last" | sed -n 's/^public: //p' | head -1)
public_head=$(git rev-parse "$PUBLIC_REMOTE/master")
if [[ "$public_head" != "$last_public" ]]; then
  echo "Public master has commits that are not in dev main (merged PRs?):" >&2
  git log --oneline "$last_public..$public_head" >&2 || true
  die "bring them in first:  git cherry-pick $last_public..$PUBLIC_REMOTE/master  (then push, wait for CI)"
fi

# ── 5. Nothing private in the tree ──────────────────────────────────────────
leaks=$(git ls-tree -r --name-only "$head" | grep -E \
  '^assets/map/campus\.geojson$|\.(jks|keystore)$|\.jks\.b64$|(^|/)(CLAUDE|AGENTS)\.md$|^temp/|^\.claude/|client_secret_.*\.json$|^\.map-data/' || true)
[[ -z "$leaks" ]] || die "refusing to publish private files:
$leaks"

# ── 6. Build the squashed commit ────────────────────────────────────────────
base=$(git rev-list -n1 "$last")
changes=$(git log --no-merges --reverse --format='- %s' "$base..$head")
[[ -n "$changes" ]] || die "no new commits since $last"
me=$(git config user.email)
coauthors=$( {
  git log --no-merges --format='%an <%ae>' "$base..$head"
  git log --no-merges --format='%(trailers:key=Co-authored-by,valueonly)' "$base..$head"
} | sed '/^$/d' | grep -v -F "<$me>" | sort -u | sed 's/^/Co-authored-by: /' || true)

msg_file=$(mktemp)
trap 'rm -f "$msg_file"' EXIT
{
  echo "opennet $tag"
  echo
  echo "$changes"
  if [[ -n "$coauthors" ]]; then echo; echo "$coauthors"; fi
} > "$msg_file"

commit=$(git commit-tree "$head^{tree}" -p "$public_head" -F "$msg_file")

echo "──────── public commit (on $(slug "$PUBLIC_REMOTE") master) ────────"
git log -1 --format='%B' "$commit"
echo "files changed since the last publish:"
git diff --stat "$public_head" "$commit" | tail -1
echo "────────────────────────────────────────────────────────────────"

if $dry; then echo "dry run: nothing pushed"; exit 0; fi
read -r -p "Push this to $(slug "$PUBLIC_REMOTE") master and release $tag? [y/N] " ok
[[ "$ok" == y || "$ok" == Y ]] || die "cancelled"

git push "$PUBLIC_REMOTE" "$commit:refs/heads/master"
git tag -a "published/$tag" -m "public: $commit" "$head"
git push -q "$DEV_REMOTE" "published/$tag"
echo "published $tag as $(git rev-parse --short "$commit"). Release: https://github.com/$(slug "$PUBLIC_REMOTE")/actions"
