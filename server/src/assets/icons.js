// The pages about icons: finds them by name, draws them and copies them. A
// library's page shows its own icons, and the list of libraries those of all.
import { file, icon, load, svg } from "./drawing.js";
import { copy } from "./site.js";

const PAGE = 240;
const byId = (id) => document.getElementById(id);
const [view, search, status, more, chosen] = ["icons", "search", "status", "more", "chosen"].map(byId);
const [size, color, plain] = ["size", "color", "plain"].map(byId);
const only = view.dataset.library;
const filters = ["category", "licence"].map(byId).filter(Boolean);

/** Names by library, and the other names of the icons of one. */
let names = {};
let aliases = {};
let matches = [];
let shown = 0;
let picked;
let tinted = false;

search.hidden = false;
filters.forEach((filter) => (filter.hidden = false));

function failed(error) {
  status.textContent = "The icons could not be loaded.";
  console.error(error);
}

// Draws the icons that are about to be seen.
const seen = new IntersectionObserver(
  (entries) => {
    for (const { isIntersecting, target } of entries) {
      if (isIntersecting) {
        seen.unobserve(target);
        const { library, icon: name } = target.dataset;
        icon(library, name)
          .then((drawing) => drawing && target.prepend(svg(drawing)))
          .catch(failed);
      }
    }
  },
  { rootMargin: "300px" },
);

function tile([library, name]) {
  const button = document.createElement("button");
  button.type = "button";
  button.dataset.library = library;
  button.dataset.icon = name;
  button.title = only ? name : `${library}/${name}`;
  const label = document.createElement("span");
  label.textContent = name;
  button.append(label);
  if (!only) {
    const from = document.createElement("small");
    from.textContent = library;
    button.append(from);
  }
  seen.observe(button);
  return button;
}

function showMore() {
  const tiles = matches.slice(shown, shown + PAGE).map(tile);
  shown += tiles.length;
  view.append(...tiles);
  more.hidden = shown >= matches.length;
}

/** The icons of a library whose name, or another they have, fits. */
function matching(library, words) {
  const fits = (name) => words.every((word) => name.includes(word));
  const found = new Set(names[library].filter(fits));
  if (words.length > 0) {
    for (const [alias, name] of Object.entries(aliases)) {
      if (fits(alias)) {
        found.add(name);
      }
    }
  }
  const exact = words.join("-");
  const order = (name) => (name === exact ? 0 : name.startsWith(exact) ? 1 : 2);
  return [...found]
    .sort((one, other) => words.length > 0 && order(one) - order(other))
    .map((name) => [library, name]);
}

function find() {
  const words = search.value.toLowerCase().split(/[\s-]+/).filter(Boolean);
  let libraries = [only];
  if (!only) {
    libraries = [...byId("makers").querySelectorAll("[data-library]")]
      .filter((card) => {
        const fits = filters.every(({ id, value }) => value === "" || card.dataset[id] === value);
        card.hidden = !fits;
        return fits;
      })
      .map((card) => card.dataset.library);
    for (const maker of byId("makers").children) {
      maker.hidden = maker.querySelector("[data-library]:not([hidden])") === null;
    }
    byId("found").hidden = words.length === 0;
    byId("makers").hidden = words.length > 0;
    if (words.length === 0) {
      status.textContent = `${libraries.length} ${libraries.length === 1 ? "library" : "libraries"}`;
      return;
    }
  }
  matches = libraries.filter((library) => names[library]).flatMap((library) => matching(library, words));
  if (!only) {
    // Those that are called just that first, whoever makes them.
    const exact = words.join("-");
    matches.sort((one, other) => (one[1] !== exact) - (other[1] !== exact));
  }
  shown = 0;
  seen.disconnect();
  view.replaceChildren();
  status.textContent =
    matches.length === 1 ? "1 icon" : `${matches.length.toLocaleString("en")} icons`;
  showMore();
}

async function pick(library, name) {
  const drawing = await icon(library, name);
  if (drawing === undefined) {
    return;
  }
  picked = { library, name, drawing };
  chosen.querySelector(".sample").replaceChildren(svg(drawing));
  chosen.querySelector("strong").textContent = name;
  chosen.querySelector("code").textContent = `cargo incular add icons/${library}/${name}`;
  chosen.hidden = false;
  view.querySelector("[aria-pressed]")?.removeAttribute("aria-pressed");
  view
    .querySelector(`[data-library="${library}"][data-icon="${name}"]`)
    ?.setAttribute("aria-pressed", "true");
}

view.addEventListener("click", (event) => {
  const button = event.target.closest("button");
  if (button) {
    pick(button.dataset.library, button.dataset.icon).catch(failed);
  }
});

/** How the app draws the icon once it is added. */
function rust({ library, name }) {
  const constant = name.replaceAll("-", "_").toUpperCase();
  const word = /^\d/.test(constant) ? `ICON_${constant}` : constant;
  return `vector(icons::${library.replaceAll("-", "_")}::${word}, ${Number(size.value).toFixed(1)}, theme.foreground)`;
}

chosen.addEventListener("click", ({ target }) => {
  const drawn = () => file(picked.drawing, tinted ? color.value : undefined);
  switch (target.dataset.take) {
    case "command":
      copy(target, () => chosen.querySelector("code").textContent);
      break;
    case "rust":
      copy(target, () => rust(picked));
      break;
    case "svg":
      copy(target, drawn);
      break;
    case "file": {
      const link = document.createElement("a");
      link.href = URL.createObjectURL(new Blob([drawn()], { type: "image/svg+xml" }));
      link.download = `${picked.library}-${picked.name}.svg`;
      link.click();
      URL.revokeObjectURL(link.href);
      break;
    }
  }
});

size.addEventListener("input", () => {
  size.nextElementSibling.textContent = size.value;
  document.documentElement.style.setProperty("--icon", `${size.value}px`);
});
color.addEventListener("input", () => {
  tinted = true;
  plain.hidden = false;
  document.documentElement.style.setProperty("--tint", color.value);
});
plain.addEventListener("click", () => {
  tinted = false;
  plain.hidden = true;
  document.documentElement.style.removeProperty("--tint");
});

more.addEventListener("click", showMore);
search.addEventListener("input", find);
filters.forEach((filter) => filter.addEventListener("change", find));

if (only) {
  load(`${only}/index.json`)
    .then((library) => {
      names = { [only]: library.icons };
      aliases = library.aliases;
      const wanted = new URLSearchParams(location.search).get("icon");
      if (wanted) {
        search.value = wanted;
        pick(only, wanted).catch(failed);
      }
      find();
    })
    .catch(failed);
} else {
  load("samples.json")
    .then(({ sets }) => {
      for (const card of byId("makers").querySelectorAll("[data-library]")) {
        const samples = Object.values(sets[card.dataset.library] ?? {});
        card.querySelector(".samples").append(...samples.map(svg));
      }
    })
    .catch(failed);
  // Large, so it waits until someone is about to search.
  const ready = () =>
    load("names.json")
      .then(({ sets }) => {
        names = sets;
        find();
      })
      .catch(failed);
  search.addEventListener("focus", ready, { once: true });
  find();
  if (search.value) {
    ready();
  }
}
