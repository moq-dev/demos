from pathlib import Path
from xml.etree import ElementTree

import moq_stage_mujoco


def test_arm_lists_its_tool_centre_last() -> None:
    # Viewers start an IK target at the agent's last part, so it must be the point `ik` solves for.
    model = ElementTree.parse(Path(moq_stage_mujoco.__file__).with_name("bay.xml"))
    arm = model.find(".//body[@name='arm']")
    assert arm is not None
    tool = arm.find(".//body[@name='tool']")
    grip = list(arm.iter("body"))[-1]
    assert tool is not None and grip in list(tool)
    assert grip.get("name") == "grip" and grip.get("pos") == "0 0 -.16"
