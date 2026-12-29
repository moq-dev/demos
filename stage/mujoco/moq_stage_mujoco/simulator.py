"""Optional MuJoCo physics and software camera adapter.

Importing this module never imports MuJoCo. A deployment that has the native
wheel installed can construct :class:`MujocoSimulation`, while offline tests
continue to use :class:`StageRuntime`'s deterministic kinematic fallback.
"""

from __future__ import annotations

import math
from pathlib import Path
from typing import Any

from .geometry import Transform, quat_zup_to_yup, yup_to_zup, zup_to_yup

DEFAULT_MODEL = """<mujoco model="moq-stage-mujoco">
  <compiler angle="radian" coordinate="local"/>
  <option timestep="0.002" gravity="0 0 -9.81"/>
  <worldbody>
    <geom name="floor" type="plane" size="8 8 .1"/>
    <body name="arm" pos="0 0 0.8"><joint name="arm_hinge" type="hinge" axis="0 0 1"/>
      <geom type="capsule" fromto="0 0 0 0 0 1" size=".12"/>
      <body name="arm_tool" pos="0 0 1"><joint name="arm_tool_hinge" type="hinge" axis="0 1 0"/>
        <geom type="sphere" size=".16"/>
      </body>
    </body>
    <body name="rover" pos="-2 2 .12"><freejoint name="rover_free"/><geom type="box" size=".35 .45 .12"/>
      <camera name="rover_front" pos="0 -.45 .25" quat="1 0 0 0"/>
    </body>
  </worldbody>
</mujoco>"""


class MujocoSimulation:
    """Run model substeps at MuJoCo's native timestep and expose Stage poses."""

    def __init__(self, model: str | Path | None = None, *, target_hz: float = 30.0) -> None:
        try:
            import mujoco  # type: ignore[import-not-found]
        except ImportError as error:
            raise RuntimeError("MuJoCo is not installed, use the offline fallback or install stage/mujoco") from error
        self.mujoco = mujoco
        source = (
            Path(model).read_text()
            if model is not None and Path(model).exists()
            else (str(model) if model else DEFAULT_MODEL)
        )
        self.model = mujoco.MjModel.from_xml_string(source)
        self.data = mujoco.MjData(self.model)
        self.target_hz = float(target_hz)
        self._accumulator = 0.0
        self._renderer: Any = None

    def step(self, elapsed: float) -> None:
        self._accumulator += max(0.0, elapsed)
        period = 1.0 / self.target_hz
        while self._accumulator >= period:
            substeps = max(1, math.ceil(period / float(self.model.opt.timestep)))
            for _ in range(substeps):
                self.mujoco.mj_step(self.model, self.data)
            self._accumulator -= period

    def body_transform(self, body: str) -> Transform:
        index = self.mujoco.mj_name2id(self.model, self.mujoco.mjtObj.mjOBJ_BODY, body)
        if index < 0:
            raise KeyError(body)
        pos = tuple(float(value) for value in self.data.xpos[index])
        matrix = self.data.xmat[index].reshape(3, 3)
        quat = [0.0, 0.0, 0.0, 1.0]
        self.mujoco.mju_mat2Quat(quat, matrix)
        return Transform(zup_to_yup(pos), quat_zup_to_yup((quat[1], quat[2], quat[3], quat[0])))

    def set_ik_target(self, target_yup: tuple[float, float, float]) -> None:
        # The fallback uses a direct body target. Full deployments can replace
        # this method with a Jacobian IK controller without changing the wire.
        body = self.mujoco.mj_name2id(self.model, self.mujoco.mjtObj.mjOBJ_BODY, "arm_tool")
        if body >= 0:
            self.data.mocap_pos[0] = yup_to_zup(target_yup) if self.model.nmocap else self.data.mocap_pos[0]

    def render(self, camera: str = "rover_front", width: int = 320, height: int = 240) -> bytes:
        """Render an RGB frame for the optional software H.264 pipeline."""

        if self._renderer is None:
            self._renderer = self.mujoco.Renderer(self.model, height=height, width=width)
        self._renderer.update_scene(self.data, camera=camera)
        return bytes(self._renderer.render())
