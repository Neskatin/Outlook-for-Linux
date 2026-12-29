#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

bundle_dir="target/release/bundle/rpm"

if ! command -v cargo-tauri >/dev/null 2>&1; then
  cargo install tauri-cli --version "^2" --locked
fi

# Tauri does not remove bundles created under a previous product name. Without
# clearing them, find can select and install an obsolete RPM.
mkdir -p "${bundle_dir}"
find "${bundle_dir}" -maxdepth 1 -type f -name '*.rpm' -delete

cargo tauri build --bundles rpm

mapfile -d '' rpm_paths < <(
  find "${bundle_dir}" -maxdepth 1 -type f -name '*.rpm' -print0
)

if (( ${#rpm_paths[@]} != 1 )); then
  echo "Expected one newly built RPM, found ${#rpm_paths[@]}." >&2
  exit 1
fi

rpm_path="${rpm_paths[0]}"
package_nevra="$(rpm -qp --queryformat '%{NEVRA}' "${rpm_path}")"

# dnf reinstall only replaces an identical version and otherwise does nothing.
# dnf install skips an identical version but handles upgrades and downgrades.
if rpm -q "${package_nevra}" >/dev/null 2>&1; then
  sudo dnf reinstall -y "${rpm_path}"
else
  sudo dnf install -y "${rpm_path}"
fi
