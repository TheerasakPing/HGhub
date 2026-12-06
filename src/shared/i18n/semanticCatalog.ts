import zhCNPack from "../../../i18n/packs/zh-CN.json";

const baseMessages = zhCNPack.messages as Record<string, string>;
let reverseBaseMap: Map<string, string[]> | null = null;

function findMessageKeys(source: string): string[] {
  if (Object.prototype.hasOwnProperty.call(baseMessages, source)) return [source];
  if (!reverseBaseMap) {
    reverseBaseMap = new Map();
    for (const [key, value] of Object.entries(baseMessages)) {
      const keys = reverseBaseMap.get(value) ?? [];
      keys.push(key);
      reverseBaseMap.set(value, keys);
    }
  }
  return reverseBaseMap.get(source) ?? [];
}

/** Load the exact upstream semantic-key pack for a locale. */
export async function loadSemanticPack(locale: string): Promise<Record<string, string>> {
  switch (locale) {
    case "zh-TW":
      return (await import("../../../i18n/packs/zh-TW.json")).default.messages;
    case "en":
      return (await import("../../../i18n/packs/en.json")).default.messages;
    case "th":
      return (await import("../../../i18n/packs/th.json")).default.messages;
    default:
      return {};
  }
}

/**
 * Bridge existing tr("简体原文") calls to upstream semantic keys.
 * Duplicate source text is translated only when every candidate has the same
 * localized value; context-sensitive duplicates deliberately fall back to the
 * legacy dictionary until their call sites are migrated to explicit keys.
 */
export function resolveSemanticMessage(source: string, activeMessages: Record<string, string> | null): string | null {
  const keys = findMessageKeys(source);
  if (!keys.length) return null;
  const values = keys.map((key) => activeMessages?.[key] ?? baseMessages[key] ?? null);
  if (values.some((value) => value === null)) return null;
  const uniqueValues = new Set(values);
  return uniqueValues.size === 1 ? values[0] : null;
}
