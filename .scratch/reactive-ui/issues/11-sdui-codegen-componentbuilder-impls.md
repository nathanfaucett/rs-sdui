# 11: sdui-codegen generates ComponentBuilder impls for catalog components

**What to build:** Update `sdui-codegen` to emit `ComponentBuilder` impls for every catalog component (`ColumnBuilder`, `ButtonBuilder`, `TextBuilder`, etc.) instead of the old `Element`/`ViewScope` output. Generated builders use the new `ComponentBuilder` trait, accept `Signal`/`ReadSignal` for reactive props, and work with the new macro system. Old `sdui` `Element`/`Template` types deprecated and removed.

**Blocked by:** 02-component-builder-trait-and-virtual-tree, 03-component-and-function-macros

**Status:** done

- [x] Codegen reads the catalog documents and generates one builder per component
- [x] The builder mirrors catalog properties: a property takes `impl Into<Dynamic>`, and a `Signal`/`Derived` binds to a typed data path
- [x] `build` produces a `ComponentNode` with the component type, its props, and reactive bindings for signal properties
- [x] `create_state` captures the built node so `update` diffs the live values
- [x] `update` emits `UpdateProps` and `UpdateData` for changed values, and stays quiet when nothing changed
- [x] Every component of the basic, application, application host, and example catalogs is generated
- [x] Breaking change: `sdui` `Element`/`ViewScope`/`Template` were retired in this change and every example migrated
