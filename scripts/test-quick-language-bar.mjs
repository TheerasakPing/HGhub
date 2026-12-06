#!/usr/bin/env node
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const read = (path) => readFile(resolve(root, path), "utf8");
const [component, styles, storage, shell, thaiText] = await Promise.all([
  read("src/shared/ui/QuickLanguageBar.tsx"),
  read("src/styles/quick-language-bar.css"),
  read("src/shared/storage/storage.ts"),
  read("src/app/AcceptedApp.tsx"),
  read("i18n/packs/th.json"),
]);
const thai = JSON.parse(thaiText);

for (const symbol of [
  "downloadAndApplyLocale", "filterDownloadablePacks", "formatLocaleOptionSummary",
  "getLocaleIndexLetter", "getLocaleMeta", "isBuiltinLocale", "refreshLocaleRegistry",
  "setLocale", "tr", "useLocaleCatalog",
]) {
  assert.match(component, new RegExp("\\b" + symbol + "\\b"), `QuickLanguageBar missing ${symbol}`);
}
for (const icon of ["ICheck", "IChevronUp", "IClose", "IGlobe", "IRefresh"]) {
  assert.match(component, new RegExp("\\b" + icon + "\\b"), `QuickLanguageBar missing icon ${icon}`);
}
assert.match(component, /if \(!open\) return;[\\s\\S]*refreshLocaleRegistry\(false\)/, "Registry must be fetched lazily when the popover opens");
assert.match(component, /readLocaleBarDismissed|writeLocaleBarDismissed/, "Dismissal persistence must be wired");
assert.match(storage, /localeBarDismissed:\s*"hghubx_locale_bar_dismissed_v1"/, "Stable dismissal storage key missing");
assert.match(storage, /export function readLocaleBarDismissed/, "Dismissal read helper missing");
assert.match(storage, /export function writeLocaleBarDismissed/, "Dismissal write helper missing");
assert.match(shell, /<QuickLanguageBar surface="launch" suppressed=\{settingsOpen/, "QuickLanguageBar must be mounted in the pre-source shell and suppressed behind Settings");
assert.ok(styles.includes(".qlb-root"), "Quick language bar styles missing");
const keys = [...new Set([...component.matchAll(/\\btr\\("([^"]+)"/g)].map((match) => match[1]))];
const missing = keys.filter((key) => !(key in thai.messages));
assert.deepEqual(missing, [], "Thai semantic pack is missing QuickLanguageBar translations");
console.log(`QuickLanguageBar integration: PASS — ${keys.length} literal Thai translation keys, lazy registry loading, persisted dismissal, and pre-source shell mount.`);
