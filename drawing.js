// Icons as SVG elements, from the drawings in `v1/icons`.

const SVG = "http://www.w3.org/2000/svg";
let nextId = 0;

const root = new URL("v1/icons/", import.meta.url);
const files = new Map();

/** A file of the icons, read once. */
export function load(path) {
  if (!files.has(path)) {
    const file = fetch(new URL(path, root)).then((response) => {
      if (!response.ok) {
        throw new Error(`${path}: ${response.status}`);
      }
      return response.json();
    });
    // A failure is not for good.
    file.catch(() => files.delete(path));
    files.set(path, file);
  }
  return files.get(path);
}

/** One icon of a library, by its name or another it has. */
export async function icon(library, name) {
  const { pieces, aliases } = await load(`${library}/index.json`);
  const own = aliases[name] ?? name;
  // The last piece that starts at or before it.
  let [low, high] = [0, pieces.length];
  while (low < high) {
    const middle = (low + high) >> 1;
    if (pieces[middle] <= own) {
      low = middle + 1;
    } else {
      high = middle;
    }
  }
  const drawings = await load(`${library}/${low - 1}.json`);
  return drawings[own];
}

/** An SVG element of the drawing. */
export function svg(drawing) {
  const node = document.createElementNS(SVG, "svg");
  node.setAttribute("xmlns", SVG);
  node.setAttribute("viewBox", `0 0 ${drawing.width} ${drawing.height}`);
  node.setAttribute("aria-hidden", "true");
  draw(node, drawing.parts);
  return node;
}

/** A file with the drawing, in `color`. */
export function file(drawing, color) {
  const node = svg(drawing);
  node.removeAttribute("aria-hidden");
  node.setAttribute("width", drawing.width);
  node.setAttribute("height", drawing.height);
  if (color) {
    node.setAttribute("color", color);
  }
  for (const mask of node.querySelectorAll("mask.alpha")) {
    // There is no style sheet to say so.
    mask.removeAttribute("class");
    mask.setAttribute("mask-type", "alpha");
  }
  return node.outerHTML;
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
