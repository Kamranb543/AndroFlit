import { useState, useEffect } from "react";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import Sidebar from "./components/Sidebar";
import DashboardTab from "./components/DashboardTab";
import DevicesTab from "./components/DevicesTab";
import SettingsTab from "./components/SettingsTab";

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

interface ConnectedDevice {
    id: string;
    model: string;
    status: string;
}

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

interface ProgressPayload {
    step: string;
    progress: number;
    status: string;
}

export default function App() {
    const [activeTab, setActiveTab] = useState("dashboard");
    const [projectPath, setProjectPath] = useState("");
    const [health, setHealth] = useState<ProjectHealth | null>(null);
    const [devices, setDevices] = useState<ConnectedDevice[]>([]);
    const [settingsStatus, setSettingsStatus] = useState<ToolchainStatus | null>(null);
    const [adbHealthy, setAdbHealthy] = useState(false);

    // Global active task state
    const [activeTask, setActiveTask] = useState<"fixing_project" | "fixing_bundled" | "clearing" | "syncing" | null>(null);

    // Global fix state
    const [fixLogs, setFixLogs] = useState<string[]>([]);
    const [fixProgress, setFixProgress] = useState(0);
    const [fixStatus, setFixStatus] = useState("");

    const handleScanProject = async (path: string) => {
        try {
            const result: ProjectHealth = await invoke("scan_project", { path });
            setHealth(result);
        } catch (err) {
            console.error("Failed to scan project:", err);
        }
    };

    const handleRefreshDevices = async () => {
        try {
            const result: ConnectedDevice[] = await invoke("get_connected_devices");
            setDevices(result);
        } catch (err) {
            console.error("Failed to get devices:", err);
        }
    };

    const handleRefreshSettings = async () => {
        try {
            const status: ToolchainStatus = await invoke("get_toolchain_status");
            setSettingsStatus(status);
            setAdbHealthy(status.adb_healthy && status.scrcpy_healthy);
        } catch (err) {
            console.error("Failed to fetch toolchain settings status:", err);
        }
    };

    const handleFixBundledTools = async () => {
        setActiveTask("fixing_bundled");
        setActiveTab("dashboard");
        setFixLogs(["Starting bundled tools installation...", "Downloading platform-tools and scrcpy..."]);
        setFixProgress(5);
        setFixStatus("Downloading bundled tools...");
        try {
            await invoke("fix_bundled_tools");
            setFixLogs((prev) => [...prev, "SUCCESS: Bundled tools configured!"]);
            setFixProgress(100);
            setFixStatus("Bundled tools ready!");
            await handleRefreshSettings();
            await handleRefreshDevices();
            if (projectPath) {
                await handleScanProject(projectPath);
            }
        } catch (err: any) {
            console.error("Failed to fix bundled tools:", err);
            setFixLogs((prev) => [...prev, `[ERROR] Failed to install bundled tools: ${err}`]);
            setFixStatus("Fix failed.");
        } finally {
            setActiveTask(null);
        }
    };

    const handleClearCache = async () => {
        setActiveTask("clearing");
        try {
            await invoke("clear_toolchain_cache");
            setHealth(null);
            await handleRefreshSettings();
            await handleRefreshDevices();
        } catch (err) {
            console.error("Failed to clear cache:", err);
        } finally {
            setActiveTask(null);
        }
    };

    const handleSyncPaths = async () => {
        setActiveTask("syncing");
        try {
            await invoke("sync_environment_paths");
            await handleRefreshSettings();
        } catch (err) {
            console.error("Failed to sync paths:", err);
        } finally {
            setActiveTask(null);
        }
    };

    // Listen to real-time download progress events from Rust
    useEffect(() => {
        const unlisten = listen<ProgressPayload>("download-progress", (event) => {
            const payload = event.payload;
            setFixProgress(payload.progress);
            setFixStatus(payload.status);

            setFixLogs((prev) => {
                if (prev.length === 0) {
                    return [`[${payload.step}] ${payload.status}`];
                }
                const lastLog = prev[prev.length - 1];
                const currentLog = `[${payload.step}] ${payload.status}`;

                const isSameStep = lastLog.startsWith(`[${payload.step}]`);
                const isProgressLine =
                    (lastLog.includes("Downloading") && payload.status.includes("Downloading")) ||
                    (lastLog.includes("Extracting") && payload.status.includes("Extracting")) ||
                    (lastLog.includes("sdkmanager:") && payload.status.includes("sdkmanager:"));

                if (isSameStep && isProgressLine) {
                    return [...prev.slice(0, -1), currentLog];
                } else {
                    return [...prev, currentLog];
                }
            });
        });
        return () => {
            unlisten.then((f) => f());
        };
    }, []);

    // Initial data load
    useEffect(() => {
        handleRefreshSettings();
        handleRefreshDevices();
    }, []);

    return (
        <div className="flex h-screen w-screen bg-slate-950 overflow-hidden">
            <Sidebar
                activeTab={activeTab}
                setActiveTab={setActiveTab}
                adbHealthy={adbHealthy}
                activeTask={activeTask}
                onFixBundled={handleFixBundledTools}
            />
            <main className="flex-1 flex flex-col overflow-hidden">
                {activeTab === "dashboard" && (
                    <DashboardTab
                        projectPath={projectPath}
                        setProjectPath={setProjectPath}
                        health={health}
                        setHealth={setHealth}
                        onScan={handleScanProject}
                        fixLogs={fixLogs}
                        setFixLogs={setFixLogs}
                        fixProgress={fixProgress}
                        fixStatus={fixStatus}
                        setFixProgress={setFixProgress}
                        setFixStatus={setFixStatus}
                        activeTask={activeTask}
                        setActiveTask={setActiveTask}
                    />
                )}
                {activeTab === "devices" && (
                    <DevicesTab
                        devices={devices}
                        onRefresh={handleRefreshDevices}
                    />
                )}
                {activeTab === "settings" && (
                    <SettingsTab
                        status={settingsStatus}
                        onRefresh={handleRefreshSettings}
                        activeTask={activeTask}
                        onClearCache={handleClearCache}
                        onSyncPaths={handleSyncPaths}
                    />
                )}
            </main>
        </div>
    );
}