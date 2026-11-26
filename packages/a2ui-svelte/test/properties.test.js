import assert from "node:assert/strict";
import { test } from "node:test";
import { ResolvedBinding, WritableBinding } from "@a2ui/web_core";
import { toViewProps } from "../dist/runtime-properties.js";

test("converts resolved bindings and nested properties without mutating node props", () => {
  const writes = [];
  const readOnly = new ResolvedBinding("Read only");
  const writable = new WritableBinding(2, (value) => writes.push(value), "/count");
  const action = () => undefined;
  const input = {
    label: readOnly,
    count: writable,
    nested: { values: [new ResolvedBinding("one"), { value: new ResolvedBinding(true) }] },
    action,
  };

  const output = toViewProps(input);
  assert.equal(output.label, "Read only");
  assert.equal(output.count, 2);
  assert.equal(output.setLabel, undefined);
  assert.equal(typeof output.setCount, "function");
  assert.deepEqual(output.nested, { values: ["one", { value: true }] });
  assert.equal(output.action, action);
  assert.equal(input.label, readOnly);
  assert.equal(input.count, writable);

  output.setCount(3);
  assert.deepEqual(writes, [3]);
  assert.equal(output.setValues, undefined);
});
