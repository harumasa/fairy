#!/bin/sh
# sign-artifact.sh <file>...: writes <file>.sig, Fairy's release key signing
# the file's SHA-256 (src/updater/signature.rs), and checks it.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
umask 077
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
"$root/scripts/fairy-release-key.sh" > "$work/key"
for file in "$@"; do
  sha=${FAIRY_SHA256:-$(shasum -a 256 "$file" | cut -c1-64)}
  printf 'app.fairy.artifact.v1\n%s\n' "$sha" > "$work/message"
  openssl pkeyutl -sign -rawin -inkey "$work/key" -in "$work/message" -out "$file.sig"
  openssl pkeyutl -verify -rawin -pubin -inkey "$root/packaging/fairy-release.pub" \
    -in "$work/message" -sigfile "$file.sig" >/dev/null
done
