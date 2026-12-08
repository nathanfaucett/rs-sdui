import assert from "node:assert/strict";
import { test } from "node:test";
import { ResolvedBinding, WritableBinding } from "@a2ui/web_core";
import { toViewProps } from "@sdui/a2ui-core/runtime-properties";

test("converts resolved bindings and nested properties without mutating node props", () => {
  const writes = [];
  const readOnly = new ResolvedBinding("Read only");
  const writable = new WritableBinding(
    2,
    (value) => writes.push(value),
    "/count",
  );
  const action = () => undefined;
  const input = {
    label: readOnly,
    count: writable,
    nested: {
      values: [
        new ResolvedBinding("one"),
        { value: new ResolvedBinding(true) },
      ],
    },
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

test("converts nested writable bindings and preserves action and validation values", () => {
  const writes = [];
  const readOnly = new ResolvedBinding("Read only");
  const writable = new WritableBinding(
    "Initial",
    (value) => writes.push(value),
    "/nested/value",
  );
  const action = () => Promise.resolve();
  const validationResults = [
    { valid: false, message: "Required", severity: "error" },
  ];
  const input = {
    label: readOnly,
    nested: { value: writable },
    action,
    isValid: false,
    validationResults,
  };

  const output = toViewProps(input);
  assert.equal(output.label, "Read only");
  assert.equal(Object.hasOwn(output, "setLabel"), false);
  assert.equal(output.nested.value, "Initial");
  assert.equal(typeof output.nested.setValue, "function");
  assert.equal(output.action, action);
  assert.equal(output.isValid, false);
  assert.deepEqual(output.validationResults, validationResults);

  output.nested.setValue("Updated");
  assert.deepEqual(writes, ["Updated"]);
  assert.equal(Object.hasOwn(input.nested, "setValue"), false);
});
