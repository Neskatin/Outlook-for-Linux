#!/usr/bin/env bash
set -euo pipefail

repo_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
source_icon="${repo_dir}/design/icon.svg"
output_dir="${repo_dir}/src-tauri/icons"

if ! command -v magick >/dev/null 2>&1; then
  echo "ImageMagick is required (install it with: sudo dnf install ImageMagick)." >&2
  exit 1
fi

if [[ ! -f "${source_icon}" ]]; then
  echo "Source icon not found: ${source_icon}" >&2
  exit 1
fi

mkdir -p "${output_dir}"
temp_dir="$(mktemp -d)"
trap 'rm -rf "${temp_dir}"' EXIT

generate_icon() {
  local size="$1"
  local filename="$2"

  magick \
    -background none \
    "${source_icon}" \
    -resize "${size}x${size}!" \
    -depth 8 \
    "PNG32:${temp_dir}/${filename}"
}

generate_icon 32 "32x32.png"
generate_icon 128 "128x128.png"
generate_icon 256 "128x128@2x.png"
generate_icon 512 "icon.png"

for icon in "${temp_dir}"/*.png; do
  mv "${icon}" "${output_dir}/"
done

echo "Generated icons in ${output_dir}"
