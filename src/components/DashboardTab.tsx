import React, { useState, useEffect } from "react";
import { FolderOpen, Play, CheckCircle2, XCircle, AlertTriangle, Terminal, Loader2, RefreshCw, Sparkles } from "lucide-react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

interface ProjectHealth {
  project_type: string;
  has_android_folder: boolean;
  compile_sdk: number | null;
  target_sdk: number | null;
  gradle_version: string | null;
  required_jdk: number;
  jdk_healthy: boolean;
  sdk_healthy: boolean;
  adb_healthy: boolean;
  scrcpy_healthy: boolean;
  missing_tools: string[];
  sdk_platform_path: string | null;
}

interface DashboardTabProps {
  projectPath: string;
  setProjectPath: (path: string) => void;
  health: ProjectHealth | null;
  setHealth: (health: ProjectHealth | null) => void;
  onScan: (path: string) => Promise<void>;
  fixLogs: string[];
  setFixLogs: React.Dispatch<React.SetStateAction<string[]>>;
  fixProgress: number;
  fixStatus: string;
  setFixProgress: (val: number) => void;
  setFixStatus: (val: string) => void;
  activeTask: "fixing_project" | "fixing_bundled" | "clearing" | "syncing" | null;
  setActiveTask: (task: "fixing_project" | "fixing_bundled" | "clearing" | "syncing" | null) => void;
}

function getAndroidCodename(api: number): string {
  const names: Record<number, string> = {
    34: "Android 14 (Upside Down Cake)", 33: "Android 13 (Tiramisu)",
    32: "Android 12L", 31: "Android 12", 30: "Android 11",
    29: "Android 10", 28: "Pie", 27: "Oreo MR1", 26: "Oreo",
  };
  return names[api] ?? `API ${api}`;
}

export default function DashboardTab({
  projectPath,
  setProjectPath,
  health,
  onScan,
  fixLogs,
  setFixLogs,
  fixProgress,
  fixStatus,
  setFixProgress,
  setFixStatus,
  activeTask,
  setActiveTask
}: DashboardTabProps) {
  const [isScanning, setIsScanning] = useState(false);
  const isFixing = activeTask === "fixing_project";
  const isBusy = activeTask !== null;
  const [networkError, setNetworkError] = useState(false);
  const [completedPackages, setCompletedPackages] = useState<Set<string>>(new Set());
  const [activeImportTool, setActiveImportTool] = useState<string | null>(null);

  // Close active dropdown when clicking outside
  useEffect(() => {
    const handleOutsideClick = () => {
      setActiveImportTool(null);
    };
    document.addEventListener("click", handleOutsideClick);
    return () => document.removeEventListener("click", handleOutsideClick);
  }, []);

  const handleImportTool = async (toolType: string, type: "zip" | "folder") => {
    try {
      const selected: string | null = await invoke(type === "zip" ? "select_file" : "select_directory");
      if (!selected) return;

      setActiveTask("fixing_project");
      setFixProgress(15);
      setFixStatus(`Importing ${toolType} from local ${type}...`);
      setFixLogs(prev => [...prev, `Importing ${toolType} from: ${selected}`]);

      const result: string = await invoke("import_tool_from_path", { toolType, filePath: selected });
      
      setFixLogs(prev => [...prev, `SUCCESS: ${result}`, "💡 Note: Environment paths updated. If using tools outside of AndroFlit, please restart your IDE or terminal."]);
      setFixProgress(100);
      setFixStatus("Import complete!");
      
      setCompletedPackages(prev => new Set([...prev, toolType]));

      if (projectPath) {
        await onScan(projectPath);
      }
    } catch (err: any) {
      setFixLogs(prev => [...prev, `[ERROR] Import failed: ${err.toString()}`]);
      setFixStatus("Import failed");
    } finally {
      setActiveTask(null);
    }
  };

  // Listen to per-package completion events for real-time checklist updates
  useEffect(() => {
    const unlisten = listen<{ package: string }>("package-complete", (event) => {
      setCompletedPackages(prev => new Set([...prev, event.payload.package]));
    });
    return () => { unlisten.then(f => f()); };
  }, []);

  const handleSelectFolder = async () => {
    try {
      const selected: string | null = await invoke("select_directory");
      if (selected) {
        setProjectPath(selected);
        setIsScanning(true);
        await onScan(selected);
        setIsScanning(false);
      }
    } catch (err) {
      console.error("Failed to select directory:", err);
      setIsScanning(false);
    }
  };

  const handleFixProject = async () => {
    if (!projectPath) return;
    setActiveTask("fixing_project");
    setNetworkError(false);
    setFixLogs(["Starting environment auto-repair system...", "Initializing AndroFlit cache directory..."]);
    setFixProgress(5);
    setFixStatus("Preparing toolchain downloader...");

    try {
      const result: string = await invoke("fix_project", { path: projectPath });
      setFixLogs(prev => [...prev, result, "✅ Auto-repair complete! Project is now healthy and ready."]);
      setFixProgress(100);
      setFixStatus("All tools ready!");
      await onScan(projectPath);
    } catch (err: any) {
      const errStr = err.toString();
      const isNetwork = errStr.includes("NETWORK_ERROR") || errStr.includes("connection") || errStr.includes("os error");
      setNetworkError(isNetwork);
      setFixLogs(prev => [...prev, `[ERROR] ${isNetwork ? "Network connection lost!" : "Fix failed"}: ${errStr}`]);
      setFixStatus(isNetwork ? "Connection lost. Resume when ready." : "Fix failed. See log.");
    } finally {
      setActiveTask(null);
    }
  };

  const handleCancelFix = async () => {
    try {
      await invoke("cancel_fix");
      setFixLogs(prev => [...prev, "[WARNING] Abort signal sent. Canceling operations..."]);
      setFixStatus("Canceling...");
    } catch (err) {
      console.error("Failed to cancel fix", err);
    }
  };

  return (
    <div className="flex-1 overflow-y-auto p-8 bg-slate-900 text-slate-100 space-y-8 select-none">
      {/* Header Panel */}
      <div className="flex items-center justify-between">
        <div>
          <h2 className="text-3xl font-extrabold tracking-tight text-white flex items-center gap-2">
            Workspace Dashboard <Sparkles className="w-6 h-6 text-cyan-400 fill-cyan-400/20" />
          </h2>
          <p className="text-slate-400 text-sm mt-1">
            Open your React Native or Flutter project to scan, configure, and repair development dependencies.
          </p>
        </div>
      </div>

      {/* Directory Select Bar */}
      <div className="p-6 rounded-2xl bg-slate-950 border border-slate-900 shadow-xl flex flex-col md:flex-row items-center gap-4">
        <div className="flex-1 w-full">
          <label className="text-xs font-bold text-slate-500 uppercase tracking-wider block mb-2">
            Selected Project Folder
          </label>
          <div className="relative">
            <input
              type="text"
              readOnly
              value={projectPath || "No project loaded. Click 'Browse' to open a folder..."}
              className="w-full bg-slate-900 border border-slate-800 rounded-xl px-4 py-3 text-sm text-slate-300 font-mono focus:outline-none"
            />
          </div>
        </div>
        <button
          onClick={handleSelectFolder}
          disabled={isScanning || isBusy}
          className="w-full md:w-auto mt-6 md:mt-0 px-6 py-3 rounded-xl bg-gradient-to-r from-cyan-500 to-indigo-500 hover:from-cyan-400 hover:to-indigo-400 text-slate-950 font-bold flex items-center justify-center gap-2 shadow-lg shadow-cyan-500/10 active:scale-95 transition-transform duration-100 disabled:opacity-50"
        >
          <FolderOpen className="w-5 h-5" />
          Browse Folder
        </button>
      </div>

      {isScanning && (
        <div className="flex flex-col items-center justify-center py-16 space-y-4">
          <Loader2 className="w-12 h-12 text-cyan-400 animate-spin" />
          <p className="text-slate-400 font-medium">Scanning project configuration files...</p>
        </div>
      )}

      {/* Scan Results Layout */}
      {!isScanning && health && (
        <div className="grid grid-cols-1 lg:grid-cols-3 gap-8">
          {health.project_type === "Unknown" ? (
            <div className="lg:col-span-3 p-8 rounded-2xl bg-slate-950 border border-slate-900 shadow-xl flex flex-col items-center justify-center text-center space-y-4 min-h-[300px]">
              <AlertTriangle className="w-12 h-12 text-amber-400" />
              <h3 className="text-xl font-bold text-white">No Supported Project Detected</h3>
              <p className="text-slate-400 text-sm max-w-md">
                We couldn't detect a React Native, Flutter, or Native Android project in this folder. Please make sure you have selected the root folder of your project.
              </p>
            </div>
          ) : (
            <>
              {/* Health Overview Card */}
              <div className="lg:col-span-2 space-y-6">
                <div className="p-6 rounded-2xl bg-slate-950 border border-slate-900 shadow-xl space-y-6">
                  <h3 className="text-lg font-bold text-white flex items-center justify-between border-b border-slate-900 pb-4">
                    <span>Configuration Checklist</span>
                    <span className="text-xs px-3 py-1 rounded-full bg-slate-900 border border-slate-800 text-slate-400 font-mono uppercase">
                      {health.project_type === "ReactNative" ? "React Native" : health.project_type === "Flutter" ? "Flutter" : "Native Android"}
                    </span>
                  </h3>

                  {/* Status List */}
                  <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                    {/* JDK Status */}
                    <div className="p-4 rounded-xl bg-slate-900/50 border border-slate-900 flex items-center justify-between">
                      <div>
                        <span className="text-[10px] font-bold text-slate-500 uppercase tracking-widest">Required Java Runtime</span>
                        <h5 className="text-sm font-bold text-slate-200 mt-0.5">OpenJDK {health.required_jdk}</h5>
                      </div>
                      {health.jdk_healthy ? (
                        <CheckCircle2 className="w-6 h-6 text-emerald-400 shrink-0" />
                      ) : (
                        <AlertTriangle className="w-6 h-6 text-amber-400 shrink-0" />
                      )}
                    </div>

                    {/* Android SDK Status */}
                    <div className="p-4 rounded-xl bg-slate-900/50 border border-slate-900 flex items-center justify-between">
                      <div>
                        <span className="text-[10px] font-bold text-slate-500 uppercase tracking-widest">Android SDK Compile</span>
                        <h5 className="text-sm font-bold text-slate-200 mt-0.5">
                          {health.compile_sdk ? `API Level ${health.compile_sdk}` : "Unknown"}
                        </h5>
                      </div>
                      {health.sdk_healthy ? (
                        <CheckCircle2 className="w-6 h-6 text-emerald-400 shrink-0" />
                      ) : (
                        <XCircle className="w-6 h-6 text-rose-400 shrink-0" />
                      )}
                    </div>

                    {/* ADB Status */}
                    <div className="p-4 rounded-xl bg-slate-900/50 border border-slate-900 flex items-center justify-between">
                      <div>
                        <span className="text-[10px] font-bold text-slate-500 uppercase tracking-widest">USB Debugger Engine</span>
                        <h5 className="text-sm font-bold text-slate-200 mt-0.5">Android ADB CLI</h5>
                      </div>
                      {health.adb_healthy ? (
                        <CheckCircle2 className="w-6 h-6 text-emerald-400 shrink-0" />
                      ) : (
                        <XCircle className="w-6 h-6 text-rose-400 shrink-0" />
                      )}
                    </div>

                    {/* scrcpy Status */}
                    <div className="p-4 rounded-xl bg-slate-900/50 border border-slate-900 flex items-center justify-between">
                      <div>
                        <span className="text-[10px] font-bold text-slate-500 uppercase tracking-widest">Screen Mirroring Tool</span>
                        <h5 className="text-sm font-bold text-slate-200 mt-0.5">scrcpy Engine</h5>
                      </div>
                      {health.scrcpy_healthy ? (
                        <CheckCircle2 className="w-6 h-6 text-emerald-400 shrink-0" />
                      ) : (
                        <AlertTriangle className="w-6 h-6 text-amber-400 shrink-0" />
                      )}
                    </div>
                  </div>

                  {/* Fix Button Call to Action */}
                  {health.missing_tools.length > 0 ? (
                    <div className="p-4 rounded-xl bg-amber-500/5 border border-amber-500/10 flex flex-col md:flex-row items-center justify-between gap-4">
                      <div className="flex items-start gap-3">
                        <AlertTriangle className="w-5 h-5 text-amber-400 shrink-0 mt-0.5" />
                        <div>
                          <h4 className="text-xs font-bold text-slate-200">Missing Tools Detected</h4>
                          <p className="text-[10px] text-slate-400 mt-0.5 leading-normal">
                            Your mobile project has {health.missing_tools.length} unconfigured environments. Click "Fix Project" to auto-download and resolve.
                          </p>
                        </div>
                      </div>
                      <div className="flex items-center gap-2 flex-wrap">
                        <button
                          onClick={handleFixProject}
                          disabled={isBusy}
                          className={`px-5 py-2.5 rounded-lg font-bold active:scale-95 transition-transform flex items-center justify-center gap-2 shadow-lg ${networkError ? "bg-rose-500 hover:bg-rose-400 text-white shadow-rose-500/10" : "bg-amber-500 text-slate-950 hover:bg-amber-400 shadow-amber-500/10"}`}
                        >
                          {isFixing ? <Loader2 className="w-4 h-4 animate-spin" /> : networkError ? <RefreshCw className="w-4 h-4" /> : <Play className="w-4 h-4 fill-current" />}
                          {isFixing ? "Fixing..." : networkError ? "Try Again (Resume)" : "Fix Project"}
                        </button>
                        {isFixing && (
                          <button
                            onClick={handleCancelFix}
                            className="px-4 py-2 bg-slate-800 hover:bg-slate-700 text-slate-300 font-bold rounded-xl transition-all shadow-md flex items-center gap-2 border border-slate-700 hover:border-slate-500"
                          >
                            Abort
                          </button>
                        )}
                        {networkError && !isFixing && (
                          <span className="text-[10px] text-rose-400 font-mono">⚠ Connection lost — partially downloaded files are saved, click Try Again to resume</span>
                        )}
                      </div>
                    </div>
                  ) : (
                    <div className="p-4 rounded-xl bg-emerald-500/5 border border-emerald-500/10 flex items-center gap-3">
                      <CheckCircle2 className="w-5 h-5 text-emerald-400 shrink-0" />
                      <div>
                        <h4 className="text-xs font-bold text-slate-200">Environment Perfect!</h4>
                        <p className="text-[10px] text-slate-400 mt-0.5 leading-normal">
                          All dependencies, SDKs, and linkers match perfectly. You can run this project on any connected phone!
                        </p>
                      </div>
                    </div>
                  )}
                </div>

                {/* Auto Fix Progress Terminal Console */}
                {(isFixing || fixLogs.length > 0) && (
                  <div className="p-6 rounded-2xl bg-slate-950 border border-slate-900 shadow-xl space-y-4 font-mono">
                    <h3 className="text-xs font-bold text-slate-500 uppercase tracking-widest flex items-center gap-2 pb-3 border-b border-slate-900">
                      <Terminal className="w-4 h-4 text-cyan-400" /> Auto-Fix Active Terminal
                    </h3>

                    {/* Console Log Panel */}
                    <div className="bg-slate-900 border border-slate-800 rounded-xl p-4 h-48 overflow-y-auto text-xs text-slate-300 space-y-2 select-text">
                      {fixLogs.map((log, index) => (
                        <div key={index} className={log.includes("[ERROR]") ? "text-rose-400" : log.includes("SUCCESS") ? "text-emerald-400" : "text-slate-300"}>
                          <span className="text-slate-600 mr-2">&gt;</span>{log}
                        </div>
                      ))}
                    </div>

                    {isFixing && (
                      <div className="space-y-2">
                        <div className="flex items-center justify-between text-xs font-semibold text-slate-400">
                          <span>{fixStatus || "Fetching toolchains..."}</span>
                          <span>{Math.round(fixProgress || 0)}%</span>
                        </div>
                        <div className="h-2 w-full bg-slate-900 rounded-full overflow-hidden border border-slate-800">
                          <div
                            className="h-full bg-gradient-to-r from-cyan-500 to-indigo-500 transition-all duration-300"
                            style={{ width: `${fixProgress}%` }}
                          ></div>
                        </div>
                      </div>
                    )}
                  </div>
                )}
              </div>

              {/* Missing Info Panel */}
              <div className="space-y-6">
                <div className="p-6 rounded-2xl bg-slate-950 border border-slate-900 shadow-xl space-y-4">
                  <h3 className="text-sm font-bold text-white uppercase tracking-wider pb-3 border-b border-slate-900">
                    Diagnosed Requirements
                  </h3>

                  <div className="space-y-4">
                    {/* CompileSDK detail */}
                    <div>
                      <h6 className="text-[10px] font-bold text-slate-500 uppercase">Target SDK API</h6>
                      <p className="text-xs text-slate-300 mt-1 font-mono">
                        {health.compile_sdk ? `Android API ${health.compile_sdk} (${getAndroidCodename(health.compile_sdk)})` : "Not detected"}
                      </p>
                    </div>
                    {/* Gradle Wrapper detail */}
                    <div>
                      <h6 className="text-[10px] font-bold text-slate-500 uppercase">Gradle Engine</h6>
                      <p className="text-xs text-slate-300 mt-1 font-mono">
                        {health.gradle_version ? `v${health.gradle_version}` : "Not detected"}
                      </p>
                    </div>
                    {/* Required Action items */}
                    <div className="pt-4 border-t border-slate-900">
                      <h6 className="text-[10px] font-bold text-slate-500 uppercase mb-3">Toolchain Readiness</h6>
                      <ul className="space-y-3">
                        <li className="text-xs flex items-center justify-between">
                          <div className="flex items-center gap-2">
                            {(health.jdk_healthy || completedPackages.has("jdk")) ? <CheckCircle2 className="w-4 h-4 text-emerald-400" /> : isFixing ? <Loader2 className="w-3 h-3 text-cyan-400 animate-spin" /> : <AlertTriangle className="w-4 h-4 text-amber-400" />}
                            <span className={(health.jdk_healthy || completedPackages.has("jdk")) ? "text-slate-300" : "text-amber-400 font-medium"}>OpenJDK 17</span>
                          </div>
                          <div className="relative flex items-center gap-1.5">
                            {!(health.jdk_healthy || completedPackages.has("jdk")) && (
                              <>
                                <button
                                  onClick={(e) => { e.stopPropagation(); setActiveImportTool(activeImportTool === "jdk" ? null : "jdk"); }}
                                  title="Import JDK from PC"
                                  className="p-1 rounded bg-slate-800 hover:bg-slate-700 text-slate-400 hover:text-white transition-colors"
                                >
                                  <FolderOpen className="w-3.5 h-3.5" />
                                </button>
                                {activeImportTool === "jdk" && (
                                  <div className="absolute right-0 bottom-7 z-50 w-36 bg-slate-950 border border-slate-800 rounded-lg shadow-xl py-1 text-xs font-sans">
                                    <button
                                      onClick={() => handleImportTool("jdk", "zip")}
                                      className="w-full px-3 py-2 text-left hover:bg-slate-900 text-slate-300 hover:text-white"
                                    >
                                      Import ZIP file
                                    </button>
                                    <button
                                      onClick={() => handleImportTool("jdk", "folder")}
                                      className="w-full px-3 py-2 text-left hover:bg-slate-900 text-slate-300 hover:text-white"
                                    >
                                      Import Folder
                                    </button>
                                  </div>
                                )}
                              </>
                            )}
                            {(health.jdk_healthy || completedPackages.has("jdk")) ? <span className="text-[10px] text-emerald-400 font-bold uppercase">Installed</span> : <span className="text-[10px] text-amber-500 font-bold uppercase">Missing</span>}
                          </div>
                        </li>
                        <li className="text-xs flex items-center justify-between">
                          <div className="flex items-center gap-2">
                            {(health.sdk_healthy || completedPackages.has("sdk_tools")) ? <CheckCircle2 className="w-4 h-4 text-emerald-400" /> : isFixing ? <Loader2 className="w-3 h-3 text-cyan-400 animate-spin" /> : <AlertTriangle className="w-4 h-4 text-amber-400" />}
                            <span className={(health.sdk_healthy || completedPackages.has("sdk_tools")) ? "text-slate-300" : "text-amber-400 font-medium"}>SDK Cmdline Tools</span>
                          </div>
                          <div className="relative flex items-center gap-1.5">
                            {!(health.sdk_healthy || completedPackages.has("sdk_tools")) && (
                              <>
                                <button
                                  onClick={(e) => { e.stopPropagation(); setActiveImportTool(activeImportTool === "sdk_tools" ? null : "sdk_tools"); }}
                                  title="Import SDK Tools from PC"
                                  className="p-1 rounded bg-slate-800 hover:bg-slate-700 text-slate-400 hover:text-white transition-colors"
                                >
                                  <FolderOpen className="w-3.5 h-3.5" />
                                </button>
                                {activeImportTool === "sdk_tools" && (
                                  <div className="absolute right-0 bottom-7 z-50 w-36 bg-slate-950 border border-slate-800 rounded-lg shadow-xl py-1 text-xs font-sans">
                                    <button
                                      onClick={() => handleImportTool("sdk_tools", "zip")}
                                      className="w-full px-3 py-2 text-left hover:bg-slate-900 text-slate-300 hover:text-white"
                                    >
                                      Import ZIP file
                                    </button>
                                    <button
                                      onClick={() => handleImportTool("sdk_tools", "folder")}
                                      className="w-full px-3 py-2 text-left hover:bg-slate-900 text-slate-300 hover:text-white"
                                    >
                                      Import Folder
                                    </button>
                                  </div>
                                )}
                              </>
                            )}
                            {(health.sdk_healthy || completedPackages.has("sdk_tools")) ? <span className="text-[10px] text-emerald-400 font-bold uppercase">Installed</span> : <span className="text-[10px] text-amber-500 font-bold uppercase">Missing</span>}
                          </div>
                        </li>
                        <li className="text-xs flex flex-col gap-1">
                          <div className="flex items-center justify-between">
                            <div className="flex items-center gap-2">
                              {(!health.missing_tools.some(t => t.startsWith("SDK Platform android")) || completedPackages.has("sdk_platform")) ? <CheckCircle2 className="w-4 h-4 text-emerald-400" /> : isFixing ? <Loader2 className="w-3 h-3 text-cyan-400 animate-spin" /> : <AlertTriangle className="w-4 h-4 text-amber-400" />}
                              <span className={(!health.missing_tools.some(t => t.startsWith("SDK Platform android")) || completedPackages.has("sdk_platform")) ? "text-slate-300" : "text-amber-400 font-medium"}>SDK Platform {health.compile_sdk || 34}</span>
                            </div>
                            <div className="relative flex items-center gap-1.5">
                              {(health.missing_tools.some(t => t.startsWith("SDK Platform android")) && !completedPackages.has("sdk_platform")) && (
                                <>
                                  <button
                                    onClick={(e) => { e.stopPropagation(); setActiveImportTool(activeImportTool === "sdk_platform" ? null : "sdk_platform"); }}
                                    title="Import SDK Platform from PC"
                                    className="p-1 rounded bg-slate-800 hover:bg-slate-700 text-slate-400 hover:text-white transition-colors"
                                  >
                                    <FolderOpen className="w-3.5 h-3.5" />
                                  </button>
                                  {activeImportTool === "sdk_platform" && (
                                    <div className="absolute right-0 bottom-7 z-50 w-36 bg-slate-950 border border-slate-800 rounded-lg shadow-xl py-1 text-xs font-sans">
                                      <button
                                        onClick={() => handleImportTool("sdk_platform", "zip")}
                                        className="w-full px-3 py-2 text-left hover:bg-slate-900 text-slate-300 hover:text-white"
                                      >
                                        Import ZIP file
                                      </button>
                                      <button
                                        onClick={() => handleImportTool("sdk_platform", "folder")}
                                        className="w-full px-3 py-2 text-left hover:bg-slate-900 text-slate-300 hover:text-white"
                                      >
                                        Import Folder
                                      </button>
                                    </div>
                                  )}
                                </>
                              )}
                              {(!health.missing_tools.some(t => t.startsWith("SDK Platform android")) || completedPackages.has("sdk_platform")) ? <span className="text-[10px] text-emerald-400 font-bold uppercase">Installed</span> : <span className="text-[10px] text-amber-500 font-bold uppercase">Missing</span>}
                            </div>
                          </div>
                          {health.sdk_platform_path && (
                            <p className="text-[9px] text-slate-600 font-mono pl-6 break-all" title={health.sdk_platform_path}>
                              📂 {health.sdk_platform_path}
                            </p>
                          )}
                        </li>
                        <li className="text-xs flex items-center justify-between">
                          <div className="flex items-center gap-2">
                            {health.adb_healthy ? <CheckCircle2 className="w-4 h-4 text-emerald-400" /> : <AlertTriangle className="w-4 h-4 text-amber-400" />}
                            <span className={health.adb_healthy ? "text-slate-300" : "text-amber-400 font-medium"}>ADB Engine</span>
                          </div>
                          <div className="relative flex items-center gap-1.5">
                            {!health.adb_healthy && (
                              <>
                                <button
                                  onClick={(e) => { e.stopPropagation(); setActiveImportTool(activeImportTool === "adb" ? null : "adb"); }}
                                  title="Import ADB from PC"
                                  className="p-1 rounded bg-slate-800 hover:bg-slate-700 text-slate-400 hover:text-white transition-colors"
                                >
                                  <FolderOpen className="w-3.5 h-3.5" />
                                </button>
                                {activeImportTool === "adb" && (
                                  <div className="absolute right-0 bottom-7 z-50 w-36 bg-slate-950 border border-slate-800 rounded-lg shadow-xl py-1 text-xs font-sans">
                                    <button
                                      onClick={() => handleImportTool("adb", "zip")}
                                      className="w-full px-3 py-2 text-left hover:bg-slate-900 text-slate-300 hover:text-white"
                                    >
                                      Import ZIP file
                                    </button>
                                    <button
                                      onClick={() => handleImportTool("adb", "folder")}
                                      className="w-full px-3 py-2 text-left hover:bg-slate-900 text-slate-300 hover:text-white"
                                    >
                                      Import Folder
                                    </button>
                                  </div>
                                )}
                              </>
                            )}
                            {health.adb_healthy ? <span className="text-[10px] text-emerald-400 font-bold uppercase">Installed</span> : <span className="text-[10px] text-amber-500 font-bold uppercase">Missing</span>}
                          </div>
                        </li>
                        <li className="text-xs flex items-center justify-between">
                          <div className="flex items-center gap-2">
                            {health.scrcpy_healthy ? <CheckCircle2 className="w-4 h-4 text-emerald-400" /> : <AlertTriangle className="w-4 h-4 text-amber-400" />}
                            <span className={health.scrcpy_healthy ? "text-slate-300" : "text-amber-400 font-medium"}>Scrcpy Engine</span>
                          </div>
                          <div className="relative flex items-center gap-1.5">
                            {!health.scrcpy_healthy && (
                              <>
                                <button
                                  onClick={(e) => { e.stopPropagation(); setActiveImportTool(activeImportTool === "scrcpy" ? null : "scrcpy"); }}
                                  title="Import Scrcpy from PC"
                                  className="p-1 rounded bg-slate-800 hover:bg-slate-700 text-slate-400 hover:text-white transition-colors"
                                >
                                  <FolderOpen className="w-3.5 h-3.5" />
                                </button>
                                {activeImportTool === "scrcpy" && (
                                  <div className="absolute right-0 bottom-7 z-50 w-36 bg-slate-950 border border-slate-800 rounded-lg shadow-xl py-1 text-xs font-sans">
                                    <button
                                      onClick={() => handleImportTool("scrcpy", "zip")}
                                      className="w-full px-3 py-2 text-left hover:bg-slate-900 text-slate-300 hover:text-white"
                                    >
                                      Import ZIP file
                                    </button>
                                    <button
                                      onClick={() => handleImportTool("scrcpy", "folder")}
                                      className="w-full px-3 py-2 text-left hover:bg-slate-900 text-slate-300 hover:text-white"
                                    >
                                      Import Folder
                                    </button>
                                  </div>
                                )}
                              </>
                            )}
                            {health.scrcpy_healthy ? <span className="text-[10px] text-emerald-400 font-bold uppercase">Installed</span> : <span className="text-[10px] text-amber-500 font-bold uppercase">Missing</span>}
                          </div>
                        </li>
                      </ul>
                    </div>
                  </div>
                </div>
              </div>
            </>
          )}
        </div>
      )}

      {/* Global Terminal: Show even without project scan if fixLogs exist (e.g. Fix Toolchain from Sidebar) */}
      {!health && (isBusy || fixLogs.length > 0) && (
        <div className="p-6 rounded-2xl bg-slate-950 border border-slate-900 shadow-xl space-y-4 font-mono">
          <h3 className="text-xs font-bold text-slate-500 uppercase tracking-widest flex items-center gap-2 pb-3 border-b border-slate-900">
            <Terminal className="w-4 h-4 text-cyan-400" /> Active Terminal
          </h3>
          <div className="bg-slate-900 border border-slate-800 rounded-xl p-4 h-48 overflow-y-auto text-xs text-slate-300 space-y-2 select-text">
            {fixLogs.map((log, index) => (
              <div key={index} className={log.includes("[ERROR]") ? "text-rose-400" : log.includes("SUCCESS") ? "text-emerald-400" : "text-slate-300"}>
                <span className="text-slate-600 mr-2">&gt;</span>{log}
              </div>
            ))}
          </div>
          {isBusy && (
            <div className="space-y-2">
              <div className="flex items-center justify-between text-xs font-semibold text-slate-400">
                <span>{fixStatus || "Working..."}</span>
                <span>{Math.round(fixProgress || 0)}%</span>
              </div>
              <div className="h-2 w-full bg-slate-900 rounded-full overflow-hidden border border-slate-800">
                <div
                  className="h-full bg-gradient-to-r from-cyan-500 to-indigo-500 transition-all duration-300"
                  style={{ width: `${fixProgress}%` }}
                ></div>
              </div>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
