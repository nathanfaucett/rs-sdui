<script lang="ts">
    import type { ResolveA2uiProps } from "@a2ui/web_core";
    import { A2uiNode } from "@sdui/a2ui-svelte";
    import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
    import BasicButton, { type ButtonVariant } from "./BasicButton.svelte";
    import type { z } from "zod";
    import type { buttonSchema } from "./button.js";
    import {
        commonAttributes,
        type SharedViewProps,
    } from "../accessibility.js";
    import { viewNode } from "../component-node.js";
    import { weightClasses } from "../layout.js";

    type ValidationProps = Pick<
        ResolveA2uiProps<Record<string, never>>,
        "isValid" | "validationErrors" | "validationResults"
    >;
    type Props = ResolveViewProperties<z.output<typeof buttonSchema>> &
        SharedViewProps &
        ValidationProps;

    let {
        child,
        variant = "default",
        action,
        weight,
        accessibility,
        isValid,
        validationErrors = [],
    }: Props = $props();

    const uid = $props.id();
    const errorId = `${uid}-errors`;

    let buttonVariant = $derived<ButtonVariant>(
        variant === "primary"
            ? "default"
            : variant === "borderless"
              ? "ghost"
              : ("default" satisfies ButtonVariant),
    );
    let hasErrors = $derived(isValid === false && validationErrors.length > 0);
</script>

<div
    data-a2ui-button
    class={["min-w-0", weight !== undefined && weightClasses]}
    style:--a2ui-weight={weight}
    {...commonAttributes(accessibility)}
>
    <BasicButton
        type="button"
        variant={buttonVariant}
        disabled={isValid === false}
        aria-label={accessibility?.label}
        aria-description={accessibility?.description}
        aria-invalid={isValid === false ? "true" : undefined}
        aria-errormessage={hasErrors ? errorId : undefined}
        aria-describedby={hasErrors ? errorId : undefined}
        onclick={() => action()}
        data-a2ui-variant={variant}
    >
        <A2uiNode node={viewNode(child)} />
    </BasicButton>
    {#if hasErrors}
        <ul id={errorId} data-a2ui-button-errors role="alert" class="sr-only">
            {#each validationErrors as error}
                <li>{error}</li>
            {/each}
        </ul>
    {/if}
</div>
