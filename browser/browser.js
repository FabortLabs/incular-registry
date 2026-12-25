// Opens the site in Chrome, for the tests.
import { after, before } from "node:test";
import assert from "node:assert/strict";
import { chromium } from "playwright-core";

const BASE = process.env.REGISTRY_URL ?? "http://127.0.0.1:8080/";
// Graphics in software, where there is no graphics card.
const SOFTWARE = ["--use-angle=swiftshader", "--ignore-gpu-blocklist", "--enable-unsafe-swiftshader"];
// What a browser says when it falls back to WebGL, which is fine.
const FINE = [/No available adapters/, /GL Driver Message/, /WebGPU/];

let browser;

/** Starts the browser before the tests of a file and stops it after them. */
export function useBrowser() {
  before(async () => {
    const executablePath = process.env.CHROME;
    browser = await chromium.launch({
      args: SOFTWARE,
      ...(executablePath ? { executablePath } : { channel: "chrome" }),
    });
  });
  after(() => browser.close());
}

/** Runs `check` on a page, and fails when the page reports an error. */
export async function visit(path, check, options = {}) {
  const context = await browser.newContext({
    viewport: { width: 1360, height: 900 },
    permissions: ["clipboard-read", "clipboard-write"],
    colorScheme: "light",
    ...options,
  });
  const problems = [];
  const page = await context.newPage();
  page.on("console", (message) => {
    const text = message.text();
    if (["error", "warning"].includes(message.type()) && !FINE.some((fine) => fine.test(text))) {
      problems.push(text);
    }
  });
  page.on("pageerror", (error) => problems.push(String(error)));
  try {
    await page.goto(new URL(path, BASE).href);
    await check(page);
    assert.deepEqual(problems, []);
  } finally {
    await context.close();
  }
}

export const copied = (page) => page.evaluate(() => navigator.clipboard.readText());

/** The registry's list of components. */
export async function index() {
  const response = await fetch(new URL("v1/index.json", BASE));
  assert.ok(response.ok);
  return response.json();
}

/** What the live page calls the examples of a component. */
export async function examplesOf(name) {
  const response = await fetch(new URL(`v1/items/${name}.json`, BASE));
  assert.ok(response.ok);
  const { examples = [] } = await response.json();
  return [name, ...examples.map((example) => `${name}.${example.name}`)];
}
