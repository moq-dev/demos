/** Host theme declarations in demo CSS. References and comments are harmless. */
export function findShadowedTokens(css: string): string[] {
	const rules = css.replace(/\/\*[\s\S]*?\*\//g, "");
	return [...rules.matchAll(/(?:^|[{;\s])(--(?:color|font)-[\w-]+)\s*:/g)].map((match) => match[1]);
}
