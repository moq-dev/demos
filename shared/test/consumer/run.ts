import { GlobalRegistrator } from "@happy-dom/global-registrator";

GlobalRegistrator.register({ url: "https://host.example.org/" });
const { exercise } = await import("./browser.ts");
exercise();
