#!/usr/bin/env bash
# Replaces data/ with files from a Choros data export.
#
#   scripts/update-data.sh          download the pinned release again and check it
#   scripts/update-data.sh <tag>    pin another release, such as v1.20261228.3
#
# data/choros-data.sha256 is the pin: the archive name and its SHA-256.
set -euo pipefail

files=(manifest.json countries.json currencies.json subdivisions.json holidays.json timezones.json groups.json locales.json geo.json historic.json preferences.json travel.json phone.json address.json names.json conformance.json)
releases=https://github.com/tabularium-orbis/choros/releases/download

cd "$(dirname "$0")/.."
pin=$PWD/data/choros-data.sha256
pinned_tag=$(sed -n 's/^[0-9a-f]\{64\}  choros-data-\(v[0-9.]*\)\.tar\.gz$/\1/p' "$pin" 2>/dev/null || true)
tag=${1:-$pinned_tag}
if [[ ! $tag =~ ^v1\.[0-9]{8}\.[0-9]+$ ]]; then
	echo "usage: $0 <tag>, such as v1.20261228.3" >&2
	exit 2
fi

name=choros-data-$tag
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

curl -fsSL --retry 3 -o "$tmp/$name.tar.gz" "$releases/$tag/$name.tar.gz"
if [[ $tag == "$pinned_tag" ]]; then
	cp "$pin" "$tmp/pin"
else
	curl -fsSL --retry 3 -o "$tmp/pin" "$releases/$tag/$name.tar.gz.sha256"
fi
grep -qxE "[0-9a-f]{64}  $name\.tar\.gz" "$tmp/pin"
(cd "$tmp" && sha256sum --check --strict pin)

tar -xzf "$tmp/$name.tar.gz" -C "$tmp"
mkdir -p data LICENSES
for file in "${files[@]}"; do
	cp "$tmp/$name/$file" "data/$file"
done
cp "$tmp/$name/docs/data-licenses.md" data/data-licenses.md
cp "$tmp/$name"/LICENSES/*.txt LICENSES/
cp "$tmp/pin" "$pin"
