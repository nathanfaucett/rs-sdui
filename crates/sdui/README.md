# sdui

A2UI v1.0 function contract for Rust hosts: catalog parsing, offline
`FunctionCall` validation, and the renderer-to-agent message processor.

- `src/function/catalog.rs`: `Catalog`, `CatalogSet`, `FunctionDefinition`,
  and offline JSON-Schema validation of one function call.
- `src/function/agent.rs`: typed agent-function handlers and result checking.
- `src/function/renderer.rs`: `CallRendererFunction`, `CallAgentFunction`, and
  `AgentFunctionResponse` correlation with pending futures.
- `src/function/processor.rs`: `RendererMessageProcessor`, which dispatches one
  incoming renderer-to-agent message against the registered catalogs.
- `tests/function/test_catalog.json`: one test catalog used by the tests.

The static component runtime and the authoring macros are retired. New code
uses `reactive-ui` and the macros in `reactive-ui-macro`; read
`docs/reactive-ui-migration.md` for the migration. `sdui-todo` and
`a2ui-a2a` are migrated.

## Features

The crate has no optional features.
