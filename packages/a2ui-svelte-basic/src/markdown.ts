import createDOMPurify, { type DOMPurify } from "dompurify";
import MarkdownIt from "markdown-it";

const parser = new MarkdownIt({ html: false, linkify: false });
const purifiers = new WeakMap<Window, DOMPurify>();
const allowedTags = [
  "p",
  "br",
  "strong",
  "em",
  "del",
  "code",
  "pre",
  "blockquote",
  "ul",
  "ol",
  "li",
  "h1",
  "h2",
  "h3",
  "h4",
  "h5",
  "h6",
  "hr",
];

function getPurifier(): DOMPurify {
  if (typeof window === "undefined") {
    throw new Error("Markdown sanitization requires a browser window");
  }
  let purifier = purifiers.get(window);
  if (!purifier) {
    purifier = createDOMPurify(window);
    purifiers.set(window, purifier);
  }
  return purifier;
}

export async function renderSimpleMarkdown(value: string): Promise<string> {
  // markdown-it parses an exact plus as an empty list; a one-character label is literal text.
  const rendered = value === "+" ? value : parser.render(value);
  return getPurifier().sanitize(rendered, {
    ALLOWED_TAGS: allowedTags,
    ALLOWED_ATTR: [],
    ALLOW_ARIA_ATTR: false,
    ALLOW_DATA_ATTR: false,
    RETURN_TRUSTED_TYPE: false,
  });
}
