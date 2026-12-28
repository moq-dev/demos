// The moq.dev/voice page's demo. Its build emits the worklets to /assets/, so load those rather
// than blob: URLs. An embedding page makes the same choice for itself.
import { assets as publishAssets } from "@moq/publish";
import { assets as watchAssets } from "@moq/watch";

publishAssets("/assets/");
watchAssets("/assets/");

export { default, type VoiceProps } from "./voice-demo";
