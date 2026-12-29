"""Native workcell with task-space arm controls and differential drive."""

from __future__ import annotations

from math import acos, atan2, cos, dist, hypot, pi, sin
from pathlib import Path

from .control import Lease
from .geometry import Transform, Vec3, camera_quat_zup_to_yup, clamp, quat_zup_to_yup, zup_to_yup

HZ = 30
HOME: Vec3 = (0, -0.265, 1.12)
RADIUS = 1.85


def ik(point: Vec3, grip: float) -> tuple[float, ...]:
    # Two 0.5 m links, pivot at (-.58,0,1.04), tool centre .16 below wrist.
    x, y, z = point
    r, h = hypot(x + 0.58, y), z + 0.16 - 1.04
    yaw = atan2(y, x + 0.58)
    elbow = -acos(2 * (r * r + h * h) - 1)
    shoulder = atan2(h, r) - elbow / 2
    # Keep jaws vertical and aligned with the parcel. Full grip includes 4 mm preload.
    return yaw, shoulder, elbow, -shoulder - elbow, 0.0, -yaw, 0.038 * grip, 0.038 * grip


def routine(t: float) -> tuple[Vec3, float]:
    # Alternate the pickup end every transfer. Dwell for closure and release.
    start = -0.265 if int(t // 6) % 2 == 0 else 0.265
    phase = t % 6
    for end, duration, y0, y1, z0, z1, grip in (
        (1.2, 1.2, start, start, 1.12, 0.834, 0),
        (1.8, 0.6, start, start, 0.834, 0.834, 1),
        (3.0, 1.2, start, start, 0.834, 1.12, 1),
        (4.3, 1.3, start, -start, 1.12, 1.12, 1),
        (5.3, 1.0, -start, -start, 1.12, 0.834, 1),
        (5.6, 0.3, -start, -start, 0.834, 0.834, 0),
        (6.0, 0.4, -start, -start, 0.834, 1.12, 0),
    ):
        if phase < end:
            u = (1 + cos(pi * (end - phase) / duration)) / 2
            return (0, y0 + (y1 - y0) * u, z0 + (z1 - z0) * u), float(grip)
    raise AssertionError("invalid cycle")


class Simulation:
    def __init__(self) -> None:
        import mujoco  # type: ignore[import-not-found]

        self.mujoco = mujoco
        self.model = mujoco.MjModel.from_xml_path(str(Path(__file__).with_name("bay.xml")))
        self.data = mujoco.MjData(self.model)
        self.ticks = 0
        self.respawn("arm")
        self.respawn("rover")
        mujoco.mj_forward(self.model, self.data)

    def respawn(self, agent: str) -> None:
        d = self.data
        if agent == "arm":
            self.point = HOME
            self.grip = 0.0
            d.qpos[:8] = d.ctrl[:] = ik(HOME, 0)
            d.qvel[:8] = 0
            self._restart()
        else:
            # Last seven scalar joints are the rover's planar base and four wheels.
            d.qpos[-7:] = (0, -RADIUS, 0, 0, 0, 0, 0)
            d.qvel[-7:] = 0
            self.speed = self.spin = 0.0

    def _restart(self) -> None:
        """Begin the routine again with its props back on their pads."""
        d = self.data
        self.phase = 0.0
        self.displaced = False
        for name in ("parcel", "spare"):
            joint = int(self.model.body(name).jntadr[0])
            offset = self.model.jnt_qposadr[joint]
            d.qpos[offset : offset + 7] = self.model.qpos0[offset : offset + 7]
            velocity = self.model.jnt_dofadr[joint]
            d.qvel[velocity : velocity + 6] = 0

    def _drive(self, lease: Lease, dt: float) -> None:
        x, y, yaw = self.data.qpos[-7:-4]
        if lease.owner:
            if not lease.motion:
                self.speed = self.spin = 0.0
                self.data.qvel[-7:] = 0
                return
            speed, spin = lease.motion.linear, lease.motion.angular * 2
        else:
            # Tangent plus radial error steers back to the lane after handback.
            direction = atan2(y, x) + pi / 2 + atan2(hypot(x, y) - RADIUS, 0.5)
            error = (direction - yaw + pi) % (2 * pi) - pi
            speed = 0.8 * max(0.0, cos(error))
            spin = clamp(3 * error + speed / RADIUS, -2, 2)
        self.speed += clamp(speed - self.speed, -2 * dt, 2 * dt)
        self.spin += clamp(spin - self.spin, -5 * dt, 5 * dt)
        vx, vy = self.speed * cos(yaw), self.speed * sin(yaw)
        if not 1.51 <= hypot(x + vx * dt, y + vy * dt) <= 2.8:
            self.speed = vx = vy = 0.0
        left, right = ((self.speed + s * 0.254 * self.spin) / 0.125 for s in (-1, 1))
        self.data.qvel[-7:] = (vx, vy, self.spin, left, right, left, right)

    def step(self, leases: dict[str, Lease]) -> None:
        # Absolute deadlines give 17,16,17 substeps, exactly 500 per simulated second.
        self.ticks += 1
        dt = self.model.opt.timestep
        arm = leases["arm"]
        while self.data.time + dt / 2 < self.ticks / HZ:
            if self.displaced and not arm.owner and self.point == HOME and self.grip == 0:
                self._restart()
            if arm.owner:
                self.displaced = True
                goal, grip = self.point, self.grip
                if arm.motion and arm.motion.target:
                    goal, grip = arm.motion.target, arm.motion.gripper
            elif self.displaced:
                # A pilot may have moved the props. Clear the bench before resetting them.
                goal, grip = HOME, 0.0
            else:
                goal, grip = routine(self.phase)
                self.phase += dt
            fraction = min(1.0, dt * 0.75 / max(1e-10, dist(self.point, goal)))
            x, y, z = (v + (w - v) * fraction for v, w in zip(self.point, goal, strict=True))
            self.point = x, y, z
            self.grip += clamp(grip - self.grip, -dt * 6, dt * 6)
            self.data.ctrl[:] = ik(self.point, self.grip)
            self._drive(leases["rover"], dt)
            self.mujoco.mj_step(self.model, self.data)
        self.mujoco.mj_forward(self.model, self.data)

    def body_transform(self, name: str) -> Transform:
        body = self.data.body(name)
        w, x, y, z = map(float, body.xquat)
        return Transform(zup_to_yup(body.xpos), quat_zup_to_yup((x, y, z, w)))

    def camera_transform(self, name: str) -> Transform:
        import numpy as np  # type: ignore[import-not-found]

        camera = self.data.camera(name)
        q = np.empty(4)
        self.mujoco.mju_mat2Quat(q, camera.xmat)
        return Transform(zup_to_yup(camera.xpos), camera_quat_zup_to_yup((q[1], q[2], q[3], q[0])))
