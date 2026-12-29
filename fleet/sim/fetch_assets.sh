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

# Every URL is pinned to an immutable upstream commit. The robot keeps its glTF
# JSON and external binary buffer remain separate for the transport robot source
# asset. The AMR model is a compact MIT glTF authored for the factory demo.
fetch vehicle_cesium_milk_truck.glb \
  https://raw.githubusercontent.com/KhronosGroup/glTF-Sample-Models/d7a3cc8e51d7c573771ae77a57f16b0662a905c6/2.0/CesiumMilkTruck/glTF-Binary/CesiumMilkTruck.glb \
  2e7600185bbcfe771f0a69a82ebc70d214d75380f31d079891548538f8f5aa3a
fetch robot_amr.glb \
  https://raw.githubusercontent.com/MetaSonGi/automotive-factory-twin-world/7377c6ddd11e7ea4c2f4b143d813111f03ff7b4f/amr.glb \
  0bf5c1698aca2321afa800e0d071eb7a14b616f8a2ed8c8229a43e96396ecf4a
fetch quadcopter_aerometric.glb \
  https://raw.githubusercontent.com/JianghuiHu/aerometric/2dcdd89f62521bdd333bba900a4428842e56aab0/public/models/quadrotor-v3/model.glb \
  7f26120ec5294602da4669595434a9d933eb2426e023de01d1b65da02a7ae422
