// The theme of the site and of the live examples in it, kept in the browser.
// It runs before the page is drawn, so that no other theme flashes.
"use strict";

globalThis.registryTheme = (() => {
  const KEY = "registry-theme";
  const system = matchMedia("(prefers-color-scheme: dark)");

  /** `{ mode, light, dark, radius }`, all optional; colours by token. */
  function read() {
    try {
      return JSON.parse(localStorage.getItem(KEY)) ?? {};
    } catch {
      return {};
    }
  }

  function write(change) {
    try {
      localStorage.setItem(KEY, JSON.stringify({ ...read(), ...change }));
    } catch {
      // Without storage the choice lasts as long as the page.
    }
    apply();
    dispatchEvent(new Event("registry-theme"));
  }

  function mode() {
    return read().mode ?? (system.matches ? "dark" : "light");
  }

  function apply() {
    document.documentElement.dataset.theme = mode();
  }

  /** The theme as the live examples take it: `dark primary=ff8800 radius=4`. */
  function text() {
    const theme = read();
    const colors = Object.entries(theme[mode()] ?? {}).map(([name, value]) => `${name}=${value}`);
    const radius = theme.radius === undefined ? [] : [`radius=${theme.radius}`];
    return [mode(), ...colors, ...radius].join(" ");
  }

  /** Calls `changed` when this page, another one or the system changes it. */
  function watch(changed) {
    addEventListener("registry-theme", changed);
    addEventListener("storage", (event) => {
      if (event.key === KEY || event.key === null) {
        apply();
        changed();
      }
    });
    system.addEventListener("change", () => {
      apply();
      changed();
    });
  }

  apply();
  return { read, write, mode, text, watch };
})();
