/** Bare ?obs is an opt-in too. */
export function isObs(url: URL): boolean {
	const value = url.searchParams.get("obs")?.trim().toLowerCase();
	return value !== undefined && value !== "0" && value !== "false";
}
