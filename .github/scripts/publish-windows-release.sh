#!/usr/bin/env bash
set -euo pipefail
shopt -s failglob

fail() { echo "::error::$*" >&2; exit 1; }

[[ $RELEASE_TAG != -* ]] && git check-ref-format "refs/tags/$RELEASE_TAG" || fail "Invalid release tag."
tag_commit=$(git rev-parse --quiet --verify "refs/tags/$RELEASE_TAG^{commit}" || true)
[[ -z $tag_commit || $tag_commit == "$GITHUB_SHA" ]] || fail "The tag belongs to another commit."

# Retain the version, architecture and locale in each filename. GitHub can
# rewrite spaces in asset names, so use predictable names for downloads and retries.
assets=()
for source in release-assets/bundle/nsis/*.exe release-assets/bundle/msi/*.msi; do
  [[ -s $source ]] || fail "Empty installer: $source"
  filename=${source##*/}
  asset="release-assets/${filename// /-}"
  cp "$source" "$asset"
  assets+=("$asset")
done

# Stable releases also carry the setup under a fixed name, so the website can
# link to releases/latest/download/Aventas-Companion-Setup.exe for every version.
if [[ $PRERELEASE != true ]]; then
  setups=(release-assets/bundle/nsis/*-setup.exe)
  (( ${#setups[@]} == 1 )) || fail "Expected one NSIS setup, found ${#setups[@]}."
  cp "${setups[0]}" release-assets/Aventas-Companion-Setup.exe
  assets+=(release-assets/Aventas-Companion-Setup.exe)
fi

# The in-app updater reads latest.json from the newest non-prerelease, so
# publish it whenever the installer carries an updater signature.
shopt -u failglob
shopt -s nullglob
signatures=(release-assets/bundle/nsis/*.exe.sig)
shopt -u nullglob
shopt -s failglob
(( ${#signatures[@]} > 0 )) || echo "::warning::No updater signature; latest.json is not published, so the in-app updater will not see this release." 
if (( ${#signatures[@]} == 1 )); then
  installer=${signatures[0]%.sig}
  installer_name=${installer##*/}
  version=${RELEASE_TAG#v}
  version=${version%-preview}
  jq -n \
    --arg version "$version" \
    --arg notes "Aventas Companion $RELEASE_TAG" \
    --arg date "$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
    --arg signature "$(cat "${signatures[0]}")" \
    --arg url "https://github.com/$GH_REPO/releases/download/$RELEASE_TAG/${installer_name// /-}" \
    '{version: $version, notes: $notes, pub_date: $date,
      platforms: {"windows-x86_64": {signature: $signature, url: $url}}}' > release-assets/latest.json
  assets+=(release-assets/latest.json)
fi

checksum_file="release-assets/SHA256SUMS.txt"
(
  cd release-assets
  basenames=()
  for asset in "${assets[@]}"; do
    basenames+=("${asset#release-assets/}")
  done
  sha256sum -- "${basenames[@]}" > SHA256SUMS.txt
)
[[ -s $checksum_file ]] || fail "Failed to generate $checksum_file"
assets+=("$checksum_file")

if ! release=$(gh release view "$RELEASE_TAG" --json isDraft,targetCommitish,assets,url 2>/dev/null); then
  options=(--title "Aventas Companion $RELEASE_TAG" --target "$GITHUB_SHA" --generate-notes)
  if [[ $PRERELEASE == true ]]; then
    options+=(--prerelease --notes "Unsigned Windows x64 preview. Download the setup .exe to install, or choose the .msi.")
  fi
  gh release create "$RELEASE_TAG" "${assets[@]}" "${options[@]}"
elif [[ $(jq -r '.isDraft' <<< "$release") == true ]]; then
  # Resume a failed upload only for a draft belonging to this build.
  draft_target=$(jq -r '.targetCommitish' <<< "$release")
  [[ $tag_commit == "$GITHUB_SHA" || $draft_target == "$GITHUB_SHA" ]] || fail "The draft belongs to another commit."
  gh release upload "$RELEASE_TAG" "${assets[@]}" --clobber
  gh release edit "$RELEASE_TAG" --draft=false
else
  [[ $tag_commit == "$GITHUB_SHA" ]] || fail "Cannot verify the published release tag."
  for asset in "${assets[@]}"; do
    jq -e --arg name "${asset##*/}" 'any(.assets[]; .name == $name and .size > 0)' <<< "$release" >/dev/null ||
      fail "Published release is missing ${asset##*/}."
  done
  jq -r '.url' <<< "$release"
fi
