#!/usr/bin/env bash
# Install the Machinista binary, udev rules, desktop entry and optional user unit.
#
#   sudo ./install.sh                         # /usr/local, udev rules
#   ./install.sh --prefix ~/.local --no-udev  # user prefix, no privileged files
#   ./install.sh --prefix ~/.local --user-unit
#   sudo ./install.sh --uninstall
#
# The user unit is installed only with --user-unit and is never enabled or started.
set -euo pipefail

prefix=/usr/local
udev=1
user_unit=0
uninstall=0
build=0

usage() {
  cat <<'EOF'
Usage: ./install.sh [options]

  --prefix DIR   install under DIR (default: /usr/local)
  --no-udev      do not install the udev rules
  --user-unit    install the systemd user unit (not enabled)
  --uninstall    remove the files this script installs
  --build        run `cargo build --release` first
  -h, --help     show this help
EOF
}

fail() {
  echo "error: $*" >&2
  exit 1
}

while [ $# -gt 0 ]; do
  case "$1" in
  --prefix)
    [ $# -ge 2 ] || fail "--prefix needs a directory"
    prefix=$2
    shift 2
    ;;
  --prefix=*)
    prefix=${1#--prefix=}
    shift
    ;;
  --no-udev)
    udev=0
    shift
    ;;
  --user-unit)
    user_unit=1
    shift
    ;;
  --uninstall)
    uninstall=1
    shift
    ;;
  --build)
    build=1
    shift
    ;;
  -h | --help)
    usage
    exit 0
    ;;
  *)
    fail "unknown option: $1 (use --help)"
    ;;
  esac
done

root=$(cd "$(dirname "$0")" && pwd)
bin="$prefix/bin/machinista"
desktop="$prefix/share/applications/machinista.desktop"
docdir="$prefix/share/doc/machinista"
udev_dir=/etc/udev/rules.d
user_dir=${XDG_CONFIG_HOME:-${HOME:-/tmp}/.config}/systemd/user
unit="$user_dir/machinista.service"

uninstall_files() {
  rm -f "$bin" "$desktop" "$docdir/README.md" "$docdir/LICENSE" \
    "$docdir/THIRD_PARTY_NOTICES.md"
  rmdir "$docdir" 2>/dev/null || true
  if [ "$user_unit" -eq 1 ]; then
    rm -f "$unit"
    echo "removed $unit (run: systemctl --user daemon-reload)"
  fi
  if [ "$udev" -eq 1 ]; then
    if [ "$(id -u)" -eq 0 ]; then
      rm -f "$udev_dir/71-machinista-mk2.rules" "$udev_dir/71-machinista-mk3.rules"
      udevadm control --reload-rules 2>/dev/null || true
      udevadm trigger 2>/dev/null || true
    else
      echo "the udev rules need root; remove them with:" >&2
      echo "  sudo rm -f $udev_dir/71-machinista-mk2.rules $udev_dir/71-machinista-mk3.rules" >&2
      echo "  sudo udevadm control --reload-rules && sudo udevadm trigger" >&2
    fi
  fi
}

if [ "$uninstall" -eq 1 ]; then
  uninstall_files
  echo "machinista removed from $prefix"
  exit 0
fi

if [ "$build" -eq 1 ]; then
  cargo build --release --manifest-path "$root/Cargo.toml" -p machinista-app
fi
if [ ! -f "$root/target/release/machinista" ]; then
  fail "target/release/machinista is missing; run ./install.sh --build or cargo build --release"
fi

if ! mkdir -p "$prefix/bin" 2>/dev/null || [ ! -w "$prefix/bin" ]; then
  echo "error: $prefix/bin is not writable" >&2
  echo "  rerun with: sudo $0 --prefix $prefix" >&2
  echo "  or choose a user prefix: $0 --prefix \"\$HOME/.local\"" >&2
  exit 1
fi

install -m 0755 "$root/target/release/machinista" "$bin"
mkdir -p "$prefix/share/applications" "$docdir"
install -m 0644 "$root/packaging/machinista.desktop" "$desktop"
install -m 0644 "$root/README.md" "$docdir/README.md"
install -m 0644 "$root/LICENSE" "$docdir/LICENSE"
install -m 0644 "$root/THIRD_PARTY_NOTICES.md" "$docdir/THIRD_PARTY_NOTICES.md"
echo "installed $bin"
echo "installed $desktop"
echo "installed $docdir"

if [ "$udev" -eq 1 ]; then
  if [ "$(id -u)" -eq 0 ] && [ -d "$udev_dir" ]; then
    install -m 0644 "$root/packaging/udev/71-machinista-mk2.rules" "$udev_dir/"
    install -m 0644 "$root/packaging/udev/71-machinista-mk3.rules" "$udev_dir/"
    udevadm control --reload-rules
    udevadm trigger
    echo "installed the udev rules in $udev_dir"
  else
    echo "the udev rules need root; install them with:" >&2
    echo "  sudo install -m 0644 $root/packaging/udev/71-machinista-mk2.rules $root/packaging/udev/71-machinista-mk3.rules $udev_dir/" >&2
    echo "  sudo udevadm control --reload-rules && sudo udevadm trigger" >&2
  fi
fi

if [ "$user_unit" -eq 1 ]; then
  mkdir -p "$user_dir"
  sed "s|@BINDIR@|$prefix/bin|g" "$root/packaging/systemd/machinista.service" >"$unit"
  chmod 0644 "$unit"
  echo "installed $unit (not enabled)"
  echo "enable it with: systemctl --user daemon-reload && systemctl --user enable --now machinista.service"
fi
