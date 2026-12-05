#!/usr/bin/env node
// Real Settings + App i18n regression in Chromium (mocked Tauri IPC, no upstream network):
//   1. Default locale is zh-CN (ignores navigator.language).
//   2. Desktop: switching to 繁體中文 / English updates UI and persists across reloads.
//   3. Android first-run agreement exposes a language picker before consent; ไทย / English
//      update the agreement and persist without accepting it.
//   4. Android mobile Settings exposes General, switches ไทย / English, and persists after reload.
//   5. Switching back to 简体中文 restores Simplified Chinese cleanly.
import assert from "node:assert/strict";
import { access } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";
import { allocLoopbackPort } from "./fixtures/vite-port.mjs";
import { chromium } from "playwright-core";
import { installFixture } from "./fixtures/app-ui.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
let executablePath = process.env.BROWSER_EXECUTABLE;
if (!executablePath) {
  for (const candidate of ["/usr/bin/google-chrome", "/usr/bin/chromium", "/usr/bin/chromium-browser"]) {
    if (await access(candidate).then(() => true, () => false)) { executablePath = candidate; break; }
  }
}

let vite, browser;
try {
  vite = await createServer({ root, server: { host: "127.0.0.1", port: await allocLoopbackPort(), strictPort: false, hmr: false } });
  await vite.listen();
  const origin = vite.resolvedUrls.local[0];
  browser = await chromium.launch({ headless: true, executablePath });
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, reducedMotion: "reduce" });
  const external = [];
  await context.route("**/*", (route) => {
    if (new URL(route.request().url()).origin === new URL(origin).origin) return route.continue();
    external.push(route.request().url());
    return route.abort();
  });
  await context.addInitScript(installFixture, { theme: "dark", titles: ["示例剧一"] });
  await context.addInitScript(() => {
    localStorage.setItem("hghubx_usage_agreement", JSON.stringify({
      version: "2026-11-15-v1", accepted: true, acceptedAt: "2026-11-15T00:00:00.000Z",
    }));
    window.__TAURI_EVENT_PLUGIN_INTERNALS__ ??= { unregisterListener() {} };
  });

  const page = await context.newPage();
  await page.goto(origin, { waitUntil: "domcontentloaded" });
  await page.locator(".hg-launch").waitFor({ state: "detached", timeout: 5000 }).catch(() => {});

  // 1. Default locale is zh-CN
  await page.getByRole("button", { name: "设置", exact: true }).waitFor();
  assert.equal(await page.evaluate(() => document.documentElement.lang), "zh-CN");
  assert.equal(await page.evaluate(() => localStorage.getItem("hghubx_locale")), null);

  // Switch languages within the same General section across reloads.
  await page.getByRole("button", { name: "设置", exact: true }).click();
  await page.getByRole("heading", { name: "设置", exact: true }).waitFor();
  const generalBtn = page.locator("#settings-title-general");
  if ((await generalBtn.getAttribute("aria-expanded")) !== "true") await generalBtn.click();

  // 2. Switch to 繁體中文
  await page.getByRole("button", { name: "繁體中文", exact: true }).click();
  await page.waitForFunction(() => document.documentElement.lang === "zh-Hant");
  await page.getByRole("heading", { name: "設定", exact: true }).waitFor();
  assert.equal(await page.evaluate(() => localStorage.getItem("hghubx_locale")), "zh-TW");

  // Reload and verify 繁體中文 persists
  await page.reload({ waitUntil: "domcontentloaded" });
  await page.locator(".hg-launch").waitFor({ state: "detached", timeout: 5000 }).catch(() => {});
  await page.waitForFunction(() => document.documentElement.lang === "zh-Hant");
  await page.getByRole("button", { name: "設定", exact: true }).click();
  await page.getByRole("heading", { name: "設定", exact: true }).waitFor();
  if ((await generalBtn.getAttribute("aria-expanded")) !== "true") await generalBtn.click();

  // 3. Switch to English
  await page.getByRole("button", { name: "English", exact: true }).click();
  await page.waitForFunction(() => document.documentElement.lang === "en");
  await page.getByRole("heading", { name: "Settings", exact: true }).waitFor();
  assert.equal(await page.evaluate(() => localStorage.getItem("hghubx_locale")), "en");

  // Reload and verify English persists
  await page.reload({ waitUntil: "domcontentloaded" });
  await page.locator(".hg-launch").waitFor({ state: "detached", timeout: 5000 }).catch(() => {});
  await page.waitForFunction(() => document.documentElement.lang === "en");
  await page.getByRole("button", { name: "Settings", exact: true }).click();
  await page.getByRole("heading", { name: "Settings", exact: true }).waitFor();
  if ((await generalBtn.getAttribute("aria-expanded")) !== "true") await generalBtn.click();

  // 4. Switch back to 简体中文
  await page.getByRole("button", { name: "简体中文", exact: true }).click();
  await page.waitForFunction(() => document.documentElement.lang === "zh-CN");
  await page.getByRole("heading", { name: "设置", exact: true }).waitFor();
  assert.equal(await page.evaluate(() => localStorage.getItem("hghubx_locale")), "zh-CN");
  assert.equal(external.length, 0, `Unexpected external requests: ${external.join(", ")}`);
  await context.close();

  // 5. Android first-run agreement: language must be selectable before the user accepts legal terms.
  const agreementContext = await browser.newContext({
    viewport: { width: 393, height: 873 }, deviceScaleFactor: 3, isMobile: true, hasTouch: true,
    userAgent: "Mozilla/5.0 (Linux; Android 14; Pixel 7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/125.0.0.0 Mobile Safari/537.36",
  });
  const agreementExternal = [];
  await agreementContext.route("**/*", (route) => {
    const requestUrl = new URL(route.request().url());
    if (requestUrl.origin === new URL(origin).origin || requestUrl.hostname.endsWith(".localhost")) return route.continue();
    agreementExternal.push(route.request().url());
    return route.abort();
  });
  await agreementContext.addInitScript(installFixture, { theme: "dark", titles: ["ตัวอย่างซีรีส์"] });
  await agreementContext.addInitScript(() => {
    window.__TAURI_EVENT_PLUGIN_INTERNALS__ ??= { unregisterListener() {} };
  });
  const agreementPage = await agreementContext.newPage();
  await agreementPage.goto(origin, { waitUntil: "domcontentloaded" });
  await agreementPage.locator(".hg-launch").waitFor({ state: "detached", timeout: 5000 }).catch(() => {});
  await agreementPage.getByRole("heading", { name: "使用条款与免责声明", exact: true }).waitFor();
  const agreementLanguage = agreementPage.locator(".hg-agreement-language select");
  assert.equal(await agreementLanguage.inputValue(), "zh-CN");
  assert.equal(await agreementPage.evaluate(() => localStorage.getItem("hghubx_usage_agreement")), null);

  await agreementLanguage.selectOption("th");
  await agreementPage.waitForFunction(() => document.documentElement.lang === "th");
  await agreementPage.getByRole("heading", { name: "ข้อกำหนดการใช้งานและข้อจำกัดความรับผิด", exact: true }).waitFor();
  assert.match(await agreementPage.locator(".hg-agreement-text").innerText(), /คุณต้องมีอายุอย่างน้อย 18 ปี/);
  assert.equal(await agreementPage.evaluate(() => localStorage.getItem("hghubx_locale")), "th");
  assert.equal(await agreementPage.evaluate(() => localStorage.getItem("hghubx_usage_agreement")), null, "Language selection must not accept the agreement");

  await agreementPage.reload({ waitUntil: "domcontentloaded" });
  await agreementPage.locator(".hg-launch").waitFor({ state: "detached", timeout: 5000 }).catch(() => {});
  await agreementPage.waitForFunction(() => document.documentElement.lang === "th");
  await agreementPage.getByRole("heading", { name: "ข้อกำหนดการใช้งานและข้อจำกัดความรับผิด", exact: true }).waitFor();
  await agreementPage.locator(".hg-agreement-language select").selectOption("en");
  await agreementPage.waitForFunction(() => document.documentElement.lang === "en");
  await agreementPage.getByRole("heading", { name: "Terms of Use & Disclaimer", exact: true }).waitFor();
  assert.equal(await agreementPage.evaluate(() => localStorage.getItem("hghubx_locale")), "en");
  assert.equal(await agreementPage.evaluate(() => localStorage.getItem("hghubx_usage_agreement")), null, "Switching language must not accept the agreement");
  await agreementPage.reload({ waitUntil: "domcontentloaded" });
  await agreementPage.locator(".hg-launch").waitFor({ state: "detached", timeout: 5000 }).catch(() => {});
  await agreementPage.waitForFunction(() => document.documentElement.lang === "en");
  await agreementPage.getByRole("heading", { name: "Terms of Use & Disclaimer", exact: true }).waitFor();
  assert.equal(agreementExternal.length, 0, `Unexpected agreement external requests: ${agreementExternal.join(", ")}`);
  await agreementContext.close();

  // 6. Android mobile: the language picker must be visible without manually expanding General.
  const mobileContext = await browser.newContext({
    viewport: { width: 393, height: 873 }, deviceScaleFactor: 3, isMobile: true, hasTouch: true,
    userAgent: "Mozilla/5.0 (Linux; Android 14; Pixel 7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/125.0.0.0 Mobile Safari/537.36",
  });
  const mobileExternal = [];
  await mobileContext.route("**/*", (route) => {
    const requestUrl = new URL(route.request().url());
    if (requestUrl.origin === new URL(origin).origin || requestUrl.hostname.endsWith(".localhost")) return route.continue();
    mobileExternal.push(route.request().url());
    return route.abort();
  });
  await mobileContext.addInitScript(installFixture, { theme: "dark", titles: ["ตัวอย่างซีรีส์"] });
  await mobileContext.addInitScript(() => {
    localStorage.setItem("hghubx_usage_agreement", JSON.stringify({
      version: "2026-11-15-v1", accepted: true, acceptedAt: "2026-11-15T00:00:00.000Z",
    }));
    window.__TAURI_EVENT_PLUGIN_INTERNALS__ ??= { unregisterListener() {} };
  });

  const mobilePage = await mobileContext.newPage();
  await mobilePage.goto(origin, { waitUntil: "domcontentloaded" });
  await mobilePage.locator(".hg-launch").waitFor({ state: "detached", timeout: 5000 }).catch(() => {});
  await mobilePage.locator(".ios-mobile-nav").getByRole("button", { name: "我的", exact: true }).click();
  const mobileSettingsButton = mobilePage.locator('[aria-label="设置"]');
  await mobileSettingsButton.waitFor();
  await mobileSettingsButton.click();
  await mobilePage.getByRole("heading", { name: "设置", exact: true }).waitFor();
  const mobileGeneral = mobilePage.locator("#settings-title-general");
  assert.equal(await mobileGeneral.getAttribute("aria-expanded"), "true", "Android Settings must expose General by default");

  // Switch to Thai and verify the live UI + persisted locale.
  await mobilePage.getByRole("button", { name: "ไทย", exact: true }).click();
  await mobilePage.waitForFunction(() => document.documentElement.lang === "th");
  await mobilePage.getByRole("heading", { name: "การตั้งค่า", exact: true }).waitFor();
  assert.equal(await mobilePage.evaluate(() => localStorage.getItem("hghubx_locale")), "th");

  // Reload, re-enter Settings through the translated Android navigation, and verify Thai persists.
  await mobilePage.reload({ waitUntil: "domcontentloaded" });
  await mobilePage.locator(".hg-launch").waitFor({ state: "detached", timeout: 5000 }).catch(() => {});
  await mobilePage.waitForFunction(() => document.documentElement.lang === "th");
  await mobilePage.locator(".ios-mobile-nav").getByRole("button", { name: "โปรไฟล์", exact: true }).click();
  await mobilePage.locator('[aria-label="การตั้งค่า"]').click();
  await mobilePage.getByRole("heading", { name: "การตั้งค่า", exact: true }).waitFor();
  assert.equal(await mobilePage.locator("#settings-title-general").getAttribute("aria-expanded"), "true");

  // Switch to English, then reload and verify the English mobile Settings entry remains usable.
  await mobilePage.getByRole("button", { name: "English", exact: true }).click();
  await mobilePage.waitForFunction(() => document.documentElement.lang === "en");
  await mobilePage.getByRole("heading", { name: "Settings", exact: true }).waitFor();
  assert.equal(await mobilePage.evaluate(() => localStorage.getItem("hghubx_locale")), "en");
  await mobilePage.reload({ waitUntil: "domcontentloaded" });
  await mobilePage.locator(".hg-launch").waitFor({ state: "detached", timeout: 5000 }).catch(() => {});
  await mobilePage.waitForFunction(() => document.documentElement.lang === "en");
  await mobilePage.locator(".ios-mobile-nav").getByRole("button", { name: "Profile", exact: true }).click();
  await mobilePage.locator('[aria-label="Settings"]').click();
  await mobilePage.getByRole("heading", { name: "Settings", exact: true }).waitFor();
  assert.equal(await mobilePage.locator("#settings-title-general").getAttribute("aria-expanded"), "true");
  assert.equal(await mobilePage.getByRole("button", { name: "English", exact: true }).getAttribute("aria-pressed"), "true");
  assert.equal(mobileExternal.length, 0, `Unexpected mobile external requests: ${mobileExternal.join(", ")}`);
  await mobileContext.close();

  console.log("PASS: desktop locales; Android first-run agreement ไทย/en picker without consent; Android Settings switching and persistence across reload");
} finally {
  if (browser) await browser.close();
  if (vite) await vite.close();
}
