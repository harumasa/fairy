#!/bin/sh
# Publishes the version in Cargo.toml, once its tag v<version> is pushed and
# the Build workflow has put the Windows and Linux files in a draft release.
# Builds and signs the Mac app here, signs the others with Fairy's release
# key, writes stable.json (the file installed copies read), and publishes.
#
#   scripts/release.sh --dry-run   everything but the upload, from files in dist/release
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$root"
repo=harumasa/fairy
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
tag="v$version"
dist="$root/dist/release"
dry=${1:-}
mkdir -p "$dist"

if [ "$dry" != --dry-run ]; then
  [ -z "$(git status --porcelain)" ] || { echo "Commit your changes first." >&2; exit 1; }
  [ "$(git rev-parse "$tag^{commit}")" = "$(git rev-parse HEAD)" ] || { echo "$tag is not this commit." >&2; exit 1; }
  [ "$(gh release view "$tag" --repo "$repo" --json isDraft --jq .isDraft)" = true ] || { echo "$tag is already published." >&2; exit 1; }
  rm -rf "$dist"
  gh release download "$tag" --repo "$repo" --dir "$dist"
fi

# Built in a shared folder with this account's paths taken out: otherwise the
# published app would hold the Mac's user name in thousands of file names.
build=/Users/Shared/fairy-build
[ -d "$build/.git" ] || git clone -q "$root" "$build"
git -C "$build" fetch -q "$root" HEAD
git -C "$build" checkout -q --detach FETCH_HEAD
map="-ffile-prefix-map=$HOME=/build"
app=$(RUSTFLAGS="--remap-path-prefix=$HOME=/build" CFLAGS="$map" CXXFLAGS="$map" \
  OBJCFLAGS="$map" OBJCXXFLAGS="$map" FAIRY_RELEASE=1 "$build/scripts/build-fairy.sh")
if grep -rqF "$HOME" "$app"; then echo "The app still holds $HOME." >&2; exit 1; fi
mac="$dist/fairy-$version-macos-arm64.zip"
rm -f "$mac"
ditto -c -k --keepParent "$app" "$mac"
cp .github/release/install-linux.sh "$dist/"

for label in linux-x64 linux-arm64; do
  scripts/sign-artifact.sh "$dist/fairy-$version-$label"
done
for label in windows-x64 windows-arm64; do
  scripts/sign-artifact.sh "$dist/fairy-$version-$label.exe" "$dist/fairy-$version-$label.com"
done

python3 -I - "$dist" "$version" "$repo" <<'PY'
import datetime, hashlib, json, pathlib, sys
dist, version, repo = pathlib.Path(sys.argv[1]), sys.argv[2], sys.argv[3]
targets = {}
def add(target, name):
    data = (dist / name).read_bytes()
    targets[target] = {
        "url": f"/{repo}/releases/download/v{version}/{name}",
        "sha256": hashlib.sha256(data).hexdigest(),
        "size": len(data),
    }
add("macos-arm64", f"fairy-{version}-macos-arm64.zip")
for label in ("linux-x64", "linux-arm64"):
    add(label, f"fairy-{version}-{label}")
    add(f"{label}-sig", f"fairy-{version}-{label}.sig")
for label in ("windows-x64", "windows-arm64"):
    add(label, f"fairy-{version}-{label}.exe")
    add(f"{label}-sig", f"fairy-{version}-{label}.exe.sig")
    add(f"{label}-cli", f"fairy-{version}-{label}.com")
    add(f"{label}-cli-sig", f"fairy-{version}-{label}.com.sig")
    add(f"{label}-setup", f"fairy-setup-{version}-{label}.exe")
now = datetime.datetime.now(datetime.timezone.utc)
(dist / "stable.json").write_text(json.dumps({
    "schema": 1, "app": "fairy", "artifact": "desktop", "channel": "stable",
    "sequence": int(now.timestamp()), "published_at": now.strftime("%Y-%m-%dT%H:%M:%SZ"),
    "release": {"version": version, "rollout_percent": 100, "revoked_versions": [],
                "distributions": [{"kind": "direct"}], "targets": targets},
}, indent=2) + "\n")
PY
(cd "$dist" && find . -type f ! -name SHA256SUMS | sed 's|^\./||' | LC_ALL=C sort | xargs shasum -a 256 > SHA256SUMS)

if [ "$dry" = --dry-run ]; then
  echo "$dist"
  exit 0
fi
gh release upload "$tag" "$dist"/* --repo "$repo" --clobber
gh release edit "$tag" --repo "$repo" --draft=false --latest
