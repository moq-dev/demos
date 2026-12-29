import "./element.ts";

const fleet = document.querySelector("moq-fleet");
const params = new URLSearchParams(location.search);
if (fleet) fleet.url = params.get("url") ?? import.meta.env.VITE_RELAY_URL ?? "http://127.0.0.1:4453";
