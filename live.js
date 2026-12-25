// Runs the examples named in `?show=`, alone or in a frame of another page.

const alone = parent === window;
const tell = (state) => {
  if (!alone) {
    parent.postMessage({ registry: state }, location.origin);
  }
};

if (!alone) {
  // Until someone uses the example, the page around it keeps the keyboard and
  // scrolls when the pointer happens to be here.
  let used = false;
  for (const kind of ["pointerdown", "keydown"]) {
    addEventListener(kind, () => (used = true), { capture: true });
  }
  addEventListener("blur", () => (used = false));
  const wheel = (event) => used || event.stopImmediatePropagation();
  addEventListener("wheel", wheel, { capture: true, passive: true });
  const { focus } = HTMLElement.prototype;
  HTMLCanvasElement.prototype.focus = function (options) {
    if (used) {
      focus.call(this, options);
    }
  };
}

addEventListener("flutter-first-frame", () => tell("ready"));
// An example that crashes while it starts is an error of the page, too.
for (const kind of ["error", "unhandledrejection"]) {
  addEventListener(kind, () => tell("failed"));
}
try {
  const { default: load, start, set_theme } = await import("./demo/demo.js");
  await load();
  const names = new URLSearchParams(location.search).get("show") ?? "";
  start(names, registryTheme.text(), -60 * new Date().getTimezoneOffset(), !alone);
  registryTheme.watch(() => set_theme(registryTheme.text()));
} catch (error) {
  console.error(error);
  tell("failed");
  if (alone) {
    document.body.textContent = "This example cannot run here: it takes WebGPU or WebGL 2.";
  }
}
