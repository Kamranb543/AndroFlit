import { useState, useEffect } from "react";
import { ShieldAlert, Trash2, Cpu, CheckCircle2, HardDrive, AlertCircle, Info, RefreshCw, XCircle } from "lucide-react";
import { useTheme } from "../ThemeContexts";

interface ToolchainStatus {
  androflit_dir: string;
  jdk_path: string;
  sdk_path: string;
  scrcpy_path: string;
  jdk_version: string;
  sdk_platforms: string[];
  cache_size_mb: number;
  adb_healthy: boolean;
  scrcpy_healthy: boolean;
  java_home_set: boolean;
  android_home_set: boolean;
  jdk_in_path: boolean;
  sdk_in_path: boolean;
  scrcpy_in_path: boolean;
}

interface SettingsTabProps {
  status: ToolchainStatus | null;
  onRefresh: () => Promise<void>;
  activeTask: "fixing_project" | "fixing_bundled" | "clearing" | "syncing" | null;
  onClearCache: () => void;
  onSyncPaths: () => void;
}

export default function SettingsTab({ status, onRefresh, activeTask, onClearCache, onSyncPaths }: SettingsTabProps) {
  const [isRefreshing, setIsRefreshing] = useState(false);
  const { theme, toggle } = useTheme();
  const isBusy = activeTask !== null;

  const handleRefresh = async () => {
    setIsRefreshing(true);
    await onRefresh();
    setIsRefreshing(false);
  };

  useEffect(() => {
    handleRefresh();
  }, []);

  const envVars = status
    ? [
        {
          name: "JAVA_HOME",
          description: "Java Development Kit installation path. Required by Gradle and Android SDK tools.",
          set: status.java_home_set,
        },
        {
          name: "ANDROID_HOME",
          description: "Android SDK root directory. Required by Flutter, React Native, and Android CLI tools.",
          set: status.android_home_set,
        },
        {
          name: "JDK bin → PATH",
          description: "JDK bin directory registered in system PATH. Required for java, javac, keytool commands.",
          set: status.jdk_in_path,
        },
        {
          name: "platform-tools → PATH",
          description: "ADB platform-tools directory registered in system PATH. Required for adb, fastboot commands.",
          set: status.sdk_in_path,
        },
        {
          name: "scrcpy → PATH",
          description: "Scrcpy directory registered in system PATH. Required for screen mirroring support.",
          set: status.scrcpy_in_path,
        },
      ]
    : [];

  return (
    <div className="flex-1 overflow-y-auto p-8 bg-slate-900 text-slate-100 space-y-8 select-none">
      {/* Header Panel */}
      <div className="p-4">
        {/* existing status UI … */}
        <div className="mt-6 flex items-center">
          <span className="mr-2">Theme:</span>
          <button
            className="px-3 py-1 rounded bg-gray-700 hover:bg-gray-600"
            onClick={toggle}
          >
            {theme === 'dark' ? 'Switch to Light' : 'Switch to Dark'}
          </button>
        </div>
      </div>
      <div className="flex items-center justify-between">
        <div>
          <h2 className="text-3xl font-extrabold tracking-tight text-white flex items-center gap-2">
            Toolchain Settings <Cpu className="w-6 h-6 text-cyan-400" />
          </h2>
          <p className="text-slate-400 text-sm mt-1">
            Monitor local `.androflit` cached binaries, inspect environmental paths, and manage local storage allocations.
          </p>
        </div>
        <button
          onClick={handleRefresh}
          disabled={isRefreshing || isBusy}
          className="p-3 rounded-xl border border-slate-800 bg-slate-950 text-slate-400 hover:text-white hover:border-slate-700 active:scale-95 transition-all flex items-center gap-2 disabled:opacity-50"
        >
          <RefreshCw className={`w-4 h-4 ${isRefreshing ? "animate-spin text-cyan-400" : ""}`} />
          <span className="text-xs font-bold uppercase tracking-wider">Reload</span>
        </button>
      </div>

      {status ? (
        <div className="grid grid-cols-1 lg:grid-cols-3 gap-8">
          {/* Main Info Columns */}
          <div className="lg:col-span-2 space-y-6">
            {/* Cache Storage Card */}
            <div className="p-6 rounded-2xl bg-slate-950 border border-slate-900 shadow-xl space-y-6">
              <h3 className="text-lg font-bold text-white flex items-center gap-2.5 border-b border-slate-900 pb-4">
                <HardDrive className="w-5 h-5 text-cyan-400" /> Local Storage Cache
              </h3>

              <div className="flex items-center justify-between">
                <div>
                  <h4 className="text-sm font-bold text-slate-300">Total Cache Size</h4>
                  <p className="text-slate-500 text-xs mt-1">Files downloaded inside ~/.androflit/ directory.</p>
                </div>
                <span className="text-2xl font-extrabold text-white font-mono bg-slate-900 border border-slate-800 px-4 py-2 rounded-2xl">
                  {status.cache_size_mb.toFixed(1)} MB
                </span>
              </div>

              {/* Cache clear block */}
              <div className="p-4 rounded-xl bg-rose-500/5 border border-rose-500/10 flex flex-col md:flex-row items-center justify-between gap-4">
                <div className="flex items-start gap-3">
                  <AlertCircle className="w-5 h-5 text-rose-400 shrink-0 mt-0.5" />
                  <div>
                    <h4 className="text-xs font-bold text-slate-200">Reset Local Toolchain</h4>
                    <p className="text-[10px] text-slate-400 mt-0.5 leading-normal">
                      Wiping cache deletes JDK, SDK tools, and <strong>removes JAVA_HOME, ANDROID_HOME</strong> env variables and <strong>cleans related PATH entries</strong>.
                    </p>
                  </div>
                </div>
                <button
                  onClick={onClearCache}
                  disabled={isBusy}
                  className="w-full md:w-auto px-4 py-2 rounded-lg bg-rose-500 hover:bg-rose-400 text-slate-950 font-bold active:scale-95 transition-transform flex items-center justify-center gap-2 text-xs disabled:opacity-40 disabled:pointer-events-none"
                >
                  {activeTask === "clearing" ? <RefreshCw className="w-4 h-4 animate-spin text-slate-950" /> : <Trash2 className="w-4 h-4 text-slate-950" />}
                  {activeTask === "clearing" ? "Clearing..." : "Clear Cache"}
                </button>
              </div>

              {/* Sync paths block */}
              <div className="p-4 rounded-xl bg-cyan-500/5 border border-cyan-500/10 flex flex-col md:flex-row items-center justify-between gap-4">
                <div className="flex items-start gap-3">
                  <Cpu className="w-5 h-5 text-cyan-400 shrink-0 mt-0.5" />
                  <div>
                    <h4 className="text-xs font-bold text-slate-200">Sync Environment Variables</h4>
                    <p className="text-[10px] text-slate-400 mt-0.5 leading-normal">
                      Write or repair your system PATH registry and variables (JAVA_HOME, ANDROID_HOME) permanently to Windows.
                    </p>
                  </div>
                </div>
                <button
                  onClick={onSyncPaths}
                  disabled={isBusy}
                  className="w-full md:w-auto px-4 py-2 rounded-lg bg-cyan-500 hover:bg-cyan-400 text-slate-950 font-bold active:scale-95 transition-transform flex items-center justify-center gap-2 text-xs disabled:opacity-40 disabled:pointer-events-none"
                >
                  {activeTask === "syncing" ? <RefreshCw className="w-4 h-4 animate-spin text-slate-950" /> : <CheckCircle2 className="w-4 h-4 text-slate-950" />}
                  {activeTask === "syncing" ? "Syncing..." : "Register Paths"}
                </button>
              </div>
            </div>

            {/* Environment Variables Checklist Card */}
            <div className="p-6 rounded-2xl bg-slate-950 border border-slate-900 shadow-xl space-y-6">
              <h3 className="text-lg font-bold text-white flex items-center gap-2.5 border-b border-slate-900 pb-4">
                <ShieldAlert className="w-5 h-5 text-indigo-400" /> Environment Variable Checklist
              </h3>
              <p className="text-xs text-slate-500">
                These environment variables must be registered in your Windows user registry for Flutter, React Native, and Android CLI tools to work correctly from any terminal.
              </p>

              <div className="space-y-3">
                {envVars.map((v, idx) => (
                  <div
                    key={idx}
                    className={`flex items-center justify-between p-4 rounded-xl border transition-all duration-300 ${
                      v.set
                        ? "bg-emerald-500/5 border-emerald-500/15"
                        : "bg-rose-500/5 border-rose-500/15"
                    }`}
                  >
                    <div className="flex items-start gap-3 flex-1">
                      {v.set ? (
                        <CheckCircle2 className="w-5 h-5 text-emerald-400 shrink-0 mt-0.5" />
                      ) : (
                        <XCircle className="w-5 h-5 text-rose-400 shrink-0 mt-0.5" />
                      )}
                      <div>
                        <h4 className="text-xs font-bold text-slate-200 font-mono">{v.name}</h4>
                        <p className="text-[10px] text-slate-500 mt-0.5 leading-normal">{v.description}</p>
                      </div>
                    </div>
                    <span
                      className={`text-[10px] font-bold uppercase px-2.5 py-1 rounded-full shrink-0 ${
                        v.set
                          ? "bg-emerald-500/10 text-emerald-400 border border-emerald-500/20"
                          : "bg-rose-500/10 text-rose-400 border border-rose-500/20"
                      }`}
                    >
                      {v.set ? "Registered" : "Missing"}
                    </span>
                  </div>
                ))}
              </div>

              {envVars.some((v) => !v.set) && (
                <div className="p-3 rounded-xl bg-amber-500/5 border border-amber-500/10 flex items-start gap-2">
                  <AlertCircle className="w-4 h-4 text-amber-400 shrink-0 mt-0.5" />
                  <p className="text-[10px] text-amber-300 leading-normal">
                    Some environment variables are missing. Click <strong>"Register Paths"</strong> above or run <strong>"Fix Project"</strong> on the Dashboard to automatically configure them.
                  </p>
                </div>
              )}
            </div>

            {/* Path Diagnostics Card */}
            <div className="p-6 rounded-2xl bg-slate-950 border border-slate-900 shadow-xl space-y-6">
              <h3 className="text-lg font-bold text-white flex items-center gap-2.5 border-b border-slate-900 pb-4">
                <Info className="w-5 h-5 text-indigo-400" /> Environment Path Mapping
              </h3>

              <div className="space-y-4 font-mono text-xs">
                {/* Cache folder path */}
                <div className="p-3 bg-slate-900/60 border border-slate-900/80 rounded-xl space-y-1">
                  <span className="text-[9px] font-bold text-slate-500 uppercase tracking-widest block">AndroFlit Directory</span>
                  <span className="text-slate-300 text-[10px] break-all">{status.androflit_dir}</span>
                </div>

                {/* JDK Path */}
                <div className="p-3 bg-slate-900/60 border border-slate-900/80 rounded-xl space-y-1">
                  <span className="text-[9px] font-bold text-slate-500 uppercase tracking-widest block">Active JDK Home</span>
                  <span className="text-slate-300 text-[10px] break-all">
                    {status.jdk_path || "Not installed (Download will trigger on project scan)"}
                  </span>
                </div>

                {/* SDK Path */}
                <div className="p-3 bg-slate-900/60 border border-slate-900/80 rounded-xl space-y-1">
                  <span className="text-[9px] font-bold text-slate-500 uppercase tracking-widest block">Android SDK Home</span>
                  <span className="text-slate-300 text-[10px] break-all">
                    {status.sdk_path || "Not installed (Download will trigger on project scan)"}
                  </span>
                </div>
              </div>
            </div>
          </div>

          {/* Right Info Column: Cache platform checklist */}
          <div className="space-y-6">
            <div className="p-6 rounded-2xl bg-slate-950 border border-slate-900 shadow-xl space-y-4">
              <h3 className="text-sm font-bold text-white uppercase tracking-wider pb-3 border-b border-slate-900">
                Cached SDK Platforms
              </h3>

              {status.sdk_platforms.length > 0 ? (
                <div className="space-y-3">
                  {status.sdk_platforms.map((platform, idx) => (
                    <div key={idx} className="flex items-center gap-2.5 p-3 rounded-xl bg-slate-900/40 border border-slate-900/80 text-xs">
                      <CheckCircle2 className="w-4 h-4 text-emerald-400 shrink-0" />
                      <span className="font-bold text-slate-300">Android API {platform}</span>
                    </div>
                  ))}
                </div>
              ) : (
                <div className="py-6 text-center text-slate-500 text-xs space-y-2">
                  <ShieldAlert className="w-8 h-8 mx-auto text-slate-600" />
                  <p>No SDK platforms currently cached. They will download dynamically when you scan a project.</p>
                </div>
              )}
            </div>
          </div>
        </div>
      ) : (
        <div className="flex flex-col items-center justify-center py-16">
          <RefreshCw className="w-8 h-8 text-cyan-400 animate-spin" />
        </div>
      )}
    </div>
  );
}
