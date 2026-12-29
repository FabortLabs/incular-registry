// The search over everything: components, icon libraries and icons.

const root = document.querySelector("script[data-root]").dataset.root;
const MOST = 40;
const FEWEST_LETTERS = 2;
/** The rank of an entry that has the words only in its description. */
const MENTIONED = 4;

let dialog;
let input;
let list;
let entries;
let icons;

async function json(path) {
  const response = await fetch(root + path);
  if (!response.ok) {
    throw new Error(`${path}: ${response.status}`);
  }
  return response.json();
}

function build() {
  dialog = document.createElement("dialog");
  dialog.className = "palette";
  dialog.setAttribute("aria-label", "Search");
  input = document.createElement("input");
  input.type = "search";
  input.placeholder = "Search components and icons";
  input.setAttribute("aria-label", "Search components and icons");
  input.setAttribute("role", "combobox");
  input.setAttribute("aria-expanded", "true");
  input.setAttribute("aria-controls", "results");
  list = document.createElement("ul");
  list.id = "results";
  list.setAttribute("role", "listbox");
  list.setAttribute("aria-label", "Results");
  dialog.append(input, list);
  document.body.append(dialog);
  input.addEventListener("input", find);
  input.addEventListener("keydown", move);
  // The dialog's box is all content, so a click on it itself is outside.
  dialog.addEventListener("click", (event) => event.target === dialog && dialog.close());
}

/** How well an entry fits: lower is better, and undefined is not at all. */
function rank(entry, words) {
  const title = entry.title.toLowerCase();
  const name = entry.name ?? "";
  const text = `${title} ${name.replaceAll("_", " ")} ${entry.description.toLowerCase()}`;
  if (!words.every((word) => text.includes(word))) {
    return undefined;
  }
  const phrase = words.join(" ");
  const fits = [title === phrase, title.startsWith(phrase), title.includes(phrase), name.includes(words[0])];
  const best = fits.indexOf(true);
  return best === -1 ? MENTIONED : best;
}

function find() {
  const words = input.value.toLowerCase().split(/\s+/).filter(Boolean);
  const ranked = (entries ?? [])
    .map((entry) => ({ entry, rank: rank(entry, words) }))
    .filter((match) => match.rank !== undefined)
    .sort((one, other) => one.rank - other.rank);
  const named = ranked.filter((match) => match.rank < MENTIONED);
  const mentioned = ranked.filter((match) => match.rank >= MENTIONED);
  const found = named.slice(0, MOST).map(({ entry }) => entry);
  if (icons !== undefined && words.join("").length >= FEWEST_LETTERS) {
    found.push(...findIcons(words, MOST));
  }
  found.push(...mentioned.slice(0, MOST).map(({ entry }) => entry));
  list.replaceChildren(...found.map(result));
  if (found.length === 0) {
    const nothing = document.createElement("li");
    nothing.className = "nothing";
    nothing.textContent = entries === undefined ? "Loading…" : "Nothing found.";
    list.append(nothing);
  }
  choose(0);
}

/** Icons whose name has all words, one or two of each library, best first. */
function findIcons(words, most) {
  const exact = words.join("-");
  const found = [];
  for (const [library, names] of Object.entries(icons)) {
    const matches = names
      .filter((name) => words.every((word) => name.includes(word)))
      .sort((one, other) => (one !== exact) - (other !== exact) || one.length - other.length);
    found.push(...matches.slice(0, 2).map((name) => ({ library, name })));
  }
  return found
    .sort((one, other) => (one.name !== exact) - (other.name !== exact))
    .slice(0, most)
    .map(({ library, name }) => ({
      title: name,
      description: `Icon in ${library}`,
      url: `icons/${library}.html?icon=${name}`,
    }));
}

function result(entry, index) {
  const item = document.createElement("li");
  item.id = `result-${index}`;
  item.setAttribute("role", "option");
  const link = document.createElement("a");
  link.href = root + entry.url;
  link.tabIndex = -1;
  const title = document.createElement("strong");
  title.textContent = entry.title;
  const about = document.createElement("span");
  about.textContent = entry.name?.includes("/")
    ? `${entry.name.split("/")[0]} · ${entry.description}`
    : entry.description;
  link.append(title, about);
  item.append(link);
  return item;
}

function options() {
  return [...list.querySelectorAll('[role="option"]')];
}

function choose(index) {
  options().forEach((option, at) => option.setAttribute("aria-selected", at === index));
  const chosen = options()[index];
  if (chosen) {
    input.setAttribute("aria-activedescendant", chosen.id);
    chosen.scrollIntoView({ block: "nearest" });
  } else {
    input.removeAttribute("aria-activedescendant");
  }
}

function move(event) {
  const count = options().length;
  const at = options().findIndex((option) => option.getAttribute("aria-selected") === "true");
  if (event.key === "ArrowDown" || event.key === "ArrowUp") {
    event.preventDefault();
    choose((at + (event.key === "ArrowDown" ? 1 : count - 1)) % count);
  } else if (event.key === "Enter") {
    event.preventDefault();
    options()[at]?.querySelector("a").click();
  }
}

export function openPalette() {
  if (dialog === undefined) {
    build();
    json("search.json").then(
      (found) => {
        entries = found;
        find();
      },
      (error) => {
        entries = [];
        find();
        console.error(error);
      },
    );
    // Large, so the rest does not wait for it; a registry may have none.
    json("v1/icons/names.json").then(
      (names) => {
        icons = names.sets;
        find();
      },
      () => {},
    );
  }
  if (!dialog.open) {
    dialog.showModal();
    input.select();
    find();
  }
}
