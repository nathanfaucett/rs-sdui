import assert from "node:assert/strict";
import { test } from "node:test";
import { peekValue } from "@a2ui/web_core";
import { basicCatalog } from "../dist/index.js";

function invoke(name, args, context = {}) {
  return basicCatalog.invoker(name, args, context);
}

const cases = [
  ["required", { value: "" }, { valid: false, message: "This field is required." }],
  [
    "regex",
    { value: "123", pattern: "^[a-z]+$" },
    { valid: false, message: "Value does not match required pattern." },
  ],
  ["length", { value: "abc", max: 2 }, { valid: false, message: "Maximum length is 2." }],
  ["numeric", { value: 3, min: 5 }, { valid: false, message: "Minimum value is 5." }],
  [
    "email",
    { value: "invalid" },
    {
      valid: false,
      code: "INVALID_EMAIL",
      severity: "error",
      message: "Please enter a valid email address (e.g. user@example.com).",
    },
  ],
  ["formatString", { value: "Hello world" }, "Hello world"],
  ["formatNumber", { value: 1234.56, decimals: 2, grouping: true }, "1,234.56"],
  ["formatCurrency", { value: 1234.56, currency: "USD", decimals: 2 }, "$1,234.56"],
  [
    "formatDate",
    { value: "2025-03-09T07:05:00", format: "EEEE MMMM d yyyy" },
    "Sunday March 9 2025",
  ],
  ["pluralize", { value: 2, one: "apple", other: "apples" }, "apples"],
  ["and", { values: [true, false] }, false],
  ["or", { values: [false, true] }, true],
  ["not", { value: false }, true],
];

for (const [name, args, expected] of cases) {
  test(`${name} executes through the published Basic runtime`, async () => {
    const result = await invoke(name, args);
    assert.deepEqual(name === "formatString" ? peekValue(result) : result, expected);
  });
}

test("openUrl keeps official activation, scheme, and tab-nabbing protections", () => {
  assert.throws(
    () => invoke("openUrl", { url: "https://example.com" }, { isPassiveEvaluation: true }),
    /requires user activation/
  );
  for (const url of ["javascript:alert(1)", "data:text/html,hello", "file:///etc/passwd"]) {
    assert.throws(
      () => invoke("openUrl", { url }, { isUserActivated: true }),
      /Unsupported URL scheme/
    );
  }

  const originalOpen = window.open;
  const opened = [];
  window.open = (url, target, features) => {
    opened.push({ url, target, features });
    return null;
  };
  try {
    invoke("openUrl", { url: "https://example.com" }, { isUserActivated: true });
    assert.deepEqual(opened, [
      {
        url: "https://example.com/",
        target: "_blank",
        features: "noopener,noreferrer",
      },
    ]);
  } finally {
    window.open = originalOpen;
  }
});
