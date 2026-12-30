export interface ControlHintState {
	active: boolean;
	confirmed: boolean;
	estopped: boolean;
	status: "pending" | "available" | "unavailable";
	wheel: boolean;
	occupied: boolean;
	touch?: boolean;
}

/** Describe the control state without confusing a dead status track for a pending lease. */
export function controlHint(state: ControlHintState): string {
	if (state.estopped) return "Clear stop to resume";
	if (state.status === "unavailable") {
		if (state.active) return "Vehicle status lost · Control unconfirmed";
		return state.touch ? "Control unavailable" : "Control unavailable · Esc to leave";
	}
	if (state.occupied) return "This truck accepts one driver at a time";
	if (state.active && !state.confirmed) return "Requesting control…";
	if (state.status === "pending") return "Waiting for vehicle status";
	if (state.wheel) return "Wheel · Brake before shifting · Esc to release";
	if (state.touch) {
		return state.active
			? "Hold Left/Right to steer · Hold Gas, Brake, or Rev · Tap Release control to stop"
			: "Tap Take control to drive";
	}
	return "W forward · S reverse · A/D steer · Hold Space to brake · Esc to release";
}

/** Describe who is driving from the worker's confirmed membership. */
export function drivingLabel(self: boolean, others: number): string {
	if (self && others) return `Anarchy · You + ${others} other${others === 1 ? "" : "s"}`;
	if (self) return "You're driving";
	if (others === 1) return "Another player driving";
	if (others > 1) return `Anarchy · ${others} drivers`;
	return "Autonomous";
}
