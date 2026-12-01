import assert from "node:assert/strict";
import { test } from "node:test";
import { PayloadValidator } from "@a2ui/web_core/validation";

function validate(id, component = "Text", protocolVersion = "1.0") {
  const validator = new PayloadValidator({
    id: "test:components",
    protocolVersion,
    components: new Map(),
    functions: new Map(),
  });
  return () => validator.validateComponent({ id, component, text: "value" });
}

test("accepts generated period-separated component IDs", () => {
  for (const id of ["root.0", "root.1.child", "root.12.0.template", "root._child.42", "root.δ.0"]) {
    assert.doesNotThrow(validate(id), id);
  }
});

test("rejects whitespace, empty segments, and malformed component IDs", () => {
  for (const id of [
    "root 0",
    "root. 0",
    "root.0 ",
    "root.0\n",
    "root..0",
    ".root.0",
    "root.0.",
    "root.bad-id",
    "root.0a",
    "root.0/child",
    "root.１２",
  ]) {
    assert.throws(
      validate(id),
      (error) => {
        assert.equal(error.path, "/id", id);
        assert.equal(error.message, `Component id '${id}' must be a valid UAX #31 identifier`, id);
        return true;
      },
      id
    );
  }
});

test("retains protocol gating and separate component-name validation", () => {
  assert.doesNotThrow(validate("root..bad id", "Text", "0.9"));
  assert.throws(validate("root..bad id", "Text", "1.0"), /Component id/);
  assert.throws(
    validate("root.0", "bad-component"),
    /Component type 'bad-component' must be a valid UAX #31 identifier/
  );
});
