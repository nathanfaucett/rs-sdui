import { existsSync, readFileSync } from "node:fs";
import { registerHooks } from "node:module";
import { compile } from "svelte/compiler";

registerHooks({
  resolve(specifier, context, nextResolve) {
    if (specifier.endsWith(".js") && context.parentURL?.includes("/src/")) {
      const source = new URL(specifier.replace(/\.js$/, ".ts"), context.parentURL);
      if (existsSync(source)) return { url: source.href, shortCircuit: true };
    }
    if (specifier.endsWith(".svelte")) {
      return {
        url: new URL(specifier, context.parentURL).href,
        shortCircuit: true,
      };
    }
    return nextResolve(specifier, context);
  },
  load(url, context, nextLoad) {
    if (!url.endsWith(".svelte")) return nextLoad(url, context);
    const source = readFileSync(new URL(url), "utf8");
    const compiled = compile(source, {
      filename: new URL(url).pathname,
      generate: "server",
    });
    return { format: "module", source: compiled.js.code, shortCircuit: true };
  },
});
