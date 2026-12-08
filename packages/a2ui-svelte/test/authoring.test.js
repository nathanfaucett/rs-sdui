import assert from "node:assert/strict";
import { test } from "node:test";
import {
  Action,
  Checkable,
  CheckRule,
  Child,
  ChildList,
  DataBinding,
  DynamicBoolean,
  DynamicNumber,
  DynamicString,
  DynamicStringList,
  DynamicValue,
  FunctionCall,
} from "@sdui/a2ui-core/authoring";

test("wire helpers validate binding, call, dynamic, child, action, and check forms", () => {
  assert.deepEqual(DataBinding.parse({ "@path": "/value" }), {
    "@path": "/value",
  });
  assert.deepEqual(DataBinding.parse({ path: "/value" }), { path: "/value" });
  assert.throws(() => DataBinding.parse({}));
  assert.throws(() => DataBinding.parse({ "@path": "/value", path: "/other" }));

  assert.deepEqual(
    FunctionCall.parse({ "@call": "required", args: { value: 1 } }),
    {
      "@call": "required",
      args: { value: 1 },
    },
  );
  assert.deepEqual(FunctionCall.parse({ call: "required" }), {
    call: "required",
  });
  assert.throws(() => FunctionCall.parse({}));

  assert.equal(DynamicString.parse("text"), "text");
  assert.equal(DynamicNumber.parse(4), 4);
  assert.equal(DynamicBoolean.parse(false), false);
  assert.deepEqual(DynamicStringList.parse(["a", "b"]), ["a", "b"]);
  assert.deepEqual(DynamicValue.parse([1, { nested: true }]), [
    1,
    { nested: true },
  ]);
  assert.throws(() => DynamicString.parse(4));
  assert.throws(() => DynamicNumber.parse("4"));

  assert.equal(Child.parse("child"), "child");
  assert.deepEqual(ChildList.parse(["one", "two"]), ["one", "two"]);
  assert.deepEqual(ChildList.parse({ componentId: "item", path: "/items" }), {
    componentId: "item",
    path: "/items",
  });
  assert.throws(() => ChildList.parse({ componentId: "item" }));

  assert.deepEqual(Action.parse({ functionCall: { "@call": "save" } }), {
    functionCall: { "@call": "save" },
  });
  assert.deepEqual(
    Action.parse({
      event: { name: "save", context: { value: { "@path": "/value" } } },
    }),
    { event: { name: "save", context: { value: { "@path": "/value" } } } },
  );
  assert.throws(() => Action.parse({}));

  assert.deepEqual(CheckRule.parse({ condition: { "@call": "required" } }), {
    condition: { "@call": "required" },
  });
  assert.throws(() => CheckRule.parse({ message: "Missing condition" }));
  assert.deepEqual(
    Checkable.parse({ "@checks": [{ condition: { path: "/valid" } }] }),
    {
      "@checks": [{ condition: { path: "/valid" } }],
    },
  );
});
