#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p assets
fetch() {
  local output="$1" url="$2" expected="$3" tmp
  tmp=$(mktemp "assets/.${output}.XXXXXX")
  trap 'rm -f "$tmp"' RETURN
  curl --fail --location --silent --show-error --retry 3 "$url" -o "$tmp"
  printf '%s  %s\n' "$expected" "$tmp" | sha256sum --check --status
  mv "$tmp" "assets/$output"
  trap - RETURN
}
fetch vehicle_cesium_milk_truck.glb \
  https://raw.githubusercontent.com/KhronosGroup/glTF-Sample-Models/d7a3cc8e51d7c573771ae77a57f16b0662a905c6/2.0/CesiumMilkTruck/glTF-Binary/CesiumMilkTruck.glb \
  2e7600185bbcfe771f0a69a82ebc70d214d75380f31d079891548538f8f5aa3a
fetch vehicle_toy_car.glb \
  https://raw.githubusercontent.com/KhronosGroup/glTF-Sample-Models/d7a3cc8e51d7c573771ae77a57f16b0662a905c6/2.0/ToyCar/glTF-Binary/ToyCar.glb \
  9631414db26edc9a4e6dcca7bdedac03c3aa6ba7926b35c6a6125e7d235a5605
python3 tools/gen_assets.py assets
