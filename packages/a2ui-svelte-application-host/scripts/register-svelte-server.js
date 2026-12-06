import { existsSync, readFileSync } from "node:fs";
import { registerHooks, stripTypeScriptTypes } from "node:module";
import { compile, compileModule } from "svelte/compiler";

registerHooks({
  resolve(specifier, context, nextResolve) {
    if (specifier.endsWith(".js") && context.parentURL?.includes("/src/")) {
      const source = new URL(
        specifier.replace(/\.js$/, ".ts"),
        context.parentURL,
      );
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
    const isComponent = url.endsWith(".svelte");
    const isRuneModule =
      url.endsWith(".svelte.js") || url.endsWith(".svelte.ts");
    if (!isComponent && !isRuneModule) return nextLoad(url, context);

    const source = readFileSync(new URL(url), "utf8");
    const filename = new URL(url).pathname;
    const compiled = isComponent
      ? compile(source, { filename, generate: "server" })
      : compileModule(url.endsWith(".svelte.ts") ? stripTypeScriptTypes(source) : source, {
          filename,
          generate: "server",
        });
    return { format: "module", source: compiled.js.code, shortCircuit: true };
  },
});
