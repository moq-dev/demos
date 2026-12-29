/**
 * The voice demo without its UI: its broadcasts, tickets, and per-call measurements.
 *
 * Importing this registers no element and touches no DOM.
 *
 * @module
 */

export { type AgentRecord, align, CallLog, type Packet, Timeline, type Word } from "./call";
export { agent, caller, SESSION_ID, STATUS, type Ticket } from "./lib";
export {
	type AgentStatus,
	type Outcome,
	type Turn,
	VoiceSession,
	type VoiceSessionProps,
	type VoiceState,
} from "./session";
