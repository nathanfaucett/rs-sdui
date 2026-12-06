<script module>
    export const mounts = [];
</script>

<script>
    import { onMount } from "svelte";
    import { A2uiNode } from "@sdui/a2ui-svelte";

    let { child, children = [], sections = [] } = $props();

    onMount(() => {
        mounts.push(mounts.length + 1);
    });
</script>

<div data-stack>
    {#if child}
        <A2uiNode node={child} />
    {/if}
    {#each children as childNode (childNode.id)}
        <A2uiNode node={childNode} />
    {/each}
    {#each sections as section (section.child.id)}
        <section>
            <h3>{section.title}</h3>
            <A2uiNode node={section.child} />
        </section>
    {/each}
</div>
