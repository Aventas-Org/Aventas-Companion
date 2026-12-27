#!/usr/bin/env bash
# Prints one version's part of CHANGELOG.md: changelog-part.sh 0.2.0
set -euo pipefail
part="$(awk -v v="$1" '/^## /{on=($2==v);next} on&&NF' "$(dirname "$0")/../CHANGELOG.md")"
[ -n "$part" ] || { echo "CHANGELOG.md has nothing for $1" >&2; exit 1; }
printf '%s\n' "$part"
