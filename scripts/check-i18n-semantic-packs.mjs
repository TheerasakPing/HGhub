#!/usr/bin/env node
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const readPack = async (locale) => JSON.parse(await readFile(resolve(root, "i18n", "packs", `${locale}.json`), "utf8"));
const locales = ["zh-CN", "zh-TW", "en", "th"];
const packs = Object.fromEntries(await Promise.all(locales.map(async (locale) => [locale, await readPack(locale)])));
const base = packs["zh-CN"];
assert.equal(base.schemaVersion, "hghubx-i18n-pack/v2", "Unexpected semantic pack schema");
assert.equal(base.locale, "zh-CN", "Base pack locale mismatch");
assert.ok(base.messages && typeof base.messages === "object" && !Array.isArray(base.messages), "Base messages must be an object");
const baseKeys = Object.keys(base.messages).sort();
assert.ok(baseKeys.length > 0, "Base semantic catalog is empty");

const placeholders = (value) => [...String(value).matchAll(/\{(\d+)\}/g)].map((match) => match[1]).sort().join(",");
for (const locale of locales) {
  const pack = packs[locale];
  assert.equal(pack.schemaVersion, base.schemaVersion, `${locale}: schema mismatch`);
  assert.equal(pack.locale, locale, `${locale}: locale metadata mismatch`);
  assert.ok(pack.messages && typeof pack.messages === "object" && !Array.isArray(pack.messages), `${locale}: messages must be an object`);
  const keys = Object.keys(pack.messages).sort();
  assert.deepEqual(keys, baseKeys, `${locale}: semantic key set differs from zh-CN`);
  for (const key of baseKeys) {
    const value = pack.messages[key];
    assert.equal(typeof value, "string", `${locale}.${key}: translation must be a string`);
    assert.ok(value.trim(), `${locale}.${key}: translation must not be empty`);
    assert.equal(placeholders(value), placeholders(base.messages[key]), `${locale}.${key}: placeholder mismatch`);
    if (locale === "th") {
      assert.doesNotMatch(value, /[\\u3400-\\u4DBF\\u4E00-\\u9FFF\\uF900-\\uFAFF]/u, `${locale}.${key}: Thai translation contains untranslated CJK text`);
    }
  }
}
assert.equal(packs.th.author, "@TheerasakPing", "Thai pack author metadata changed unexpectedly");

const duplicateValues = new Map();
for (const [key, value] of Object.entries(base.messages)) {
  const keys = duplicateValues.get(value) ?? [];
  keys.push(key);
  duplicateValues.set(value, keys);
}
const duplicateGroups = [...duplicateValues.values()].filter((keys) => keys.length > 1);
console.log(`i18n semantic packs: PASS — ${baseKeys.length} keys across ${locales.join(", ")}; placeholders match.`);

for (const locale of locales) {
  let safeGroups = 0;
  let ambiguousGroups = 0;
  for (const keys of duplicateGroups) {
    const localizedValues = new Set(keys.map((key) => packs[locale].messages[key] ?? base.messages[key]));
    if (localizedValues.size === 1) {
      safeGroups += 1;
      assert.equal([...localizedValues][0], packs[locale].messages[keys[0]] ?? base.messages[keys[0]]);
    } else {
      ambiguousGroups += 1;
    }
  }
  console.log(`semantic bridge ${locale}: ${safeGroups} duplicate groups resolve safely; ${ambiguousGroups} remain context-ambiguous and must use the legacy fallback.`);
}
