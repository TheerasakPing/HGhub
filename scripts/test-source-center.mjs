import assert from "node:assert/strict";
import { createHash } from "node:crypto";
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
  for (const candidate of [
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    "/usr/bin/google-chrome",
    "/usr/bin/chromium",
    "/usr/bin/chromium-browser",
    "/usr/local/bin/chromium",
  ]) {
    if (await access(candidate).then(() => true, () => false)) {
      executablePath = candidate;
      break;
    }
  }
}

let vite;
let browser;
try {
  vite = await createServer({ root, server: { host: "127.0.0.1", port: await allocLoopbackPort(), strictPort: false, hmr: false } });
  await vite.listen();
  const origin = vite.resolvedUrls.local[0];
  browser = await chromium.launch({ headless: true, executablePath });
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, reducedMotion: "reduce" });
  await context.route("**/*", (route) => (
    new URL(route.request().url()).origin === new URL(origin).origin ? route.continue() : route.abort()
  ));
  await context.addInitScript(installFixture, { theme: "dark", titles: ["Source Center fixture"] });
  await context.addInitScript(() => {
    localStorage.setItem("hghubx_usage_agreement", JSON.stringify({
      version: "2026-11-15-v1", accepted: true, acceptedAt: "2026-11-15T00:00:00.000Z",
    }));
    window.__TAURI_EVENT_PLUGIN_INTERNALS__ ??= { unregisterListener() {} };

    const originalInvoke = window.__TAURI_INTERNALS__.invoke.bind(window.__TAURI_INTERNALS__);
    let allowUntrusted = true;
    let directoryFetches = 0;
    let imports = 0;
    let directoryOffline = false;
    let trustedPublishers = [];
    window.__SOURCE_CENTER_FIXTURE__ = () => ({ allowUntrusted, directoryFetches, imports, trustedPublishers, directoryOffline });
    window.__SOURCE_CENTER_FIXTURE_OFFLINE = (offline) => { directoryOffline = offline; };

    window.__TAURI_INTERNALS__.invoke = async (command, args = {}) => {
      if (command === "source_state") {
        const state = await originalInvoke(command, args);
        return { ...state, allowUntrusted };
      }
      if (command === "source_set_allow_untrusted") {
        allowUntrusted = !!args.allow;
        const state = await originalInvoke("source_state", {});
        return { ...state, allowUntrusted };
      }
      if (command === "source_trusted_publishers") return trustedPublishers;
      if (command === "source_trust_publisher") {
        trustedPublishers = [...trustedPublishers, { id: args.id, name: args.name, fingerprint: args.expectedFingerprint, addedAt: Date.now() }];
        return trustedPublishers;
      }
      if (command === "source_untrust_publisher") {
        trustedPublishers = trustedPublishers.filter((publisher) => publisher.fingerprint !== args.fingerprint);
        return trustedPublishers;
      }
      if (command === "source_directory_fetch") {
        directoryFetches += 1;
        if (args.url !== "https://catalog.example.com/index.json") throw new Error("Unexpected directory URL");
        if (directoryOffline) throw new Error("fixture offline");
        return {
          schemaVersion: 1,
          name: "Example Public Directory",
          description: "Fixture directory used by the Source Center browser test",
          updatedAt: "2026-12-05T00:00:00Z",
          sources: [{
            id: "org.example.public-domain",
            name: "Public Domain Demo",
            description: "A fixture package entry",
            author: "Example Publisher",
            version: "1.0.0",
            category: "Public domain",
            language: "en",
            license: "CC0",
            packageUrl: "https://catalog.example.com/packages/public-domain.json",
            homepageUrl: "https://catalog.example.com",
            publisherKeyFingerprint: "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
          }],
        };
      }
      if (command === "source_resolve_import") {
        imports += 1;
        assert.equal(args.input, "https://catalog.example.com/packages/public-domain.json");
        return {
          kind: "imported",
          summary: {
            id: "org.example.public-domain",
            name: "Public Domain Demo",
            version: "1.0.0",
            previousVersion: null,
            description: "Fixture package",
            author: "Example Publisher",
            apiVersion: "1",
            runtimeKind: "quickjs",
            origins: ["https://catalog.example.com"],
            capabilities: {
              home: true, search: true,
              catalog: { categories: true, tags: true, rankings: false },
              detail: { episodes: true, related: false, comments: false },
              playback: { hls: true, mp4: true, subtitles: false },
              posts: false, account: false, lines: false,
            },
            updateUrls: [],
            signature: { status: "trusted", keyId: "fixture", fingerprint: "aa:bb" },
            installedAt: Date.now(),
            active: true,
          },
        };
      }
      return originalInvoke(command, args);
    };
  });

  const page = await context.newPage();
  await page.goto(origin, { waitUntil: "domcontentloaded" });
  await page.locator(".hg-launch").waitFor({ state: "detached", timeout: 5000 }).catch(() => {});
  await page.getByRole("button", { name: "设置", exact: true }).click();
  await page.getByRole("heading", { name: "设置", exact: true }).waitFor();
  await page.locator("#settings-title-sources").click();
  await page.locator("#settings-panel-sources").getByRole("button").first().click();

  // Discover and load a user-selected HTTPS directory.
  await page.getByRole("button", { name: "浏览 Source", exact: true }).click();
  await page.getByRole("heading", { name: "Source 中心", exact: true }).waitFor();
  await page.getByRole("textbox", { name: "Source Directory URL" }).fill("http://catalog.example.com/index.json");
  await page.getByRole("button", { name: "添加并加载目录", exact: true }).click();
  await page.getByRole("alert").getByText("请输入不含账号密码的 HTTPS JSON 地址").waitFor();
  assert.equal(await page.evaluate(() => window.__SOURCE_CENTER_FIXTURE__().directoryFetches), 0);

  await page.getByRole("textbox", { name: "Source Directory URL" }).fill("https://catalog.example.com/index.json");
  await page.getByRole("button", { name: "添加并加载目录", exact: true }).click();
  await page.getByText("Example Public Directory", { exact: true }).first().waitFor();
  await page.getByText("Public Domain Demo", { exact: true }).waitFor();
  // Publisher enrolment is explicit and the UI displays the locally pinned key separately from directory metadata.
  await page.getByRole("textbox", { name: "发布者 ID" }).fill("example-publisher");
  await page.getByRole("textbox", { name: "发布者名称" }).fill("Example Publisher");
  const publisherPublicKey = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";
  const expectedFingerprint = createHash("sha256").update(Buffer.from(publisherPublicKey, "base64url")).digest("hex");
  await page.getByRole("textbox", { name: "Ed25519 公钥（Base64URL）" }).fill(publisherPublicKey);
  await page.getByRole("textbox", { name: "独立核对的 Fingerprint SHA-256（64 位十六进制，可带冒号）" }).fill(expectedFingerprint);
  await page.getByRole("button", { name: "添加为可信发布者" }).click();
  await page.getByText("Example Publisher", { exact: true }).last().waitFor();
  assert.equal(await page.evaluate(() => window.__SOURCE_CENTER_FIXTURE__().trustedPublishers.length), 1);

  // Retain the last known-good directory when the network fails; the user can keep browsing its cache.
  await page.evaluate(() => window.__SOURCE_CENTER_FIXTURE_OFFLINE(true));
  await page.getByRole("button", { name: "刷新", exact: true }).click();
  await page.getByText("同步失败，当前仍显示已保存的本地目录缓存").waitFor();
  await page.getByText("Public Domain Demo", { exact: true }).waitFor();
  assert.equal(await page.evaluate(() => localStorage.getItem("hghubx_source_directories_v1")), '["https://catalog.example.com/index.json"]');
  const cache = JSON.parse(await page.evaluate(() => localStorage.getItem("hghubx_source_directory_cache_v1")));
  assert.equal(cache["https://catalog.example.com/index.json"].catalog.name, "Example Public Directory");

  // Import closes the Source Center panel, so hand-off is the final Source Center interaction.
  await page.getByRole("button", { name: "导入 Source", exact: true }).click();
  await page.waitForFunction(() => window.__SOURCE_CENTER_FIXTURE__().imports === 1);

  // The persisted strict/untrusted policy must invoke the native setting and update its state.
  const trustSwitch = page.getByRole("switch", { name: "允许安装未受信任的 Source" });
  await trustSwitch.waitFor();
  assert.equal(await trustSwitch.getAttribute("aria-checked"), "true");
  await trustSwitch.click();
  await page.waitForFunction(() => window.__SOURCE_CENTER_FIXTURE__().allowUntrusted === false);
  assert.equal(await trustSwitch.getAttribute("aria-checked"), "false");

  await context.close();
  console.log("PASS: HTTPS directory validation, local catalog cache/offline fallback, publisher-key enrollment, package import hand-off, saved directory URL and source-trust policy toggle");
} finally {
  if (browser) await browser.close();
  if (vite) await vite.close();
}
