#!/bin/sh
# Prints the private key that signs Fairy's Windows and Linux releases, and
# makes it the first time. An installed Fairy only takes updates signed with
# it (src/updater/signature.rs), so whoever has it can update everyone, and
# without it nobody can. It lives in the login keychain and nowhere else: keep
# a copy of what this prints in a password manager, never in the repository.
set -eu
item=app.fairy.release
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
if ! security find-generic-password -s "$item" >/dev/null 2>&1; then
  if [ -f "$root/packaging/fairy-release.pub" ]; then
    echo "This keychain has no Fairy release key. Add the copy you kept as \"$item\"; a new one would lock out every installed Fairy." >&2
    exit 1
  fi
  key=$(openssl genpkey -algorithm ed25519 | openssl base64 -A)
  security add-generic-password -a "$USER" -s "$item" -w "$key"
  printf '%s' "$key" | openssl base64 -d -A | openssl pkey -pubout > "$root/packaging/fairy-release.pub"
fi
security find-generic-password -s "$item" -w | openssl base64 -d -A
