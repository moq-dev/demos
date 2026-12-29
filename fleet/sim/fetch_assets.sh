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
# JSON and external binary buffer separate because that is the author's source
# asset and avoids a conversion step that could change its geometry.
fetch vehicle_cesium_milk_truck.glb \
  https://raw.githubusercontent.com/KhronosGroup/glTF-Sample-Models/d7a3cc8e51d7c573771ae77a57f16b0662a905c6/2.0/CesiumMilkTruck/glTF-Binary/CesiumMilkTruck.glb \
  2e7600185bbcfe771f0a69a82ebc70d214d75380f31d079891548538f8f5aa3a
fetch robot_transport.gltf \
  https://raw.githubusercontent.com/capnm/b8TransportRobot/88be2df0603d9d492d36973b1b3584769349e7ae/gltf/TransportRobot_a-02_tris.gltf \
  928034b4fa2155016fc36bc622f78dd8999f082c2d7ab3bf57137828d4f2bd02
fetch TransportRobot_a-02_tris.bin \
  https://raw.githubusercontent.com/capnm/b8TransportRobot/88be2df0603d9d492d36973b1b3584769349e7ae/gltf/TransportRobot_a-02_tris.bin \
  9ddc4c6020529e72a8c6ca8c06f4bf09a7204962ca3cf5f4ad4417f6e2313e8d
fetch quadcopter_aerometric.glb \
  https://raw.githubusercontent.com/JianghuiHu/aerometric/2dcdd89f62521bdd333bba900a4428842e56aab0/public/models/quadrotor-v3/model.glb \
  7f26120ec5294602da4669595434a9d933eb2426e023de01d1b65da02a7ae422
