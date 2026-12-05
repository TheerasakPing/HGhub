import { useEffect, useMemo, useState } from "react";
import { api, type SourceDirectoryCatalog, type SourceDirectoryEntry } from "../../shared/api/api";
import { Button, Input, Surface } from "../../shared/ui/ios/controls";
import { tr } from "../../shared/i18n";

const DIRECTORY_STORAGE_KEY = "hghubx_source_directories_v1";
const MAX_DIRECTORIES = 10;

type DirectoryState = {
  url: string;
  catalog: SourceDirectoryCatalog | null;
  busy: boolean;
  error: string;
};

function readSavedDirectories(): DirectoryState[] {
  try {
    const raw = localStorage.getItem(DIRECTORY_STORAGE_KEY);
    const values: unknown = raw ? JSON.parse(raw) : [];
    if (!Array.isArray(values)) return [];
    return values
      .filter((value): value is string => typeof value === "string" && value.startsWith("https://"))
      .slice(0, MAX_DIRECTORIES)
      .map((url) => ({ url, catalog: null, busy: false, error: "" }));
  } catch {
    return [];
  }
}

function persistDirectories(directories: DirectoryState[]) {
  try {
    localStorage.setItem(DIRECTORY_STORAGE_KEY, JSON.stringify(directories.map(({ url }) => url)));
  } catch {
    // Keep the directory available for this session even when storage is full or unavailable.
  }
}

function hostLabel(raw: string): string {
  try { return new URL(raw).host; } catch { return raw; }
}

function formatDirectoryError(error: unknown): string {
  return error instanceof Error ? error.message : String(error || tr("加载失败"));
}

export default function SourceCenter({
  onBack,
  onImport,
  allowUntrusted,
}: {
  onBack: () => void;
  onImport: (url: string) => void;
  allowUntrusted: boolean;
}) {
  const [directories, setDirectories] = useState<DirectoryState[]>(readSavedDirectories);
  const [draftUrl, setDraftUrl] = useState("");
  const [query, setQuery] = useState("");
  const [formError, setFormError] = useState("");
  const [adding, setAdding] = useState(false);

  const allEntries = useMemo(
    () => directories.flatMap((directory) => (directory.catalog?.sources ?? []).map((entry) => ({
      ...entry,
      directoryName: directory.catalog?.name ?? hostLabel(directory.url),
      directoryUrl: directory.url,
    }))),
    [directories],
  );
  const filteredEntries = useMemo(() => {
    const q = query.trim().toLocaleLowerCase();
    if (!q) return allEntries;
    return allEntries.filter((entry) => [
      entry.name, entry.description, entry.author, entry.category, entry.language, entry.id,
    ].some((value) => value.toLocaleLowerCase().includes(q)));
  }, [allEntries, query]);

  const updateDirectory = (url: string, patch: Partial<DirectoryState>) => {
    setDirectories((current) => {
      return current.map((directory) => directory.url === url ? { ...directory, ...patch } : directory);
    });
  };

  const loadDirectory = async (url: string) => {
    updateDirectory(url, { busy: true, error: "" });
    try {
      const catalog = await api.sourceDirectoryFetch(url);
      updateDirectory(url, { catalog, busy: false, error: "" });
    } catch (error) {
      updateDirectory(url, {
        busy: false,
        error: formatDirectoryError(error),
      });
    }
  };

  useEffect(() => {
    persistDirectories(directories);
  }, [directories]);

  useEffect(() => {
    // Refresh saved directories whenever the Source Center is opened.
    for (const directory of directories) void loadDirectory(directory.url);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const addDirectory = async () => {
    const url = draftUrl.trim();
    if (!url || adding) return;
    let parsed: URL;
    try {
      parsed = new URL(url);
      if (parsed.protocol !== "https:" || parsed.username || parsed.password) throw new Error();
    } catch {
      setFormError(tr("请输入不含账号密码的 HTTPS JSON 地址"));
      return;
    }
    if (!directories.some((directory) => directory.url === parsed.toString()) && directories.length >= MAX_DIRECTORIES) {
      setFormError(tr("最多保存 {0} 个目录", MAX_DIRECTORIES));
      return;
    }
    setAdding(true);
    setFormError("");
    try {
      const catalog = await api.sourceDirectoryFetch(parsed.toString());
      const next = [
        { url: parsed.toString(), catalog, busy: false, error: "" },
        ...directories.filter((directory) => directory.url !== parsed.toString()),
      ].slice(0, MAX_DIRECTORIES);
      setDirectories(next);
      setDraftUrl("");
    } catch (error) {
      setFormError(formatDirectoryError(error));
    } finally {
      setAdding(false);
    }
  };

  const removeDirectory = (url: string) => {
    setDirectories((current) => {
      const next = current.filter((directory) => directory.url !== url);
      return next;
    });
  };

  return (
    <div className="flex-1 min-h-0 scroll-y p-4 space-y-4">
      <Surface className="rounded-(--r-md) bg-s2 p-3.5 space-y-2.5">
        <div className="flex items-center justify-between gap-2">
          <div className="min-w-0">
            <div className="text-[14px] font-semibold text-on">{tr("添加 Source 目录")}</div>
            <p className="text-[12px] text-mut mt-1">{tr("通过 HTTPS 连接社区目录，在应用内查找并导入 Source")}</p>
          </div>
          <span className="shrink-0 text-[11px] px-2 py-1 rounded bg-s3 text-mut">v1</span>
        </div>
        <Input
          value={draftUrl}
          onChange={(event) => { setDraftUrl(event.target.value); setFormError(""); }}
          placeholder="https://example.org/hghubx-sources.json"
          type="url"
          className="w-full min-h-11 px-3 rounded-(--r-sm) bg-s3 text-[13px] text-on"
          aria-label={tr("Source Directory URL")}
        />
        {formError && <p role="alert" className="text-[12px] text-danger break-words">{formError}</p>}
        <Button variant="primary" disabled={!draftUrl.trim() || adding} onClick={() => void addDirectory()} className="w-full min-h-11 text-[13px]">
          {adding ? tr("正在验证目录…") : tr("添加并加载目录")}
        </Button>
        <p className="text-[11px] text-mut">{tr("仅支持 HTTPS、JSON schema v1、最多 100 个 Source，且软件包必须与目录位于同一 Origin")}</p>
      </Surface>

      {directories.length > 0 && (
        <section className="space-y-2">
          <div className="text-[12px] font-semibold text-dim px-1">{tr("已保存的目录")} ({directories.length})</div>
          {directories.map((directory) => (
            <Surface key={directory.url} className="rounded-(--r-md) bg-s2 p-3 space-y-2">
              <div className="min-w-0">
                <div className="text-[13px] font-semibold text-on truncate">
                  {directory.catalog?.name ?? hostLabel(directory.url)}
                </div>
                <div className="text-[11px] text-mut break-all">{directory.url}</div>
                {directory.catalog && (
                  <div className="text-[11px] text-mut mt-1">
                    {tr("{0} 个条目", directory.catalog.sources.length)}
                    {directory.catalog.description ? " · " + directory.catalog.description : ""}
                  </div>
                )}
                {directory.error && <p role="alert" className="text-[12px] text-danger mt-1">{directory.error}</p>}
              </div>
              <div className="flex gap-2">
                <Button variant="secondary" disabled={directory.busy} onClick={() => void loadDirectory(directory.url)} className="flex-1 min-h-10 text-[12px]">
                  {directory.busy ? tr("加载中…") : tr("刷新")}
                </Button>
                <Button variant="secondary" onClick={() => removeDirectory(directory.url)} className="min-h-10 px-3 text-[12px]">
                  {tr("删除")}
                </Button>
              </div>
            </Surface>
          ))}
        </section>
      )}

      <section className="space-y-2">
        <div className="flex items-center justify-between gap-2 px-1">
          <div className="text-[12px] font-semibold text-dim">{tr("搜索 Source")}</div>
          <span className="text-[11px] text-mut">{filteredEntries.length}/{allEntries.length}</span>
        </div>
        <Input
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          placeholder={tr("名称、分类或开发者…")}
          className="w-full min-h-11 px-3 rounded-(--r-sm) bg-s2 text-[13px] text-on"
          aria-label={tr("搜索 Source")}
        />
        {filteredEntries.length ? filteredEntries.map((entry) => (
          <DirectorySourceCard
            key={entry.directoryUrl + ":" + entry.id}
            entry={entry}
            directoryName={entry.directoryName}
            onImport={() => onImport(entry.packageUrl)}
            allowUntrusted={allowUntrusted}
          />
        )) : (
          <Surface className="rounded-(--r-md) bg-s2 p-4 text-center space-y-2">
            <div className="text-[13px] font-medium text-on">{tr("目录中暂无 Source")}</div>
            <p className="text-[12px] text-mut">{tr("添加你信任的 Source Directory URL，或查看格式指南来创建自己的目录")}</p>
            <a className="inline-block text-[12px] text-primary underline underline-offset-2" href="https://github.com/zxsos/HGhubX/tree/main/docs/source-plugins" target="_blank" rel="noreferrer">
              {tr("Source 开发指南")}
            </a>
          </Surface>
        )}
      </section>

      <Surface className="rounded-(--r-md) bg-s2 p-3.5 space-y-1.5">
        <div className="text-[12px] font-semibold text-on">{tr("Source 安全")}</div>
        <p className="text-[12px] text-mut">{tr("目录信息是管理员提供的元数据，不是安全认证。安装前应用仍会验证软件包签名")}</p>
        <p className="text-[12px] text-mut">{tr("自签名只能验证文件完整性，不能证明发布者身份")}</p>
        {!allowUntrusted && <p className="text-[12px] text-amber-400">{tr("严格模式已启用：仅允许与应用内置信任发布者密钥匹配的软件包")}</p>}
      </Surface>

      <div className="flex justify-end">
        <Button variant="secondary" onClick={onBack} className="min-h-11 px-5 text-[13px]">{tr("返回 Source 管理")}</Button>
      </div>
    </div>
  );
}

function DirectorySourceCard({
  entry,
  directoryName,
  onImport,
  allowUntrusted,
}: {
  entry: SourceDirectoryEntry;
  directoryName: string;
  onImport: () => void;
  allowUntrusted: boolean;
}) {
  return (
    <Surface className="rounded-(--r-md) bg-s2 p-3.5 space-y-2">
      <div className="flex items-start justify-between gap-2">
        <div className="min-w-0">
          <div className="text-[14px] font-semibold text-on break-words">{entry.name}</div>
          <div className="text-[11px] text-mut mt-0.5">{entry.author || tr("未填写开发者")}{entry.version ? " · v" + entry.version : ""}</div>
        </div>
        <span className="shrink-0 text-[10px] px-1.5 py-1 rounded bg-s3 text-mut">{entry.category || tr("通用")}</span>
      </div>
      {entry.description && <p className="text-[12px] text-mut break-words">{entry.description}</p>}
      <div className="flex flex-wrap gap-1.5">
        {entry.language && <span className="text-[10px] rounded bg-s3 px-1.5 py-1 text-mut">{entry.language}</span>}
        {entry.license && <span className="text-[10px] rounded bg-s3 px-1.5 py-1 text-mut">{entry.license}</span>}
        <span className="text-[10px] rounded bg-s3 px-1.5 py-1 text-mut">{directoryName}</span>
        {entry.publisherKeyFingerprint && (
          <span className="text-[10px] rounded bg-amber-500/10 px-1.5 py-1 text-amber-400">{tr("目录声明了 Fingerprint")}</span>
        )}
      </div>
      <div className="flex items-center gap-2">
        {entry.homepageUrl && (
          <a className="text-[11px] text-primary underline underline-offset-2 truncate" href={entry.homepageUrl} target="_blank" rel="noreferrer">
            {tr("项目主页")}
          </a>
        )}
        <span className="flex-1" />
        <Button variant="primary" onClick={onImport} className="min-h-10 px-4 text-[12px]">
          {tr("导入 Source")}
        </Button>
      </div>
      {!allowUntrusted && <p className="text-[11px] text-amber-400">{tr("严格模式会在安装时检查 Trusted Publisher Key；目录声明的 Fingerprint 不会被视为已验证")}</p>}
    </Surface>
  );
}
