#!/usr/bin/env bash
# Unprivileged install/uninstall check (ticket 0145).
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
temporary=$(mktemp -d)
trap 'rm -rf "$temporary"' EXIT

cargo build --release --manifest-path "$root/Cargo.toml" -p machinista-app

prefix="$temporary/prefix"
home="$temporary/home"
mkdir -p "$home"
export HOME="$home"
export XDG_CONFIG_HOME="$home/.config"

"$root/install.sh" --prefix "$prefix" --no-udev --user-unit >/dev/null

for path in \
  "$prefix/bin/machinista" \
  "$prefix/share/applications/machinista.desktop" \
  "$prefix/share/doc/machinista/README.md" \
  "$prefix/share/doc/machinista/LICENSE" \
  "$prefix/share/doc/machinista/THIRD_PARTY_NOTICES.md" \
  "$home/.config/systemd/user/machinista.service"; do
  [ -f "$path" ] || {
    echo "missing $path" >&2
    exit 1
  }
done

"$prefix/bin/machinista" --version >/dev/null
grep -q "ExecStart=$prefix/bin/machinista run" \
  "$home/.config/systemd/user/machinista.service"
if systemctl --user is-enabled machinista.service >/dev/null 2>&1; then
  echo "the user unit must not be enabled" >&2
  exit 1
fi

# Idempotent second install.
"$root/install.sh" --prefix "$prefix" --no-udev --user-unit >/dev/null

"$root/install.sh" --prefix "$prefix" --no-udev --user-unit --uninstall >/dev/null
[ ! -e "$prefix/bin/machinista" ] || {
  echo "uninstall left the binary" >&2
  exit 1
}
[ ! -e "$home/.config/systemd/user/machinista.service" ] || {
  echo "uninstall left the user unit" >&2
  exit 1
}

# A non-writable prefix fails with the sudo hint.
if "$root/install.sh" --prefix /proc/machinista --no-udev >/dev/null 2>&1; then
  echo "a non-writable prefix must fail" >&2
  exit 1
fi

echo "install check: ok"
