<script>
let { value, setValue, isValid, validationErrors = [], validationResults = [] } = $props();
</script>

<label>
  Name
  <input
    aria-label="Name"
    value={value}
    oninput={(event) => setValue?.(event.currentTarget.value)}
  />
</label>
<output data-valid>{isValid}</output>
<output data-result-count>{validationResults.length}</output>
<ul data-errors>
  {#each validationErrors as error (error)}
    <li>{error}</li>
  {/each}
</ul>
