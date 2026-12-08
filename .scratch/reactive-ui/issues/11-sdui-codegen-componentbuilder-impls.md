# 11: sdui-codegen generates ComponentBuilder impls for catalog components

**What to build:** Update `sdui-codegen` to emit `ComponentBuilder` impls for every catalog component (`ColumnBuilder`, `ButtonBuilder`, `TextBuilder`, etc.) instead of the old `Element`/`ViewScope` output. Generated builders use the new `ComponentBuilder` trait, accept `Signal`/`ReadSignal` for reactive props, and work with the new macro system. Old `sdui` `Element`/`Template` types deprecated and removed.

**Blocked by:** 02-component-builder-trait-and-virtual-tree, 03-component-and-function-macros

**Status:** ready-for-agent

- [ ] Codegen reads catalog schema, generates `struct XxxBuilder { props... }` implementing `ComponentBuilder`
- [ ] Props struct mirrors catalog properties; `DynamicString`/`DynamicBoolean` → `ReadSignal<String>`/`ReadSignal<bool>` etc.
- [ ] `build` produces `ComponentNode` with `component_type`, props, reactive bindings for signal props
- [ ] `create_state` captures initial values for diffing in `update`
- [ ] `update` compares props, emits `UpdateProps` for changed values
- [ ] Primitive builders (`Text`, `Button`, `Input`, `Column`, `Row`, `List`, `Card`, etc.) all generated
- [ ] Breaking change: `sdui` `Element`/`ViewScope`/`Template` removed; migration guide for existing apps
