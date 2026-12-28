import "./element.tsx";

// `?url=` a voice relay project; without one the stage says the demo isn't set up.
const params = new URLSearchParams(location.search);
const voice = document.querySelector("moq-voice");
for (const name of ["url", "site-key", "token-url"]) {
	const value = params.get(name);
	if (value !== null) voice?.setAttribute(name, value);
}
