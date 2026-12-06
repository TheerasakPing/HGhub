import zhCNPack from "../../../i18n/packs/zh-CN.json";

type Pack = { messages: Record<string, string> };
type LocalePack = { default: Pack };

const baseMessages = zhCNPack.messages as Record<string, string>;
let reverseBaseMap: Map<string, string> | null = null;

function findMessageKey(source: string): string | null {
  if (Object.prototype.hasOwnProperty.call(baseMessages, source)) return source;
  if (!reverseBaseMap) {
    reverseBaseMap = new Map();
    for (const [key, value] of Object.entries(baseMessages)) {
      if (!reverseBaseMap.has(value)) reverseBaseMap.set(value, key);
    }
  }
  return reverseBaseMap.get(source) ?? null;
}

/** Load the exact upstream semantic-key pack for a locale. */
export async function loadSemanticPack(locale: string): Promise<Record<string, string>> {
  let pack: LocalePack;
  switch (locale) {
    case "zh-TW":
      pack = await import("../../../i18n/packs/zh-TW.json") as LocalePack;
      break;
    case "en":
      pack = await import("../../../i18n/packs/en.json") as LocalePack;
      break;
    case "th":
      pack = await import("../../../i18n/packs/th.json") as LocalePack;
      break;
    default:
      return {};
  }
  return pack.default.messages;
}

/**
 * Bridge existing tr("简体原文") call sites to upstream semantic keys.
 * This lets the app migrate incrementally without silently changing unknown strings.
 */
export function resolveSemanticMessage(source: string, activeMessages: Record<string, string> | null): string | null {
  const key = findMessageKey(source);
  if (!key) return null;
  return activeMessages?.[key] ?? baseMessages[key] ?? null;
}
