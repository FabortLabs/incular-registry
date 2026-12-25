// Every example runs in the browser, many at a time.
import { describe, test } from "node:test";
import assert from "node:assert/strict";
import { examplesOf, index, useBrowser, visit } from "./browser.js";

// Starting takes much longer than drawing one more.
const BATCH = 40;

const { items } = await index();
const components = items.filter(({ kind }) => kind === "component");
const examples = await Promise.all(components.map(({ name }) => examplesOf(name)));
const names = examples.flat();
const batches = [];
for (let at = 0; at < names.length; at += BATCH) {
  batches.push(names.slice(at, at + BATCH));
}

describe("every example runs", { concurrency: 2 }, () => {
  useBrowser();

  for (const batch of batches) {
    test(`from ${batch[0]} to ${batch.at(-1)}`, () =>
      visit("docs.html", async (page) => {
        await page.evaluate((show) => {
          const frame = document.createElement("iframe");
          frame.src = `live.html?show=${show}`;
          frame.width = 900;
          frame.height = 8000;
          window.state = new Promise((resolve) => {
            addEventListener("message", ({ data }) => resolve(data.registry));
          });
          document.body.prepend(frame);
        }, batch.join("+"));
        const state = await page.evaluate(() => window.state);
        assert.equal(state, "ready");
        // Animations draw some frames.
        await page.waitForTimeout(500);
      }));
  }
});
