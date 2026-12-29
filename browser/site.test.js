// The site as people use it. It takes a registry with icons and examples.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { copied, useBrowser, visit } from "./browser.js";

useBrowser();

test("search finds components and icons with the keyboard", () =>
  visit("index.html", async (page) => {
    await page.keyboard.press("/");
    await page.keyboard.type("date pick");
    const first = page.locator('[role="option"][aria-selected="true"]');
    await first.filter({ hasText: "Date picker" }).waitFor();
    await page.keyboard.press("Enter");
    await page.waitForURL("**/components/date_picker.html");
    await page.keyboard.press("Control+k");
    await page.keyboard.type("alarm clock");
    await page.locator('[role="option"]', { hasText: "Icon in lucide" }).first().click();
    await page.waitForURL("**/icons/lucide.html?icon=*");
    await page.locator("#chosen", { hasText: "cargo incular add icons/lucide/" }).waitFor();
  }));

test("light and dark are kept from page to page", () =>
  visit("index.html", async (page) => {
    const theme = () => page.evaluate(() => document.documentElement.dataset.theme);
    assert.equal(await theme(), "light");
    await page.click("[data-mode]");
    assert.equal(await theme(), "dark");
    await page.click("text=See the components");
    await page.waitForURL("**/components/index.html");
    assert.equal(await theme(), "dark");
  }));

test("the list of components can be filtered", () =>
  visit("components/index.html", async (page) => {
    await page.fill("#filter", "magic marq");
    await page.locator("#count", { hasText: "1 found" }).waitFor();
    assert.equal(await page.locator(".tile:visible").count(), 1);
  }));

test("every library is in view, and leads to its components", () =>
  visit("components/index.html", async (page) => {
    const library = page.getByRole("navigation", { name: "Libraries" }).getByText("Kokonut UI");
    const side = page.getByRole("navigation", { name: "Components" }).getByText("Kokonut UI");
    for (const link of [library, side]) {
      const { y } = await link.boundingBox();
      assert.ok(y < 900, `it is ${y} from the top`);
    }
    await library.click();
    await page.waitForFunction(() => {
      const { top } = document.getElementById("kokonutui").getBoundingClientRect();
      return top >= 0 && top < innerHeight / 2;
    });
    await page.fill("#filter", "marquee");
    assert.ok(await library.isHidden());
  }));

test("a component runs, and can be copied in every form", () =>
  visit("components/button.html", async (page) => {
    await page.locator(".running").waitFor({ timeout: 60_000 });
    const install = page.getByRole("tabpanel", { name: "Command" });
    await install.locator("[data-copy]").click();
    await install.locator("[data-copy]", { hasText: "Copied" }).waitFor();
    assert.equal(await copied(page), "cargo incular add button");
    await page.click("[data-copy-page]");
    await page.locator("[data-copy-page]", { hasText: "Copied" }).waitFor();
    assert.match(await copied(page), /^# Button\n[^]*```rust\n[^]*pub struct Button/);
    await page.getByRole("tab", { name: "Command" }).focus();
    await page.keyboard.press("ArrowRight");
    assert.ok(await page.getByRole("tabpanel", { name: "Manual" }).isVisible());
  }));

test("each variant has a place of its own, and runs when it is reached", () =>
  visit("components/button.html", async (page) => {
    await page.getByRole("navigation", { name: "On this page" }).getByText("Outline").click();
    const outline = page.locator(".example", { has: page.locator("#example-outline") });
    await outline.locator(".running").waitFor({ timeout: 60_000 });
    // What runs is where the picture was.
    const [stage, frame] = await outline
      .locator(".stage, .stage iframe")
      .evaluateAll((parts) => parts.map((part) => part.clientHeight));
    assert.equal(stage, frame);
    await outline.locator("[data-copy]").click();
    await outline.locator("[data-copy]", { hasText: "Copied" }).waitFor();
    const code = await copied(page);
    assert.match(code, /^use crate::ui::button::\{Button, ButtonVariant\};\n/);
    assert.match(code, /pub fn outline\(\) -> Widget/);
    assert.doesNotMatch(code, /icon/);
  }));

test("a clock goes on by itself", async () => {
  const picture = (page) => page.locator(".preview iframe").screenshot();
  await visit("components/wigggle/clock.html", async (page) => {
    await page.locator(".preview .running").waitFor({ timeout: 60_000 });
    const before = await picture(page);
    await page.waitForTimeout(2500);
    assert.notDeepEqual(await picture(page), before);
  });
});

test("what an example copies is on the clipboard", () =>
  visit("components/fluid/copy_field.html", async (page) => {
    await page.locator(".preview .running").waitFor({ timeout: 60_000 });
    const box = await page.locator(".preview iframe").boundingBox();
    await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2 + 9);
    await page.waitForTimeout(1000);
    assert.equal(await copied(page), "https://example.com/join/7f3k");
  }));

test("few examples run at a time, however many are passed", () =>
  visit("components/button.html", async (page) => {
    for (const id of ["secondary", "ghost", "link", "icon-only", "disabled"]) {
      await page.locator(`#example-${id}`).scrollIntoViewIfNeeded();
      const example = page.locator(".example", { has: page.locator(`#example-${id}`) });
      await example.locator(".running").waitFor({ timeout: 60_000 });
    }
    assert.ok((await page.locator(".stage iframe").count()) <= 6);
  }));

test("the pages are listed beside each one, or over it on a phone", async () => {
  await visit("components/magicui/marquee.html", async (page) => {
    const current = page.locator(".side [aria-current]");
    assert.equal(await current.textContent(), "Marquee");
    const { y } = await current.boundingBox();
    assert.ok(y > 0 && y < 900, "the list is scrolled to it");
  });
  await visit(
    "components/button.html",
    async (page) => {
      assert.ok(await page.locator(".side").isHidden());
      await page.getByRole("button", { name: "Pages" }).click();
      await page.locator(".side").getByRole("link", { name: "Checkbox", exact: true }).click();
      await page.waitForURL("**/components/checkbox.html");
    },
    { viewport: { width: 360, height: 740 } },
  );
});

test("icons are found in every library, tinted and taken along", () =>
  visit("icons/index.html", async (page) => {
    await page.locator('[data-library="lucide"] .samples svg').first().waitFor();
    await page.selectOption("#licence", "MIT");
    await page.fill("#search", "arrow-left");
    await page.locator('.icons [data-library="tabler"] svg').first().click();
    await page.locator("#chosen").waitFor();
    assert.equal(await page.locator('.icons [data-library="lucide"]').count(), 0);
    await page.click('[data-take="rust"]');
    await page.locator('[data-take="rust"]', { hasText: "Copied" }).waitFor();
    assert.equal(
      await copied(page),
      "vector(icons::tabler::ARROW_LEFT, 32.0, theme.foreground)",
    );
    await page.fill("#color", "#ff0000");
    const download = page.waitForEvent("download");
    await page.click('[data-take="file"]');
    const file = await download;
    assert.equal(file.suggestedFilename(), "tabler-arrow-left.svg");
    const svg = await readFile(await file.path(), "utf8");
    assert.match(svg, /^<svg [^>]*xmlns="http:\/\/www.w3.org\/2000\/svg"[^>]*color="#ff0000"/);
  }));

test("a theme is edited, kept and written as Rust", () =>
  visit("themes.html", async (page) => {
    await page.click("text=Violet");
    await page.locator("#radius").fill("4");
    const source = await page.locator("#theme-source").textContent();
    assert.match(source, /fn light\(\)[^]*?primary: hex\(0x6d_28_d9\)[^]*?radius: 4\.0/);
    assert.match(source, /fn dark\(\)[^]*?primary: hex\(0xa7_8b_fa\)[^]*?radius: 4\.0/);
    await page.locator("#contrast", { hasText: "All text has enough contrast." }).waitFor();
    await page.locator("label", { hasText: /^ primary foreground$/ }).locator("input").fill("#7030d0");
    await page.locator("#contrast.weak", { hasText: "text on primary" }).waitFor();
    await page.reload();
    assert.equal(
      await page.evaluate(() => registryTheme.text()),
      "light primary=6d28d9 primary_foreground=7030d0 ring=6d28d9 radius=4",
    );
    await page.click("text=Reset");
    assert.equal(await page.evaluate(() => registryTheme.text()), "light");
  }));

test("nothing is wider than a phone", async () => {
  for (const path of ["index.html", "components/index.html", "components/button.html", "icons/index.html", "icons/lucide.html", "themes.html", "docs.html"]) {
    await visit(
      path,
      async (page) => {
        const extra = await page.evaluate(
          () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
        );
        assert.equal(extra, 0, path);
      },
      { viewport: { width: 360, height: 740 } },
    );
  }
});

test("pages can be read without scripts", () =>
  visit(
    "components/button.html",
    async (page) => {
      assert.ok(await page.getByText("cargo incular add button", { exact: true }).isVisible());
      assert.ok(await page.locator(".preview .on-light").first().isVisible());
      assert.ok(await page.locator(".preview .on-dark").first().isHidden());
      assert.equal(await page.locator("button:visible").count(), 0);
    },
    { javaScriptEnabled: false },
  ));
