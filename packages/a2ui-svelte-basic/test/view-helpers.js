import { flushSync, mount, unmount } from "svelte";
import { document, target } from "./dom.js";

export async function settle() {
  await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
}

export async function mountView(t, view, props) {
  const app = mount(view, { target: target(), props });
  t.after(async () => {
    await unmount(app);
    document.body.replaceChildren();
  });
  await settle();
  return app;
}
