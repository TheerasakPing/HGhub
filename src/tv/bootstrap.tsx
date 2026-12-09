import { markStartupReady } from "../legacyRuntime";
import { useEffect } from "react";
import { createRoot } from "react-dom/client";
import StartupGate from "../app/startup/LaunchAnimation";
import { installPlaybackPageEvents } from "../shared/diagnostics/playbackDiagnostics";
import { installGlobalErrorListeners, scheduleBootDiagnostics } from "../shared/diagnostics/runtimeDiagnostics";
import { initLocale, useLocale } from "../shared/i18n";
import TvErrorBoundary from "./TvErrorBoundary";
import { installRemoteController, registerStartupBack } from "./remote";
import { installTvDisplay } from "./display";
import { TvProvider } from "./TvProvider";
import TvPinGate from "./TvPinGate";
import TvApp from "./TvApp";
import "./tv.css";
installRemoteController();
installTvDisplay();

document.documentElement.classList.remove("theme-light");
installPlaybackPageEvents();
installGlobalErrorListeners();
function TvStartup(){
  const locale = useLocale();
  // Mounting the gate is startup success; agreement acceptance can take minutes.
  useEffect(()=>{
    markStartupReady();
    return scheduleBootDiagnostics({ layout: false });
  },[]);
  useEffect(()=>{
    document.title = "HGhubX TV";
  },[locale]);
  return (
    <TvErrorBoundary name="tv-root">
      <StartupGate registerBack={registerStartupBack}><TvPinGate><TvProvider><TvApp/></TvProvider></TvPinGate></StartupGate>
    </TvErrorBoundary>
  );
}
// 等待首次语言包加载完成后再挂载 TV UI，避免启动首帧闪现简体中文。
void initLocale().catch((error) => {
  console.error("HGhubX TV locale initialization failed; continuing with the default locale.", error);
}).then(() => {
  createRoot(document.getElementById("root")!).render(<TvStartup/>);
});
