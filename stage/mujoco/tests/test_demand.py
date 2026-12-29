from moq_stage_mujoco.demand import DemandParking


def test_state_and_camera_demand_wake_and_park() -> None:
    demand = DemandParking()
    assert demand.parked
    demand.set_watched("stage/bay/cam/wrist.hang", True)
    assert demand.demand and demand.wake_generation == 1
    demand.set_watched("stage/bay/cam/wrist.hang", False)
    assert demand.parked
