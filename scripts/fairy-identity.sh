#!/bin/sh
# Prints the certificate Fairy is signed with, and makes it the first time.
# macOS ties a permission to the signature: with one certificate for every
# build, Microphone and Device Control stay allowed after an update. An ad hoc
# signature is new each time, and Settings then shows a switch that does nothing.
#
# The key lives in a keychain of its own, whose password is in the login
# keychain, so signing never asks for anything.
set -eu

name="Fairy Local Signing"
keychain="$HOME/Library/Keychains/fairy-signing.keychain-db"
item=app.fairy.signing

if [ ! -f "$keychain" ]; then
  work=$(mktemp -d)
  # Half a keychain would never be finished, so a failure takes it along.
  trap 'rm -rf "$work"; [ -f "$work.done" ] || security delete-keychain "$keychain"; rm -f "$work.done"' EXIT
  password=$(/usr/bin/openssl rand -hex 24)
  cat > "$work/request" <<EOF
[req]
distinguished_name = name
x509_extensions = usage
prompt = no
[name]
CN = $name
[usage]
basicConstraints = critical, CA:false
keyUsage = critical, digitalSignature
extendedKeyUsage = critical, codeSigning
EOF
  /usr/bin/openssl req -x509 -newkey rsa:2048 -nodes -days 7300 -config "$work/request" \
    -keyout "$work/key" -out "$work/certificate" 2>/dev/null
  /usr/bin/openssl pkcs12 -export -inkey "$work/key" -in "$work/certificate" -name "$name" \
    -passout "pass:$password" -out "$work/both"

  # `create-keychain` also adds it to the list every app searches.
  searched=$(security list-keychains -d user | sed 's/^ *//' | tr '\n' ' ')
  security create-keychain -p "$password" "$keychain"
  eval "security list-keychains -d user -s $searched"
  security set-keychain-settings "$keychain"
  security import "$work/both" -f pkcs12 -k "$keychain" -P "$password" -T /usr/bin/codesign >/dev/null
  security set-key-partition-list -S apple-tool:,apple: -s -k "$password" "$keychain" >/dev/null
  security add-generic-password -U -a "$USER" -s "$item" -w "$password"
  touch "$work.done"
fi

security unlock-keychain -p "$(security find-generic-password -s "$item" -w)" "$keychain"
security find-certificate -c "$name" -Z "$keychain" | sed -n 's/^SHA-1 hash: //p'
