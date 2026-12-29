// What every page has: the switch between light and dark, buttons that copy,
// tabs, the filter of the list, and the search.
import { openPalette } from "./palette.js";
import "./examples.js";

const all = (selector, parent = document) => [...parent.querySelectorAll(selector)];

// Controls that need this script are hidden without it.
for (const control of all("[data-mode], [data-search], [data-copy], [data-copy-page], [data-menu], .corner, #filter")) {
  control.hidden = false;
}

document.querySelector("[data-mode]").addEventListener("click", () => {
  registryTheme.write({ mode: registryTheme.mode() === "dark" ? "light" : "dark" });
});

/** Copies what `text` gives, and says so on the button. */
export async function copy(button, text) {
  const label = button.dataset.label ?? button.textContent;
  button.dataset.label = label;
  try {
    await navigator.clipboard.writeText(await text());
    button.textContent = "Copied";
  } catch {
    button.textContent = "Cannot copy";
  }
  setTimeout(() => {
    button.textContent = label;
  }, 1500);
}

document.addEventListener("click", (event) => {
  const button = event.target.closest("[data-copy], [data-copy-page]");
  if (button?.dataset.copyPage) {
    copy(button, async () => {
      const response = await fetch(button.dataset.copyPage);
      if (!response.ok) {
        throw new Error(response.statusText);
      }
      return response.text();
    });
  } else if (button) {
    copy(button, () => button.parentElement.querySelector("code").textContent.trimEnd());
  }
});

let tabCount = 0;
for (const tabs of all("[data-tabs]")) {
  const panels = all(":scope > [data-tab]", tabs);
  const list = document.createElement("div");
  list.setAttribute("role", "tablist");
  list.setAttribute("aria-label", tabs.dataset.tabs);
  const buttons = panels.map((panel) => {
    const button = document.createElement("button");
    tabCount += 1;
    button.type = "button";
    button.id = `tab-${tabCount}`;
    button.textContent = panel.dataset.tab;
    button.setAttribute("role", "tab");
    panel.id ||= `panel-${tabCount}`;
    button.setAttribute("aria-controls", panel.id);
    panel.setAttribute("role", "tabpanel");
    panel.setAttribute("aria-labelledby", button.id);
    return button;
  });
  const select = (index) => {
    buttons.forEach((button, at) => {
      button.setAttribute("aria-selected", at === index);
      button.tabIndex = at === index ? 0 : -1;
      panels[at].hidden = at !== index;
    });
  };
  buttons.forEach((button, index) => button.addEventListener("click", () => select(index)));
  list.addEventListener("keydown", (event) => {
    const step = { ArrowRight: 1, ArrowLeft: -1 }[event.key];
    if (step !== undefined) {
      const next = (buttons.indexOf(document.activeElement) + step + buttons.length) % buttons.length;
      select(next);
      buttons[next].focus();
    }
  });
  list.append(...buttons);
  tabs.prepend(list);
  select(0);
}

for (const long of all("[data-long]")) {
  const code = long.querySelector("pre");
  long.classList.add("folded");
  // The editor of themes writes its code later.
  if (code.textContent.trim() && code.scrollHeight <= code.clientHeight + 60) {
    long.classList.remove("folded");
    continue;
  }
  const button = document.createElement("button");
  button.type = "button";
  button.className = "unfold";
  button.textContent = "Show all";
  button.addEventListener("click", () => {
    const folded = long.classList.toggle("folded");
    long.classList.toggle("open", !folded);
    button.textContent = folded ? "Show all" : "Show less";
    if (folded) {
      long.scrollIntoView({ block: "nearest" });
    }
  });
  long.append(button);
}

// The list of pages: at the current one, and over the page on a phone.
const side = document.querySelector(".side");
const menu = document.querySelector("[data-menu]");
if (side) {
  const current = side.querySelector("[aria-current]");
  if (current) {
    side.scrollTop = current.offsetTop - side.clientHeight / 3;
  }
  const show = (shown) => {
    side.classList.toggle("shown", shown);
    menu.setAttribute("aria-expanded", shown);
  };
  menu.addEventListener("click", () => {
    show(!side.classList.contains("shown"));
    current?.scrollIntoView({ block: "center", behavior: "instant" });
  });
  addEventListener("keydown", (event) => {
    if (event.key === "Escape" && side.classList.contains("shown")) {
      show(false);
      menu.focus();
    }
  });
} else {
  menu.hidden = true;
}

// Marks where the reader is in the page's contents.
const entries = all(".contents a");
if (entries.length > 0) {
  const places = entries.map((entry) => document.getElementById(entry.hash.slice(1)));
  const mark = () => {
    const passed = places.filter((place) => place.getBoundingClientRect().top < innerHeight / 3);
    const here = Math.max(0, passed.length - 1);
    entries.forEach((entry, index) => entry.classList.toggle("here", index === here));
  };
  addEventListener("scroll", mark, { passive: true });
  mark();
}

const filter = document.getElementById("filter");
const libraries = document.querySelector(".jumps");
filter?.addEventListener("input", () => {
  const words = filter.value.toLowerCase().split(/\s+/).filter(Boolean);
  let count = 0;
  for (const group of all("[data-group]")) {
    const title = group.querySelector("h2").textContent.toLowerCase();
    let shown = 0;
    for (const item of all("[data-item]", group)) {
      const text = `${title} ${item.textContent.toLowerCase()} ${item.getAttribute("href") ?? ""}`;
      item.hidden = !words.every((word) => text.includes(word));
      shown += item.hidden ? 0 : 1;
    }
    group.hidden = shown === 0;
    count += shown;
  }
  // They lead to parts that may be hidden now.
  if (libraries) {
    libraries.hidden = words.length > 0;
  }
  document.getElementById("count").textContent = words.length > 0 ? `${count} found` : "";
});

document.querySelector("[data-search]").addEventListener("click", openPalette);
addEventListener("keydown", (event) => {
  const typing = event.target.closest?.("input, textarea, select, [contenteditable]");
  const asked =
    (event.key === "k" && (event.metaKey || event.ctrlKey)) || (event.key === "/" && !typing);
  if (asked) {
    event.preventDefault();
    openPalette();
  }
});
