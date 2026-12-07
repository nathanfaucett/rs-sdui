<script module lang="ts">
    export type ButtonVariant =
        "default" | "outline" | "secondary" | "ghost" | "destructive" | "link";
    export type ButtonSize =
        | "default"
        | "xs"
        | "sm"
        | "lg"
        | "icon"
        | "icon-xs"
        | "icon-sm"
        | "icon-lg";
</script>

<script lang="ts">
    import { Button } from "@ui-sdk/svelte/button";
    import type { ButtonActionDetails } from "@ui-sdk/svelte/button";

    let {
        children: content,
        variant = "default",
        size = "default",
        disabled = false,
        type = "button" as "button" | "submit" | "reset",
        onclick,
        ...rest
    } = $props();

    const handleClick = (event: MouseEvent, details: ButtonActionDetails) =>
        onclick?.(event, details);
</script>

<Button
    data-slot="button"
    {variant}
    {size}
    {type}
    {disabled}
    onclick={handleClick}
    {...rest}
>
    {@render content?.()}
</Button>
