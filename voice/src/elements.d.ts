// Provides TypeScript support for any web components that add themselves to HTMLElementTagNameMap.
declare module "solid-js" {
	namespace JSX {
		type ElementProps<T> = {
			[K in keyof T]: Props<T[K]> & HTMLAttributes<T[K]>;
		};
		type Props<T> = {
			[K in keyof T as `prop:${string & K}`]?: T[K];
		};
		interface IntrinsicElements extends ElementProps<HTMLElementTagNameMap> {}
	}
}

export {};
