import { useState, useEffect } from "react";
import { RefreshCw, Tv, ShieldAlert, ChevronRight, ChevronLeft, HelpCircle } from "lucide-react";
import { invoke } from "@tauri-apps/api/core";

interface ConnectedDevice {
  id: string;
  model: string;
  status: string; // "device", "unauthorized", "offline"
}

interface DevicesTabProps {
  devices: ConnectedDevice[];
  onRefresh: () => Promise<void>;
}

export default function DevicesTab({ devices, onRefresh }: DevicesTabProps) {
  const [isRefreshing, setIsRefreshing] = useState(false);
  const [activeSlide, setActiveSlide] = useState(0);
  const [mirrorStatus, setMirrorStatus] = useState<Record<string, string>>({});

  const handleRefresh = async () => {
    setIsRefreshing(true);
    await onRefresh();
    setIsRefreshing(false);
  };

  useEffect(() => {
    // Initial fetch
    handleRefresh();

    // Set up auto-refresh every 4 seconds to detect plugs/unplugs
    const interval = setInterval(() => {
      onRefresh();
    }, 4000);

    return () => clearInterval(interval);
  }, []);

  const handleMirror = async (deviceId: string) => {
    setMirrorStatus(prev => ({ ...prev, [deviceId]: "launching" }));
    try {
      await invoke("start_mirroring", { deviceId });
      setMirrorStatus(prev => ({ ...prev, [deviceId]: "active" }));
    } catch (err: any) {
      alert(`Failed to mirror screen: ${err.toString()}`);
      setMirrorStatus(prev => {
        const updated = { ...prev };
        delete updated[deviceId];
        return updated;
      });
    }
  };

  const handleStopMirror = async (deviceId: string) => {
    try {
      await invoke("stop_mirroring");
      setMirrorStatus(prev => {
        const updated = { ...prev };
        delete updated[deviceId];
        return updated;
      });
    } catch (err: any) {
      alert(`Failed to stop mirroring: ${err.toString()}`);
    }
  };



  // Carousel Help Guide Steps
  const guideSteps = [
    {
      title: "1. Connect USB Cable",
      description: "Plug your Android phone into a free USB port on your PC. Make sure to use a high-quality data-transfer cable (charging-only cables won't work!).",
      image: "🔌"
    },
    {
      title: "2. Tap 'Build Number' 7 times",
      description: "On your phone, open Settings -> About Phone. Scroll to the bottom and tap 'Build Number' 7 times rapidly until a toast says 'You are now a developer!'",
      image: "📱"
    },
    {
      title: "3. Enable 'USB Debugging'",
      description: "Go back to Settings -> System -> Developer Options. Scroll down to find the 'USB Debugging' toggle and switch it ON.",
      image: "⚙️"
    },
    {
      title: "4. Authorize your PC",
      description: "Unlock your phone. You will see a popup asking: 'Allow USB debugging from this computer?'. Check 'Always allow' and tap 'OK' or 'Allow'.",
      image: "✅"
    }
  ];

  const nextSlide = () => {
    setActiveSlide((prev) => (prev + 1) % guideSteps.length);
  };

  const prevSlide = () => {
    setActiveSlide((prev) => (prev - 1 + guideSteps.length) % guideSteps.length);
  };

  return (
    <div className="flex-1 overflow-y-auto p-8 bg-slate-900 text-slate-100 space-y-8 select-none">
      {/* Header with refresh button */}
      <div className="flex items-center justify-between">
        <div>
          <h2 className="text-3xl font-extrabold tracking-tight text-white flex items-center gap-2">
            Device Manager <SmartphoneIcon className="w-6 h-6 text-indigo-400" />
          </h2>
          <p className="text-slate-400 text-sm mt-1">
            Detect connected phones via ADB, run screen-mirroring instantly, or deploy your current project build.
          </p>
        </div>
        <button
          onClick={handleRefresh}
          disabled={isRefreshing}
          className="p-3 rounded-xl border border-slate-800 bg-slate-950 text-slate-400 hover:text-white hover:border-slate-700 active:scale-95 transition-all flex items-center gap-2 disabled:opacity-50"
        >
          <RefreshCw className={`w-4 h-4 ${isRefreshing ? "animate-spin text-cyan-400" : ""}`} />
          <span className="text-xs font-bold uppercase tracking-wider">Scan Devices</span>
        </button>
      </div>

      {devices.length > 0 ? (
        /* Connected Devices Grid */
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
          {devices.map((device) => {
            const isAuthorized = device.status === "device";
            const isUnauthorized = device.status === "unauthorized";
            const currentMirrorState = mirrorStatus[device.id] || "";

            return (
              <div
                key={device.id}
                className="p-6 rounded-2xl bg-slate-950 border border-slate-900 shadow-xl space-y-5 flex flex-col justify-between hover:border-slate-800/80 transition-all duration-300 group hover:-translate-y-0.5"
              >
                <div className="space-y-4">
                  {/* Status indicator row */}
                  <div className="flex items-center justify-between">
                    <span className="text-[10px] font-bold text-slate-500 font-mono tracking-wider">
                      ID: {device.id}
                    </span>
                    <div className="flex items-center gap-2">
                      <span
                        className={`h-2.5 w-2.5 rounded-full ${isAuthorized
                          ? "bg-emerald-500 animate-pulse shadow-lg shadow-emerald-500/50"
                          : isUnauthorized
                            ? "bg-amber-400 animate-bounce"
                            : "bg-slate-600"
                          }`}
                      ></span>
                      <span className="text-[10px] font-bold uppercase tracking-widest text-slate-400">
                        {isAuthorized ? "Active" : isUnauthorized ? "Unauthorized" : "Offline"}
                      </span>
                    </div>
                  </div>

                  {/* Device Info */}
                  <div>
                    <h3 className="text-lg font-bold text-white leading-snug group-hover:text-cyan-400 transition-colors">
                      {device.model || "Unknown Android Device"}
                    </h3>
                  </div>
                </div>

                {/* Unauthorized Warning Box */}
                {isUnauthorized && (
                  <div className="p-3.5 rounded-xl bg-amber-500/5 border border-amber-500/10 text-[10px] text-amber-400 leading-normal flex items-start gap-2.5">
                    <ShieldAlert className="w-4 h-4 shrink-0 mt-0.5" />
                    <span>
                      Please look at your phone's screen and accept the prompt: <strong>"Allow USB debugging"</strong>.
                    </span>
                  </div>
                )}

                {/* Action Buttons */}
                <div className="grid grid-cols-1 gap-3.5 pt-4 border-t border-slate-900/80">
                  {currentMirrorState === "active" ? (
                    <button
                      onClick={() => handleStopMirror(device.id)}
                      className="px-4 py-2.5 rounded-xl bg-red-500/10 hover:bg-red-500/20 text-red-400 font-bold border border-red-500/20 hover:border-red-500/50 flex items-center justify-center gap-2 active:scale-95 transition-all text-xs"
                    >
                      Stop Mirroring
                    </button>
                  ) : (
                    <button
                      onClick={() => handleMirror(device.id)}
                      disabled={!isAuthorized || currentMirrorState === "launching"}
                      className="px-4 py-2.5 rounded-xl border border-slate-800 bg-slate-900/50 hover:bg-slate-900 text-slate-300 font-semibold hover:text-white flex items-center justify-center gap-2 active:scale-95 disabled:opacity-30 disabled:pointer-events-none transition-all text-xs"
                    >
                      {currentMirrorState === "launching" ? (
                        <LoaderIcon className="w-4 h-4 animate-spin text-cyan-400" />
                      ) : (
                        <Tv className="w-4 h-4 text-cyan-400" />
                      )}
                      {currentMirrorState === "launching" ? "Mirroring..." : "Mirror Screen"}
                    </button>
                  )}
                </div>
              </div>
            );
          })}
        </div>
      ) : (
        /* Empty State with USB Debugging Slideshow Carousel */
        <div className="grid grid-cols-1 lg:grid-cols-5 gap-8">
          <div className="lg:col-span-3 p-8 rounded-2xl bg-slate-950 border border-slate-900 shadow-xl flex flex-col items-center justify-center text-center space-y-6 min-h-[360px]">
            <div className="w-16 h-16 rounded-full bg-slate-900 border border-slate-800 flex items-center justify-center animate-pulse">
              <SmartphoneIcon className="w-8 h-8 text-slate-500" />
            </div>
            <div>
              <h3 className="text-xl font-bold text-white">No Connected Devices Found</h3>
              <p className="text-slate-400 text-xs mt-2 max-w-sm mx-auto leading-relaxed">
                Connect your Android phone via a USB data cable and make sure <strong>USB Debugging</strong> is enabled.
              </p>
            </div>
          </div>

          {/* Interactive Tutorial Slideshow Carousel */}
          <div className="lg:col-span-2 p-8 rounded-2xl bg-slate-950 border border-slate-900 shadow-xl flex flex-col justify-between min-h-[360px]">
            <div className="space-y-4">
              <div className="flex items-center justify-between">
                <h4 className="text-xs font-bold text-slate-500 uppercase tracking-widest flex items-center gap-1.5">
                  <HelpCircle className="w-4 h-4 text-cyan-400" /> USB Debugging Guide
                </h4>
                <span className="text-[10px] font-mono font-bold bg-slate-900 border border-slate-800 px-2 py-0.5 rounded-md text-slate-400">
                  {activeSlide + 1} / {guideSteps.length}
                </span>
              </div>

              {/* Active Slide Content */}
              <div className="space-y-4 pt-4">
                <div className="text-4xl text-center py-2 bg-slate-900/50 rounded-2xl border border-slate-900/80 max-w-[120px] mx-auto select-none">
                  {guideSteps[activeSlide].image}
                </div>
                <h3 className="text-base font-bold text-white text-center">
                  {guideSteps[activeSlide].title}
                </h3>
                <p className="text-slate-400 text-xs text-center leading-relaxed max-w-[280px] mx-auto">
                  {guideSteps[activeSlide].description}
                </p>
              </div>
            </div>

            {/* Slider Controls */}
            <div className="flex items-center justify-between pt-6 border-t border-slate-900/80 mt-6">
              <button
                onClick={prevSlide}
                className="p-2 rounded-lg border border-slate-900 bg-slate-900/30 hover:border-slate-800 text-slate-400 hover:text-white"
              >
                <ChevronLeft className="w-4 h-4" />
              </button>
              <div className="flex items-center gap-1.5">
                {guideSteps.map((_, idx) => (
                  <span
                    key={idx}
                    className={`h-1.5 rounded-full transition-all duration-300 ${activeSlide === idx ? "w-4 bg-cyan-400" : "w-1.5 bg-slate-800"
                      }`}
                  ></span>
                ))}
              </div>
              <button
                onClick={nextSlide}
                className="p-2 rounded-lg border border-slate-900 bg-slate-900/30 hover:border-slate-800 text-slate-400 hover:text-white"
              >
                <ChevronRight className="w-4 h-4" />
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

// Custom simple SVGs to avoid loading too many icons
function SmartphoneIcon({ className }: { className?: string }) {
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      className={className}
    >
      <rect width="14" height="20" x="5" y="2" rx="2" ry="2" />
      <path d="M12 18h.01" />
    </svg>
  );
}

function LoaderIcon({ className }: { className?: string }) {
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      className={className}
    >
      <path d="M21 12a9 9 0 1 1-6.219-8.56" />
    </svg>
  );
}
