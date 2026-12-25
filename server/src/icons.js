// Shows the icons of one library: draws them, finds them by name and says how
// to add them. The page has everything else.
"use strict";

const PAGE = 240;
const SVG = "http://www.w3.org/2000/svg";
const view = document.getElementById("icons");
const search = document.getElementById("search");
const status = document.getElementById("status");
const more = document.getElementById("more");
const chosen = document.getElementById("chosen");
const root = `../v1/icons/${view.dataset.library}/`;

let library = { icons: [], aliases: {}, pieces: [] };
let matches = [];
let shown = 0;
// Tells what an earlier search still loads from what this one does.
let searchId = 0;
let nextId = 0;
const pieces = new Map();

async function json(path) {
  const response = await fetch(root + path);
  if (!response.ok) {
    throw new Error(`${path}: ${response.status}`);
  }
  return response.json();
}

function piece(number) {
  if (!pieces.has(number)) {
    pieces.set(number, json(`${number}.json`));
  }
  return pieces.get(number);
}

/** The piece with the icon: the last that starts at or before it. */
function pieceOf(name) {
  let [low, high] = [0, library.pieces.length];
  while (low < high) {
    const middle = (low + high) >> 1;
    if (library.pieces[middle] <= name) {
      low = middle + 1;
    } else {
      high = middle;
    }
  }
  return low - 1;
}

function element(parent, name, attributes) {
  const node = document.createElementNS(SVG, name);
  for (const [key, value] of Object.entries(attributes)) {
    if (value !== undefined) {
      node.setAttribute(key, value);
    }
  }
  parent.append(node);
  return node;
}

function color(tint) {
  if (tint.current !== undefined) {
    return ["currentColor", tint.current];
  }
  const hex = tint.color.toString(16).padStart(8, "0");
  return [`#${hex.slice(0, 6)}`, parseInt(hex.slice(6), 16) / 255];
}

function gradient(parent, kind, paint) {
  const id = `g${nextId++}`;
  const place =
    kind === "linear"
      ? { x1: paint.from[0], y1: paint.from[1], x2: paint.to[0], y2: paint.to[1] }
      : {
          cx: paint.center[0],
          cy: paint.center[1],
          r: paint.radius,
          fx: paint.focus?.[0],
          fy: paint.focus?.[1],
        };
  const node = element(parent, `${kind}Gradient`, {
    id,
    gradientUnits: "userSpaceOnUse",
    spreadMethod: paint.spread,
    ...place,
  });
  for (const [offset, tint] of paint.stops) {
    const [stop, opacity] = color(tint);
    element(node, "stop", { offset, "stop-color": stop, "stop-opacity": opacity });
  }
  return id;
}

/** The attributes that draw with `paint`, where `what` is fill or stroke. */
function painted(parent, what, paint) {
  if (paint === undefined) {
    return { [what]: "currentColor" };
  }
  if (paint.tint !== undefined) {
    const [value, opacity] = color(paint.tint);
    return { [what]: value, [`${what}-opacity`]: opacity };
  }
  const [[kind, value]] = Object.entries(paint);
  return { [what]: `url(#${gradient(parent, kind, value)})` };
}

function draw(parent, parts) {
  for (const part of parts) {
    if (part.fill) {
      const { path, even_odd, paint } = part.fill;
      element(parent, "path", {
        d: path,
        "fill-rule": even_odd ? "evenodd" : undefined,
        ...painted(parent, "fill", paint),
      });
    } else if (part.stroke) {
      const { path, width, cap, join, paint } = part.stroke;
      element(parent, "path", {
        d: path,
        fill: "none",
        "stroke-width": width,
        "stroke-linecap": cap,
        "stroke-linejoin": typeof join === "string" ? join : undefined,
        "stroke-miterlimit": join?.miter,
        ...painted(parent, "stroke", paint),
      });
    } else if (part.layer) {
      drawLayer(parent, part.layer);
    }
  }
}

function drawLayer(parent, { parts, opacity, transform, clip, mask }) {
  const outer = { opacity };
  if (clip) {
    const id = `c${nextId++}`;
    const node = element(parent, "clipPath", { id });
    element(node, "path", { d: clip.path, "clip-rule": clip.even_odd ? "evenodd" : undefined });
    outer["clip-path"] = `url(#${id})`;
  }
  if (mask) {
    const id = `m${nextId++}`;
    const box = parent.closest("svg").viewBox.baseVal;
    const node = element(parent, "mask", {
      id,
      maskUnits: "userSpaceOnUse",
      x: 0,
      y: 0,
      width: box.width,
      height: box.height,
      class: mask.luminance ? undefined : "alpha",
    });
    draw(node, mask.parts);
    outer.mask = `url(#${id})`;
  }
  const group = element(parent, "g", outer);
  draw(transform ? element(group, "g", { transform: `matrix(${transform})` }) : group, parts);
}

function tile(name) {
  const button = document.createElement("button");
  button.type = "button";
  button.dataset.icon = name;
  const label = document.createElement("span");
  label.textContent = name;
  button.append(label);
  return button;
}

async function fill(button, id) {
  const name = button.dataset.icon;
  const icon = (await piece(pieceOf(name)))[name];
  if (icon === undefined || id !== searchId) {
    return;
  }
  const svg = document.createElementNS(SVG, "svg");
  svg.setAttribute("viewBox", `0 0 ${icon.width} ${icon.height}`);
  svg.setAttribute("aria-hidden", "true");
  draw(svg, icon.parts);
  button.prepend(svg);
}

function showMore() {
  const tiles = matches.slice(shown, shown + PAGE).map(tile);
  shown += tiles.length;
  view.append(...tiles);
  more.hidden = shown >= matches.length;
  const id = searchId;
  Promise.all(tiles.map((button) => fill(button, id))).catch(failed);
}

function find() {
  searchId += 1;
  const words = search.value.toLowerCase().split(/[\s-]+/).filter(Boolean);
  const matching = (name) => words.every((word) => name.includes(word));
  const found = new Set(library.icons.filter(matching));
  if (words.length > 0) {
    // An icon can also be known under another name.
    for (const [alias, name] of Object.entries(library.aliases)) {
      if (matching(alias)) {
        found.add(name);
      }
    }
  }
  matches = [...found];
  shown = 0;
  view.replaceChildren();
  status.textContent = matches.length === 1 ? "1 icon" : `${matches.length.toLocaleString("en")} icons`;
  showMore();
}

function failed(error) {
  status.textContent = "The icons could not be loaded.";
  console.error(error);
}

view.addEventListener("click", (event) => {
  const button = event.target.closest("button");
  if (button === null) {
    return;
  }
  const command = `cargo incular add icons/${view.dataset.library}/${button.dataset.icon}`;
  chosen.querySelector("code").textContent = command;
  chosen.hidden = false;
  view.querySelector("[aria-pressed]")?.removeAttribute("aria-pressed");
  button.setAttribute("aria-pressed", "true");
});

chosen.querySelector("button").addEventListener("click", async (event) => {
  const button = event.currentTarget;
  try {
    await navigator.clipboard.writeText(chosen.querySelector("code").textContent);
    button.textContent = "Copied";
  } catch {
    // Without permission the command can still be selected.
    button.textContent = "Select it to copy";
  }
  setTimeout(() => {
    button.textContent = "Copy";
  }, 1500);
});

more.addEventListener("click", showMore);
search.addEventListener("input", find);
json("index.json")
  .then((index) => {
    library = index;
    find();
  })
  .catch(failed);
