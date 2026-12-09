#!/usr/bin/env bash
# Fetch the real campus map into assets/map/campus.geojson.
#
# The map data is private (github.com/Opennet-sastra/opennet-map). Without it the
# app builds with assets/map/campus.sample.geojson (campus outline only).
#
# Access, in order:
#   MAP_DEPLOY_KEY  SSH private key with read access (CI)
#   otherwise       your own git/gh credentials over HTTPS
set -euo pipefail
cd "$(dirname "$0")/.."
repo="Opennet-sastra/opennet-map"
dir=".map-data"
rm -rf "$dir"
if [[ -n "${MAP_DEPLOY_KEY:-}" ]]; then
  key="$(mktemp)"
  trap 'rm -f "$key"' EXIT
  printf '%s\n' "$MAP_DEPLOY_KEY" > "$key"
  chmod 600 "$key"
  GIT_SSH_COMMAND="ssh -i $key -o IdentitiesOnly=yes -o StrictHostKeyChecking=accept-new" \
    git clone --quiet --depth 1 "git@github.com:$repo.git" "$dir"
else
  git clone --quiet --depth 1 "https://github.com/$repo.git" "$dir"
fi
cp "$dir/assets/map/campus.geojson" assets/map/campus.geojson
rm -rf "$dir"
echo "campus map: $(wc -c < assets/map/campus.geojson) bytes -> assets/map/campus.geojson"
