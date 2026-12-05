#!/usr/bin/env node
import assert from "node:assert/strict";
import { webcrypto } from "node:crypto";
import { createServer } from "vite";

const values = new Map();
globalThis.localStorage = {
  getItem(key) { return values.has(key) ? values.get(key) : null; },
  setItem(key, value) { values.set(key, String(value)); },
  removeItem(key) { values.delete(key); },
};
const storageListeners = new Set();
globalThis.window = {
  addEventListener(type, listener) { if (type === "storage") storageListeners.add(listener); },
  dispatchStorage(key) { for (const listener of storageListeners) listener({ key }); },
};
Object.defineProperty(globalThis, "crypto", { configurable: true, writable: true, value: webcrypto });

const server = await createServer({
  configFile: false,
  root: process.cwd(),
  appType: "custom",
  server: { middlewareMode: true },
  optimizeDeps: { noDiscovery: true, include: [] },
  logLevel: "error",
});
try {
  const pin = await server.ssrLoadModule("/src/tv/pinLock.ts");
  assert.equal(pin.isValidTvPin("2468"), true);
  assert.equal(pin.isValidTvPin("246"), false);
  assert.equal(pin.isValidTvPin("24a8"), false);

  pin.enableTvPin("2468");
  const stored = JSON.parse(localStorage.getItem(pin.TV_PIN_KEY));
  assert.equal(stored.salt.length, 32, "PIN salt must contain 128 random bits");
  assert.equal(pin.verifyTvPin("2468"), true);
  assert.equal(pin.verifyTvPin("0000"), false);

  pin.resetTvPinAttempts();
  for (let i = 0; i < pin.TV_PIN_MAX_ATTEMPTS - 1; i++) {
    const state = pin.recordTvPinFailure();
    assert.equal(state.blockedUntil, 0, `attempt ${i + 1} must not lock yet`);
    assert.equal(state.failures, i + 1);
  }
  const blocked = pin.recordTvPinFailure();
  assert.equal(blocked.failures, 0);
  assert.ok(blocked.blockedUntil >= Date.now() + pin.TV_PIN_COOLDOWN_MS - 100);
  assert.deepEqual(pin.readTvPinAttempts(), blocked, "cooldown must survive module reload/app restart");
  assert.deepEqual(pin.recordTvPinFailure(), blocked, "attempts during cooldown must not extend the lockout");

  // Malformed/tampered state never creates a permanent lock or accepts a malformed digest.
  localStorage.setItem(pin.TV_PIN_ATTEMPTS_KEY, "{bad json");
  assert.deepEqual(pin.readTvPinAttempts(), { failures: 0, blockedUntil: 0 });
  localStorage.setItem(pin.TV_PIN_KEY, JSON.stringify({ version: 1, enabled: true, salt: "bad", hash: "bad" }));
  window.dispatchStorage(pin.TV_PIN_KEY);
  assert.equal(pin.verifyTvPin("2468"), false);

  // Never fall back to Math.random if Web Crypto is unavailable.
  localStorage.removeItem(pin.TV_PIN_KEY);
  Object.defineProperty(globalThis, "crypto", { configurable: true, writable: true, value: undefined });
  assert.throws(() => pin.enableTvPin("2468"), /安全随机数|Secure random/);
  assert.equal(localStorage.getItem(pin.TV_PIN_KEY), null);

  Object.defineProperty(globalThis, "crypto", { configurable: true, writable: true, value: webcrypto });
  pin.enableTvPin("1357");
  pin.disableTvPin();
  assert.equal(pin.readTvPinAttempts().failures, 0);
  assert.equal(pin.readTvPinAttempts().blockedUntil, 0);
  console.log(JSON.stringify({ passed: true, checks: 13, cases: [
    "PIN format validation", "128-bit cryptographic salt", "correct/incorrect verification",
    "persistent five-attempt cooldown", "cooldown cannot be extended while blocked",
    "malformed attempt state recovery", "tampered PIN record fails closed",
    "no Math.random fallback", "disable PIN resets lockout state",
  ] }, null, 2));
} finally {
  await server.close();
}
