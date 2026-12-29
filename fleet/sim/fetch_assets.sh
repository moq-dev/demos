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
  2ac93dd45938187c38971cf513d10b8fbaff73b6a3ca4114e1485fb69390c076 assets/vehicle_delivery_van.glb \
  dcda486a4cf50329e41ab4925bd0274183bd30948b79c5c3172210831ec319d0 assets/warehouse_robot.glb \
  e03db40e6f7b76a999880cd81926f6246fff544e73c693d012ff3faaf6192302 assets/quadcopter_drone.glb \
  | sha256sum --check --status
