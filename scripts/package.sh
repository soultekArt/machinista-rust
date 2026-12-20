#!/usr/bin/env bash
# Build x86_64 deb/rpm/AppImage artifacts (ticket 0160).
#   ./scripts/package.sh --check            # validate recipes + report builder tool availability
#   ./scripts/package.sh                    # build all three into target/packages/
#   ./scripts/package.sh --only deb|rpm|appimage
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
readonly root
packages="$root/target/packages"
only=""
check=0

usage() {
  cat <<'USAGE'
Usage: ./scripts/package.sh [--check] [--only deb|rpm|appimage]

  --check  validate recipes and report builder tools (exit 0 when recipes are valid)
  --only   build only one artifact type
USAGE
}

fail() {
  echo "error: $*" >&2
  exit 1
}

while [ $# -gt 0 ]; do
  case "$1" in
  --check)
    check=1
    shift
    ;;
  --only)
    [ $# -ge 2 ] || fail "--only needs deb, rpm or appimage"
    only=$2
    shift 2
    ;;
  --only=*)
    only=${1#--only=}
    shift
    ;;
  -h | --help)
    usage
    exit 0
    ;;
  *) fail "unknown option: $1 (use --help)" ;;
  esac
done

case "$only" in
"" | deb | rpm | appimage) ;;
*) fail "--only expects deb, rpm or appimage, got $only" ;;
esac

# Recipe files are part of the contract even on a host without the builders.
for path in \
  "$root/crates/machinista-app/Cargo.toml" \
  "$root/packaging/machinista.desktop" \
  "$root/packaging/udev/71-machinista-mk2.rules" \
  "$root/packaging/udev/71-machinista-mk3.rules" \
  "$root/packaging/appimage/AppRun" \
  "$root/packaging/appimage/machinista.desktop" \
  "$root/README.md" \
  "$root/LICENSE" \
  "$root/THIRD_PARTY_NOTICES.md"; do
  [ -f "$path" ] || fail "missing packaging input: ${path#"$root"/}"
done
grep -q '^\[package.metadata.deb\]' "$root/crates/machinista-app/Cargo.toml" ||
  fail "Cargo.toml has no [package.metadata.deb] recipe"
grep -q '^\[package.metadata.generate-rpm\]' "$root/crates/machinista-app/Cargo.toml" ||
  fail "Cargo.toml has no [package.metadata.generate-rpm] recipe"
[ -x "$root/packaging/appimage/AppRun" ] || fail "packaging/appimage/AppRun is not executable"

has_tool() { command -v "$1" >/dev/null 2>&1; }
appimagetool_bin=${APPIMAGETOOL:-}
if [ -z "$appimagetool_bin" ]; then
  if has_tool appimagetool; then
    appimagetool_bin=$(command -v appimagetool)
  elif [ -x "$root/.tools/appimagetool" ]; then
    appimagetool_bin="$root/.tools/appimagetool"
  fi
fi

missing_notes=()
has_tool cargo-deb || missing_notes+=("deb: cargo install cargo-deb --locked")
has_tool cargo-generate-rpm || missing_notes+=("rpm: cargo install cargo-generate-rpm --locked")
[ -n "$appimagetool_bin" ] || missing_notes+=("appimage: install appimagetool (set APPIMAGETOOL or put it on PATH)")

if [ "$check" -eq 1 ]; then
  echo "packaging recipes: ok"
  for note in "${missing_notes[@]}"; do
    echo "skip builder missing: $note"
  done
  exit 0
fi

need() { # tool label install
  if ! has_tool "$1" && [ "${2:-}" != "appimagetool" ]; then
    fail "missing $1; install with: $3"
  fi
}

want() { # kind
  [ -z "$only" ] || [ "$only" = "$1" ]
}

mkdir -p "$packages"
if want deb || want rpm || want appimage; then
  echo "building release binary"
  cargo build --release --manifest-path "$root/Cargo.toml" -p machinista-app
fi

if want deb; then
  need cargo-deb deb "cargo install cargo-deb --locked"
  (cd "$root" && cargo deb -p machinista-app --no-build --output "$packages/")
  echo "built deb in $packages"
fi

if want rpm; then
  need cargo-generate-rpm rpm "cargo install cargo-generate-rpm --locked"
  (cd "$root" && cargo generate-rpm -p crates/machinista-app --output "$packages/")
  echo "built rpm in $packages"
fi

if want appimage; then
  [ -n "$appimagetool_bin" ] || fail "missing appimagetool; install appimagetool or set APPIMAGETOOL"
  version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' "$root/crates/machinista-app/Cargo.toml" | head -n 1)
  [ -n "$version" ] || version=0.1.0
  appdir="$root/target/appimage/Machinista.AppDir"
  rm -rf "$appdir"
  mkdir -p "$appdir/usr/bin" "$appdir/usr/lib/udev/rules.d" \
    "$appdir/usr/share/applications" "$appdir/usr/share/doc/machinista" \
    "$appdir/usr/share/icons/hicolor/512x512/apps"
  install -m 0755 "$root/packaging/appimage/AppRun" "$appdir/AppRun"
  install -m 0644 "$root/packaging/appimage/machinista.desktop" "$appdir/machinista.desktop"
  install -m 0644 "$root/SPEC/assets/icons/icon-512.png" "$appdir/machinista.png"
  install -m 0755 "$root/target/release/machinista" "$appdir/usr/bin/machinista"
  install -m 0644 "$root/packaging/udev/71-machinista-mk2.rules" \
    "$appdir/usr/lib/udev/rules.d/71-machinista-mk2.rules"
  install -m 0644 "$root/packaging/udev/71-machinista-mk3.rules" \
    "$appdir/usr/lib/udev/rules.d/71-machinista-mk3.rules"
  install -m 0644 "$root/packaging/machinista.desktop" \
    "$appdir/usr/share/applications/machinista.desktop"
  install -m 0644 "$root/SPEC/assets/icons/icon-512.png" \
    "$appdir/usr/share/icons/hicolor/512x512/apps/machinista.png"
  for doc in README.md LICENSE THIRD_PARTY_NOTICES.md; do
    install -m 0644 "$root/$doc" "$appdir/usr/share/doc/machinista/$doc"
  done
  (cd "$root" && ARCH=x86_64 "$appimagetool_bin" --no-appstream "$appdir" \
    "$packages/machinista-${version}-x86_64.AppImage")
  echo "built AppImage in $packages"
fi
