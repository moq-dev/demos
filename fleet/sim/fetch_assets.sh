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
python3 tools/gen_assets.py assets
printf '%s  %s\n' \
  af12ea2ba4ab8e27957558d2edcd4b40bec82f0852050bad6d55e930585bd263 assets/vehicle_delivery_van.glb \
  f906e631c49fcb101ba39a58364817418cb658fce27521813725116d32027181 assets/warehouse_robot.glb \
  b970f1c76e5752e623666cb3ebd6b9d8f87a9ee36c320e316d66cfaf29860e88 assets/quadcopter_drone.glb \
  | sha256sum --check --status
