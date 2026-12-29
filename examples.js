// Runs the examples that are on the screen. Each is an app of its own, in a
// frame over its picture.

// Browsers only allow so many, and phones have less memory.
const MOST = matchMedia("(pointer: coarse)").matches ? 2 : 6;
// After this long the next one starts anyway.
const PATIENCE = 15_000;
// It is a few megabytes, once: those who save data ask for it.
const automatic = !navigator.connection?.saveData;

/** Those that run or start, the one that started last at the end. */
const running = [];
/** Those that wait for their turn. */
const waiting = [];
/** The one that starts: one at a time, so that the page stays quick. */
let starting;

class Example {
  constructor(preview) {
    this.address = preview.dataset.live;
    this.title = preview.dataset.title;
    this.stage = preview.querySelector(".stage");
    this.state = preview.querySelector(".state");
    this.button = preview.querySelector("[data-run]");
    this.near = false;
    this.failed = false;
    this.button.addEventListener("click", () => {
      this.stop();
      this.failed = false;
      waiting.unshift(this);
      next();
    });
  }

  start() {
    starting = this;
    running.push(this);
    this.frame = document.createElement("iframe");
    this.frame.title = `${this.title}, running`;
    this.frame.src = this.address;
    this.stage.append(this.frame);
    this.state.textContent = "Starting…";
    this.timer = setTimeout(() => this.settle(), PATIENCE);
  }

  /** It has started, or never will. */
  settle() {
    clearTimeout(this.timer);
    if (starting === this) {
      starting = undefined;
      next();
    }
  }

  ready() {
    this.stage.classList.add("running");
    this.state.textContent = "";
    this.button.textContent = "Restart";
    this.settle();
  }

  fail() {
    this.failed = true;
    this.stop();
    this.state.textContent = "A picture: running it takes WebGPU or WebGL 2";
  }

  stop() {
    this.frame?.remove();
    this.frame = undefined;
    this.stage.classList.remove("running");
    this.state.textContent = "";
    this.button.textContent = "Run";
    for (const list of [running, waiting]) {
      if (list.includes(this)) {
        list.splice(list.indexOf(this), 1);
      }
    }
    this.settle();
  }
}

function next() {
  if (starting || waiting.length === 0) {
    return;
  }
  if (running.length >= MOST) {
    // Makes room where nobody looks. When all are looked at, it waits.
    const unseen = running.find((example) => !example.near);
    if (!unseen) {
      return;
    }
    unseen.stop();
    // Stopping may have started the next one already.
    next();
    return;
  }
  waiting.shift().start();
}

const examples = new Map();
for (const preview of document.querySelectorAll(".preview")) {
  const stage = preview.querySelector(".stage");
  stage.style.setProperty("--height", `${stage.dataset.height}px`);
  if (preview.dataset.live) {
    examples.set(stage, new Example(preview));
  }
}

addEventListener("message", ({ source, origin, data }) => {
  const example = running.find(({ frame }) => frame?.contentWindow === source);
  if (origin !== location.origin || !example) {
    return;
  }
  if (data.registry === "ready") {
    example.ready();
  } else if (data.registry === "failed") {
    example.fail();
  }
});

if (automatic) {
  const seen = new IntersectionObserver(
    (entries) => {
      for (const { target, isIntersecting } of entries) {
        const example = examples.get(target);
        example.near = isIntersecting;
        const waits = waiting.indexOf(example);
        if (isIntersecting && !example.frame && !example.failed && waits < 0) {
          waiting.push(example);
        } else if (!isIntersecting && waits >= 0) {
          waiting.splice(waits, 1);
        }
      }
      next();
    },
    { rootMargin: "100px" },
  );
  for (const stage of examples.keys()) {
    seen.observe(stage);
  }
}
