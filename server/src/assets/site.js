// What every page has: the switch between light and dark, buttons that copy,
// tabs, live examples, the filter of the list, and the search.
import { openPalette } from "./palette.js";

const all = (selector, parent = document) => [...parent.querySelectorAll(selector)];

// Controls that need this script are hidden without it.
for (const control of all("[data-mode], [data-search], [data-copy], [data-copy-page], .preview .bar, #filter")) {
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
  // Nothing to unfold when it is short; a closed one has no height yet.
  const button = document.createElement("button");
  button.type = "button";
  button.className = "unfold";
  button.textContent = "Show all";
  button.addEventListener("click", () => {
    const open = long.classList.toggle("open");
    button.textContent = open ? "Show less" : "Show all";
  });
  long.append(button);
}

for (const preview of all(".preview")) {
  const stage = preview.querySelector(".stage");
  const state = preview.querySelector(".state");
  const height = Number(stage.dataset.height);
  stage.style.setProperty("--height", `${height}px`);
  for (const button of all("[data-width]", preview)) {
    button.addEventListener("click", () => {
      all("[data-width]", preview).forEach((other) => {
        other.setAttribute("aria-pressed", other === button);
      });
      stage.style.maxWidth = button.dataset.width && `${button.dataset.width}px`;
    });
  }
  if (!preview.dataset.live) {
    continue;
  }
  let frame;
  const start = () => {
    frame?.remove();
    stage.classList.remove("running");
    state.textContent = "Starting…";
    frame = document.createElement("iframe");
    frame.title = `${preview.dataset.title}, running`;
    frame.src = preview.dataset.live;
    stage.append(frame);
  };
  addEventListener("message", ({ source, origin, data }) => {
    if (origin !== location.origin || source !== frame?.contentWindow) {
      return;
    }
    if (data.registry === "ready") {
      stage.classList.add("running");
      state.textContent = "Running: try it";
    } else if (data.registry === "failed") {
      frame.remove();
      state.textContent = "A picture: running it takes WebGPU or WebGL 2";
    }
  });
  preview.querySelector("[data-restart]").addEventListener("click", start);
  // It is a few megabytes, once: those who save data ask for it.
  if (navigator.connection?.saveData) {
    state.textContent = "Restart runs it";
    continue;
  }
  const seen = new IntersectionObserver((entries) => {
    if (entries.some((entry) => entry.isIntersecting)) {
      seen.disconnect();
      start();
    }
  });
  seen.observe(stage);
}

const filter = document.getElementById("filter");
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
