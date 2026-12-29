import "./element.ts";

const element = document.querySelector("moq-stage");
if (element && import.meta.env.VITE_RELAY_URL) element.url = import.meta.env.VITE_RELAY_URL;
