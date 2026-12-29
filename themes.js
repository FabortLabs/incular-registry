// Edits the theme: every page's live examples follow, and the file for the
// app is written below.

const byId = (id) => document.getElementById(id);
const [editor, colors, radius, contrast, sheet] = ["editor", "colors", "radius", "contrast", "sheet"].map(byId);
const RADIUS = 8;
// What shows most of the theme in little space.
const EXAMPLES = ["button", "card", "input", "badge", "alert", "tabs", "switch", "checkbox", "progress", "select", "table", "slider"];

/** The accents to start from, for light and dark: the colour, and text on it. */
const PRESETS = {
  Zinc: undefined,
  Blue: { light: ["1d4ed8", "ffffff"], dark: ["60a5fa", "09090b"] },
  Violet: { light: ["6d28d9", "ffffff"], dark: ["a78bfa", "09090b"] },
  Rose: { light: ["be123c", "ffffff"], dark: ["fb7185", "09090b"] },
  Orange: { light: ["c2410c", "ffffff"], dark: ["fb923c", "09090b"] },
  Green: { light: ["15803d", "ffffff"], dark: ["4ade80", "09090b"] },
};

const json = async (path) => {
  const response = await fetch(path);
  if (!response.ok) {
    throw new Error(`${path}: ${response.status}`);
  }
  return response.json();
};
const [defaults, item] = await Promise.all([json("theme.json"), json("v1/items/theme.json")]);
const source = item.files[0].content;

/** The value of a token in a theme, changed or not. */
const value = (mode, token) =>
  registryTheme.read()[mode]?.[token] ?? defaults[mode][defaults.tokens.indexOf(token)];

function change(mode, tokens) {
  const own = { ...registryTheme.read()[mode], ...tokens };
  for (const [index, token] of defaults.tokens.entries()) {
    if (own[token] === defaults[mode][index]) {
      delete own[token];
    }
  }
  registryTheme.write({ [mode]: own });
}

/** The relative luminance of a colour, as WCAG defines it. */
function luminance(hex) {
  const [red, green, blue] = [0, 2, 4].map((at) => {
    const channel = parseInt(hex.slice(at, at + 2), 16) / 255;
    return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
}

function ratio(one, other) {
  const [dark, light] = [luminance(one), luminance(other)].sort((a, b) => a - b);
  return (light + 0.05) / (dark + 0.05);
}

/** `theme.rs` with the colours and corners that were chosen. */
function written() {
  let text = source;
  for (const mode of ["light", "dark"]) {
    const start = text.indexOf(`fn ${mode}() -> Self`);
    const end = text.indexOf("\n    }\n", start);
    let body = text.slice(start, end);
    for (const token of defaults.tokens) {
      const hex = value(mode, token).match(/../g).join("_");
      body = body.replace(new RegExp(`(\\b${token}: hex\\(0x)[0-9a-f_]+`), `$1${hex}`);
    }
    body = body.replace(/(radius: )[\d.]+/, `$1${Number(radius.value).toFixed(1)}`);
    text = text.slice(0, start) + body + text.slice(end);
  }
  return text;
}

const inputs = new Map();
for (const token of defaults.tokens) {
  const label = document.createElement("label");
  const input = document.createElement("input");
  input.type = "color";
  input.addEventListener("input", () => change(registryTheme.mode(), { [token]: input.value.slice(1) }));
  label.append(input, ` ${token.replaceAll("_", " ")}`);
  colors.append(label);
  inputs.set(token, input);
}

const presets = editor.querySelector(".presets");
for (const [name, preset] of Object.entries(PRESETS)) {
  const button = document.createElement("button");
  button.type = "button";
  button.textContent = name;
  button.style.setProperty("--swatch", `#${preset?.light[0] ?? "18181b"}`);
  button.addEventListener("click", () => {
    const theme = (mode) =>
      preset && { primary: preset[mode][0], primary_foreground: preset[mode][1], ring: preset[mode][0] };
    registryTheme.write({ light: theme("light"), dark: theme("dark") });
  });
  presets.append(button);
}

radius.addEventListener("input", () => {
  registryTheme.write({ radius: Number(radius.value) });
});
for (const button of editor.querySelectorAll("[data-edit]")) {
  button.addEventListener("click", () => registryTheme.write({ mode: button.dataset.edit }));
}
editor.querySelector("form").addEventListener("reset", (event) => {
  event.preventDefault();
  registryTheme.write({ light: undefined, dark: undefined, radius: undefined });
});

function show() {
  const mode = registryTheme.mode();
  for (const button of editor.querySelectorAll("[data-edit]")) {
    button.setAttribute("aria-pressed", button.dataset.edit === mode);
  }
  for (const [token, input] of inputs) {
    input.value = `#${value(mode, token)}`;
  }
  radius.value = registryTheme.read().radius ?? RADIUS;
  radius.nextElementSibling.textContent = radius.value;
  // Body text needs 4.5 to 1.
  const weak = defaults.tokens
    .filter((token) => token.endsWith("foreground"))
    .map((token) => {
      const surface = token === "foreground" ? "background" : token.replace("_foreground", "");
      return [surface, token, ratio(value(mode, surface), value(mode, token))];
    })
    .filter(([, , contrast]) => contrast < 4.5);
  contrast.textContent =
    weak.length === 0
      ? "All text has enough contrast."
      : `Hard to read: ${weak.map(([surface, , found]) => `text on ${surface.replaceAll("_", " ")} (${found.toFixed(1)} to 1, needs 4.5)`).join(", ")}.`;
  contrast.classList.toggle("weak", weak.length > 0);
  byId("theme-source").textContent = written();
}

editor.hidden = false;
registryTheme.watch(show);
show();
if (sheet) {
  sheet.src = `live.html?show=${EXAMPLES.join("+")}`;
}
