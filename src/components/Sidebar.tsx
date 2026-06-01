import { LayoutDashboard, Smartphone, Settings, FolderOpen, Loader2 } from "lucide-react";
import { invoke } from "@tauri-apps/api/core";

interface SidebarProps {
  activeTab: string;
  setActiveTab: (tab: string) => void;
  adbHealthy: boolean;
  activeTask: "fixing_project" | "fixing_bundled" | "clearing" | "syncing" | null;
  onFixBundled: () => void;
}

export default function Sidebar({ activeTab, setActiveTab, adbHealthy, activeTask, onFixBundled }: SidebarProps) {
  const isBusy = activeTask !== null;
  const menuItems = [
    { id: "dashboard", label: "Dashboard", icon: LayoutDashboard },
    { id: "devices", label: "Devices", icon: Smartphone, badge: adbHealthy ? "Active" : null },
    { id: "settings", label: "Settings", icon: Settings },
  ];

  return (
    <aside className="w-64 h-screen bg-slate-950 border-r border-slate-900 flex flex-col select-none">
      {/* Brand Logo Header */}
      <div className="p-6 border-b border-slate-900 flex items-center justify-center flex-col">
        <img src="/logo.png" alt="AndroFlit Logo" className="h-20 object-contain max-w-full" />
        <span className="text-xl font-bold text-slate-300">AndroFlit</span>
      </div>

      {/* Navigation Links */}
      <nav className="flex-1 px-4 py-6 space-y-2">
        {menuItems.map((item) => {
          const Icon = item.icon;
          const isActive = activeTab === item.id;
          return (
            <button
              key={item.id}
              onClick={() => setActiveTab(item.id)}
              className={`w-full flex items-center justify-between px-4 py-3.5 rounded-xl transition-all duration-300 group font-medium ${isActive
                ? "bg-gradient-to-r from-cyan-500/10 to-indigo-500/10 border border-slate-800 text-cyan-400 shadow-md shadow-cyan-500/5"
                : "border border-transparent text-slate-400 hover:text-slate-200 hover:bg-slate-900/50"
                }`}
            >
              <div className="flex items-center gap-3.5">
                <Icon
                  className={`w-5 h-5 transition-transform duration-300 group-hover:scale-110 ${isActive ? "text-cyan-400" : "text-slate-500 group-hover:text-slate-400"
                    }`}
                />
                <span className="text-sm">{item.label}</span>
              </div>
              {item.badge && (
                <span className="text-[10px] font-bold px-2 py-0.5 rounded-full bg-emerald-500/10 text-emerald-400 border border-emerald-500/20 animate-pulse">
                  {item.badge}
                </span>
              )}
            </button>
          );
        })}
      </nav>

      {/* Connection Guard Footer */}
      <div className="p-4 border-t border-slate-900 m-4 rounded-2xl bg-slate-900/30 backdrop-blur-sm border border-slate-900/80">
        <div className="flex items-start gap-3">
          <img
            src="/icon.png"
            alt="App Icon"
            className="w-8 h-8 rounded-lg shrink-0 object-contain bg-slate-900 border border-slate-800 p-0.5"
          />
          <div className="flex-1">
            <h4 className="text-xs font-bold text-slate-300">
              {activeTask === "fixing_bundled"
                ? "Fixing Toolchain..."
                : adbHealthy
                  ? "Toolchain Active"
                  : "Setup Required"}
            </h4>
            <p className="text-[10px] text-slate-500 leading-normal mt-1">
              {activeTask === "fixing_bundled"
                ? "Downloading and configuring bundled tools. Check Dashboard for progress."
                : adbHealthy
                  ? "AndroFlit core engine and ADB connection is online."
                  : "Bundled tools missing. Click to download them into resources."}
            </p>
            {!adbHealthy && (
              <button
                onClick={onFixBundled}
                disabled={isBusy}
                className="mt-2 text-[10px] px-3 py-1.5 rounded bg-amber-500/10 hover:bg-amber-500/20 text-amber-400 border border-amber-500/20 hover:border-amber-500/50 transition-all font-bold w-full flex items-center justify-center gap-1.5 disabled:opacity-40 disabled:pointer-events-none"
              >
                {activeTask === "fixing_bundled" ? (
                  <><Loader2 className="w-3 h-3 animate-spin" /> Fixing...</>
                ) : (
                  "Fix Toolchain"
                )}
              </button>
            )}
          </div>
          <button
            onClick={() => invoke("open_cache_folder").catch(console.error)}
            title="Open AndroFlit cache folder"
            disabled={isBusy}
            className="p-2 rounded-lg border border-slate-800 bg-slate-950 text-slate-500 hover:text-cyan-400 hover:border-slate-700 active:scale-90 transition-all shrink-0 disabled:opacity-40 disabled:pointer-events-none"
          >
            <FolderOpen className="w-4 h-4" />
          </button>
        </div>
      </div>
    </aside>
  );
}
