<script lang="ts">
	import type { Attachment } from "svelte/attachments";
	import { Tally } from "../ts-bindings/index";

	let shown = $state(true);

	/** Rust builds the tally inside the section, and takes it down when the section goes. */
	const tally: Attachment<HTMLElement> = (root) => {
		const mounted = Tally.mount(root);
		return () => Tally.unmount(mounted);
	};
</script>

<h1>Rydshift SvelteKit Playground</h1>
<p>A Svelte component that hands its element to Rust, which builds and drives what is in it.</p>

<button onclick={() => (shown = !shown)}>{shown ? "Hide the tally" : "Show the tally"}</button>

{#if shown}
	<section aria-label="Tally" {@attach tally}></section>
{/if}
