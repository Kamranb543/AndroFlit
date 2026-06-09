mod scanner;
mod downloader;
mod devices;
mod setup;

use std::path::{Path, PathBuf};
use std::fs;
use std::os::windows::process::CommandExt;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter, Manager};

const CREATE_NO_WINDOW: u32 = 0x08000000;
pub static CANCEL_FIX: AtomicBool = AtomicBool::new(false);

use scanner::ProjectHealth;
use devices::ConnectedDevice;
use setup::ToolchainStatus;

#[tauri::command]
fn select_directory() -> Option<String> {
    rfd::FileDialog::new().pick_folder().map(|p| p.to_string_lossy().to_string())
}

#[tauri::command]
fn select_file() -> Option<String> {
    rfd::FileDialog::new()
        .add_filter("ZIP Archives", &["zip"])
        .pick_file()
        .map(|p| p.to_string_lossy().to_string())
}

pub fn flatten_cmdline_tools(androflit: &Path) {
    let latest_dir = androflit.join("sdk").join("cmdline-tools").join("latest");
    let nested_dir = latest_dir.join("cmdline-tools");
    if nested_dir.exists() {
        if let Ok(entries) = fs::read_dir(&nested_dir) {
            for entry in entries.flatten() {
                let src = entry.path();
                let dest = latest_dir.join(entry.file_name());
                if dest.exists() {
                    let _ = fs::remove_dir_all(&dest).or_else(|_| fs::remove_file(&dest));
                }
                let _ = fs::rename(&src, &dest);
            }
        }
        let _ = fs::remove_dir_all(&nested_dir);
    }
}

fn find_file_in_dir(dir: &Path, filename: &str) -> Option<PathBuf> {
    if dir.is_dir() {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    if let Some(found) = find_file_in_dir(&path, filename) {
                        return Some(found);
                    }
                } else if path.file_name().and_then(|n| n.to_str()) == Some(filename) {
                    return Some(path);
                }
            }
        }
    }
    None
}

#[tauri::command]
async fn import_tool_from_path(tool_type: String, file_path: String, app: AppHandle) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let source_path = PathBuf::from(&file_path);
        if !source_path.exists() {
            return Err("Selected file or directory does not exist".to_string());
        }

        let androflit = scanner::get_androflit_dir();
        fs::create_dir_all(&androflit).map_err(|e| e.to_string())?;

        let is_zip = source_path.is_file() && source_path.extension().map(|ext| ext == "zip").unwrap_or(false);

        if tool_type == "jdk" {
            let _ = app.emit("download-progress", downloader::ProgressPayload {
                step: "JDK".to_string(), progress: 10.0, status: "Importing Java Development Kit (JDK)...".to_string(),
            });
            let jdk_dest = androflit.clone();
            if is_zip {
                downloader::unzip_file(&source_path, &jdk_dest, &app, "JDK")?;
            } else {
                let dest = androflit.join("jdk-imported");
                if dest.exists() {
                    let _ = fs::remove_dir_all(&dest);
                }
                copy_dir_all(&source_path, &dest).map_err(|e| format!("Failed to copy JDK: {}", e))?;
            }
            
            // Re-find JDK home
            let jdk_home = fs::read_dir(&androflit).ok().and_then(|entries| {
                entries.flatten().find_map(|e| {
                    let p = e.path();
                    if p.is_dir() && p.join("bin").join("java.exe").exists() {
                        Some(p)
                    } else {
                        None
                    }
                })
            });
            if let Some(ref jdk_p) = jdk_home {
                setup_env_paths(&app, Some(jdk_p), Some(&androflit.join("sdk")));
                let _ = app.emit("package-complete", serde_json::json!({"package": "jdk"}));
                Ok("JDK imported successfully!".to_string())
            } else {
                Err("The imported directory does not contain a valid JDK (missing bin\\java.exe).".to_string())
            }
        } else if tool_type == "sdk_tools" {
            let _ = app.emit("download-progress", downloader::ProgressPayload {
                step: "SDK_Tools".to_string(), progress: 10.0, status: "Importing Android SDK Command-line Tools...".to_string(),
            });
            let sdk_cmdline_dir = androflit.join("sdk").join("cmdline-tools").join("latest");
            if sdk_cmdline_dir.exists() {
                let _ = fs::remove_dir_all(&sdk_cmdline_dir);
            }
            let _ = fs::create_dir_all(&sdk_cmdline_dir);
            if is_zip {
                downloader::unzip_file(&source_path, &sdk_cmdline_dir, &app, "SDK_Tools")?;
            } else {
                copy_dir_all(&source_path, &sdk_cmdline_dir).map_err(|e| format!("Failed to copy SDK Tools: {}", e))?;
            }
            
            flatten_cmdline_tools(&androflit);

            let sdk_manager_bat = sdk_cmdline_dir.join("bin").join("sdkmanager.bat");
            if sdk_manager_bat.exists() {
                setup_env_paths(&app, None, Some(&androflit.join("sdk")));
                let _ = app.emit("package-complete", serde_json::json!({"package": "sdk_tools"}));
                Ok("SDK Command-line Tools imported successfully!".to_string())
            } else {
                Err("The imported directory does not contain a valid sdkmanager.bat.".to_string())
            }
        } else if tool_type == "sdk_platform" {
            let _ = app.emit("download-progress", downloader::ProgressPayload {
                step: "SDK_Platform".to_string(), progress: 10.0, status: "Importing SDK Platform...".to_string(),
            });
            let sdk_home = androflit.join("sdk");
            let platforms_dir = sdk_home.join("platforms");
            let _ = fs::create_dir_all(&platforms_dir);

            if is_zip {
                downloader::unzip_file(&source_path, &platforms_dir, &app, "SDK_Platform")?;
            } else {
                let folder_name = source_path.file_name().unwrap_or_default();
                let dest = platforms_dir.join(folder_name);
                if dest.exists() {
                    let _ = fs::remove_dir_all(&dest);
                }
                copy_dir_all(&source_path, &dest).map_err(|e| format!("Failed to copy Platform: {}", e))?;
            }

            setup_env_paths(&app, None, Some(&sdk_home));
            let _ = app.emit("package-complete", serde_json::json!({"package": "sdk_platform"}));
            Ok("Android SDK Platform imported successfully!".to_string())
        } else if tool_type == "adb" {
            let _ = app.emit("download-progress", downloader::ProgressPayload {
                step: "ADB".to_string(), progress: 10.0, status: "Importing ADB (Platform Tools)...".to_string(),
            });
            let sdk_home = androflit.join("sdk");
            let adb_dest = sdk_home.join("platform-tools");
            if is_zip {
                downloader::unzip_file(&source_path, &sdk_home, &app, "ADB")?;
            } else {
                if adb_dest.exists() {
                    let _ = fs::remove_dir_all(&adb_dest);
                }
                copy_dir_all(&source_path, &adb_dest).map_err(|e| format!("Failed to copy Platform Tools: {}", e))?;
            }

            if adb_dest.join("adb.exe").exists() {
                setup_env_paths(&app, None, Some(&sdk_home));
                let _ = app.emit("package-complete", serde_json::json!({"package": "adb"}));
                Ok("ADB Platform Tools imported successfully!".to_string())
            } else {
                Err("The imported directory does not contain a valid adb.exe.".to_string())
            }
        } else if tool_type == "scrcpy" {
            let _ = app.emit("download-progress", downloader::ProgressPayload {
                step: "scrcpy".to_string(), progress: 10.0, status: "Importing scrcpy...".to_string(),
            });
            let scrcpy_dest = androflit.join("resources").join("scrcpy");
            if is_zip {
                let temp_extract = androflit.join("resources").join("scrcpy-temp");
                if temp_extract.exists() {
                    let _ = fs::remove_dir_all(&temp_extract);
                }
                downloader::unzip_file(&source_path, &temp_extract, &app, "scrcpy")?;
                
                let scrcpy_exe_path = find_file_in_dir(&temp_extract, "scrcpy.exe");
                if let Some(exe_path) = scrcpy_exe_path {
                    let exe_dir = exe_path.parent().unwrap();
                    if scrcpy_dest.exists() {
                        let _ = fs::remove_dir_all(&scrcpy_dest);
                    }
                    copy_dir_all(exe_dir, &scrcpy_dest).map_err(|e| format!("Failed to copy scrcpy: {}", e))?;
                } else {
                    let _ = fs::remove_dir_all(&temp_extract);
                    return Err("Could not find scrcpy.exe inside the zip file.".to_string());
                }
                let _ = fs::remove_dir_all(&temp_extract);
            } else {
                if scrcpy_dest.exists() {
                    let _ = fs::remove_dir_all(&scrcpy_dest);
                }
                copy_dir_all(&source_path, &scrcpy_dest).map_err(|e| format!("Failed to copy scrcpy: {}", e))?;
            }

            if scrcpy_dest.join("scrcpy.exe").exists() {
                setup_env_paths(&app, None, Some(&androflit.join("sdk")));
                let _ = app.emit("package-complete", serde_json::json!({"package": "scrcpy"}));
                Ok("scrcpy imported successfully!".to_string())
            } else {
                Err("The imported directory does not contain a valid scrcpy.exe.".to_string())
            }
        } else {
            Err("Unknown tool type".to_string())
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn scan_project(path: String, app: AppHandle) -> ProjectHealth {
    scanner::scan_dir(&path, &app)
}

#[tauri::command]
fn get_connected_devices(app: AppHandle) -> Vec<ConnectedDevice> {
    devices::list_devices(&app)
}

#[tauri::command]
async fn start_mirroring(device_id: String, app: AppHandle) -> Result<String, String> {
    devices::spawn_mirror(&device_id, &app)
}

#[tauri::command]
async fn stop_mirroring() -> Result<String, String> {
    devices::stop_mirroring()
}

#[tauri::command]
fn get_toolchain_status(app: AppHandle) -> ToolchainStatus {
    setup::check_toolchain_status(&app)
}

#[tauri::command]
fn clear_toolchain_cache(app: AppHandle) -> Result<String, String> {
    setup::wipe_cache(&app).map(|_| "Cache completely wiped!".to_string())
}

#[tauri::command]
fn cancel_fix() {
    CANCEL_FIX.store(true, Ordering::Relaxed);
}

#[tauri::command]
fn open_cache_folder() -> Result<String, String> {
    let androflit = scanner::get_androflit_dir();
    if !androflit.exists() {
        fs::create_dir_all(&androflit).map_err(|e| e.to_string())?;
    }
    std::process::Command::new("explorer")
        .arg(&androflit)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok("Opened".to_string())
}

#[tauri::command]
fn start_adb_server(app: AppHandle) -> Result<String, String> {
    // Priority 1: Check C:\AndroFlit\sdk\platform-tools\adb.exe
    #[cfg(target_os = "windows")]
    {
        let androflit_adb = PathBuf::from("C:\\AndroFlit\\sdk\\platform-tools\\adb.exe");
        if androflit_adb.exists() {
            let _ = std::process::Command::new(&androflit_adb)
                .arg("start-server")
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
            return Ok("Started".to_string());
        }
    }

    // Priority 2: Check bundled resource dirs
    let mut exe_dir = None;
    if let Ok(exe) = std::env::current_exe() {
        exe_dir = exe.parent().map(|p| p.to_path_buf());
    }

    if let Ok(res_dir) = app.path().resource_dir() {
        let pt1 = res_dir.join("platform-tools").join("adb.exe");
        let pt2 = res_dir.join("resources").join("platform-tools").join("adb.exe");
        let pt3 = exe_dir.as_ref().map(|d| d.join("platform-tools").join("adb.exe")).unwrap_or_default();
        let pt4 = exe_dir.as_ref().map(|d| d.join("resources").join("platform-tools").join("adb.exe")).unwrap_or_default();
        
        let adb_path = if pt1.exists() { pt1 } else if pt2.exists() { pt2 } else if pt3.exists() { pt3 } else if pt4.exists() { pt4 } else { res_dir.join("platform-tools").join("adb.exe") };

        if adb_path.exists() {
            let _ = std::process::Command::new(adb_path)
                .arg("start-server")
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
        }
    }
    Ok("Started".to_string())
}#[tauri::command]
async fn fix_bundled_tools(app: AppHandle) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let androflit = scanner::get_androflit_dir(); // C:\AndroFlit on Windows
        fs::create_dir_all(&androflit).map_err(|e| e.to_string())?;

        let adb_dest = androflit.join("sdk").join("platform-tools");
        let scrcpy_dest = androflit.join("resources").join("scrcpy");

        // 1. Copy or download platform-tools (ADB)
        if !adb_dest.join("adb.exe").exists() {
            let mut copied = false;
            // Try to find it in the bundled resources first
            if let Ok(res_dir) = app.path().resource_dir() {
                let pt_sources = vec![
                    res_dir.join("platform-tools"),
                    res_dir.join("resources").join("platform-tools"),
                ];
                for src in pt_sources {
                    if src.join("adb.exe").exists() {
                        let _ = app.emit("download-progress", downloader::ProgressPayload {
                            step: "ADB".to_string(), progress: 40.0, status: "Copying bundled ADB platform-tools to C:\\AndroFlit...".to_string(),
                        });
                        if copy_dir_all(&src, &adb_dest).is_ok() {
                            copied = true;
                            break;
                        }
                    }
                }
            }
            if !copied {
                // Download from internet
                let zip_url = "https://dl.google.com/android/repository/platform-tools-latest-windows.zip";
                let download_dir = androflit.join("resources").join("downloads");
                let _ = fs::create_dir_all(&download_dir);
                let zip_dest = download_dir.join("platform_tools.zip");
                let extract_dest = androflit.join("sdk");

                let _ = app.emit("download-progress", downloader::ProgressPayload {
                    step: "ADB".to_string(), progress: 10.0, status: "Downloading ADB platform tools...".to_string(),
                });
                if let Err(e) = downloader::download_file(zip_url, &zip_dest, &app, "ADB") {
                    let _ = fs::remove_file(&zip_dest);
                    return Err(format!("NETWORK_ERROR: ADB download failed: {}", e));
                }
                
                let _ = app.emit("download-progress", downloader::ProgressPayload {
                    step: "ADB".to_string(), progress: 80.0, status: "Extracting ADB to C:\\AndroFlit\\sdk...".to_string(),
                });
                if let Err(e) = downloader::unzip_file(&zip_dest, &extract_dest, &app, "ADB") {
                    let _ = fs::remove_file(&zip_dest);
                    return Err(format!("ADB extraction failed: {}", e));
                }
                let _ = fs::remove_file(&zip_dest);
            }
        }

        // 2. Copy or download scrcpy
        if !scrcpy_dest.join("scrcpy.exe").exists() {
            let mut copied = false;
            // Try to find it in bundled resources first
            if let Ok(res_dir) = app.path().resource_dir() {
                let sc_sources = vec![
                    res_dir.join("scrcpy"),
                    res_dir.join("resources").join("scrcpy"),
                ];
                for src in sc_sources {
                    if src.join("scrcpy.exe").exists() {
                        let _ = app.emit("download-progress", downloader::ProgressPayload {
                            step: "scrcpy".to_string(), progress: 40.0, status: "Copying bundled scrcpy to C:\\AndroFlit...".to_string(),
                        });
                        if copy_dir_all(&src, &scrcpy_dest).is_ok() {
                            copied = true;
                            break;
                        }
                    }
                }
            }

            if !copied {
                // Download from internet
                let zip_url = "https://github.com/Genymobile/scrcpy/releases/download/v2.4/scrcpy-win64-v2.4.zip";
                let download_dir = androflit.join("resources").join("downloads");
                let _ = fs::create_dir_all(&download_dir);
                let zip_dest = download_dir.join("scrcpy.zip");
                let extract_dest = androflit.join("resources");

                let _ = app.emit("download-progress", downloader::ProgressPayload {
                    step: "scrcpy".to_string(), progress: 10.0, status: "Downloading scrcpy screen mirror binary...".to_string(),
                });
                if let Err(e) = downloader::download_file(zip_url, &zip_dest, &app, "scrcpy") {
                    let _ = fs::remove_file(&zip_dest);
                    return Err(format!("NETWORK_ERROR: scrcpy download failed: {}", e));
                }

                let _ = app.emit("download-progress", downloader::ProgressPayload {
                    step: "scrcpy".to_string(), progress: 80.0, status: "Extracting scrcpy to C:\\AndroFlit...".to_string(),
                });
                if let Err(e) = downloader::unzip_file(&zip_dest, &extract_dest, &app, "scrcpy") {
                    let _ = fs::remove_file(&zip_dest);
                    return Err(format!("scrcpy extraction failed: {}", e));
                }
                let _ = fs::remove_file(&zip_dest);

                let temp_dir = extract_dest.join("scrcpy-win64-v2.4");
                if temp_dir.exists() && !scrcpy_dest.exists() {
                    let _ = fs::rename(&temp_dir, &scrcpy_dest);
                }
            }
        }

        // Run environment path setup
        let jdk_home: Option<PathBuf> = fs::read_dir(&androflit).ok().and_then(|entries| {
            entries.flatten().find_map(|e| {
                let p = e.path();
                if p.is_dir() && p.join("bin").join("java.exe").exists() {
                    Some(p)
                } else {
                    None
                }
            })
        });
        let java_home = jdk_home.unwrap_or_else(|| androflit.join("jdk-17.0.2"));
        let sdk_home = androflit.join("sdk");

        setup_env_paths(&app, Some(&java_home), Some(&sdk_home));
        
        let _ = app.emit("download-progress", downloader::ProgressPayload {
            step: "Fix_Complete".to_string(), progress: 100.0, status: "All tools successfully installed and configured in C:\\AndroFlit!".to_string(),
        });
        Ok("Bundled tools fixed".to_string())
    }).await.map_err(|e| e.to_string())?
}
#[tauri::command]
async fn fix_project(path: String, app: AppHandle) -> Result<String, String> {
    CANCEL_FIX.store(false, Ordering::Relaxed);
    tauri::async_runtime::spawn_blocking(move || {
        let androflit = scanner::get_androflit_dir();
        fs::create_dir_all(&androflit).map_err(|e| e.to_string())?;

        let health = scanner::scan_dir(&path, &app);

        // Helper: find the actual jdk folder in AndroFlit cache (e.g. jdk-17.0.2)
        let jdk_home: Option<PathBuf> = fs::read_dir(&androflit).ok().and_then(|entries| {
            entries.flatten().find_map(|e| {
                let p = e.path();
                if p.is_dir() && p.join("bin").join("java.exe").exists() {
                    Some(p)
                } else {
                    None
                }
            })
        });

        if !health.jdk_healthy && jdk_home.is_none() {
            let zip_url = "https://download.java.net/java/GA/jdk17.0.2/dfd4a8d0985749f896bed50d7138ee7f/8/GPL/openjdk-17.0.2_windows-x64_bin.zip";
            let download_dir = androflit.join("resources").join("downloads");
            let _ = fs::create_dir_all(&download_dir);
            let dest = download_dir.join("openjdk.zip");

            // Skip download if zip already on disk (resume after lost connection)
            if dest.exists() && dest.metadata().map(|m| m.len()).unwrap_or(0) > 1_000_000 {
                let _ = app.emit("download-progress", downloader::ProgressPayload {
                    step: "JDK".to_string(), progress: 75.0, status: "Found existing JDK zip, resuming extraction...".to_string(),
                });
            } else {
                let _ = app.emit("download-progress", downloader::ProgressPayload {
                    step: "JDK".to_string(), progress: 5.0, status: "Downloading OpenJDK 17 (~180MB)...".to_string(),
                });
                if let Err(e) = downloader::download_file(zip_url, &dest, &app, "JDK") {
                    let _ = fs::remove_file(&dest);
                    return Err(format!("NETWORK_ERROR: JDK download failed: {}", e));
                }
            }

            let _ = app.emit("download-progress", downloader::ProgressPayload {
                step: "JDK".to_string(), progress: 80.0, status: "Extracting OpenJDK...".to_string(),
            });
            if let Err(e) = downloader::unzip_file(&dest, &androflit, &app, "JDK") {
                let _ = fs::remove_file(&dest);
                return Err(format!("JDK extraction failed: {}", e));
            }
            let _ = fs::remove_file(&dest);

            let _ = app.emit("package-complete", serde_json::json!({"package": "jdk"}));
        } else if health.jdk_healthy || jdk_home.is_some() {
            let _ = app.emit("package-complete", serde_json::json!({"package": "jdk"}));
        }

        // Re-find jdk_home after potential extraction
        let jdk_home: Option<PathBuf> = fs::read_dir(&androflit).ok().and_then(|entries| {
            entries.flatten().find_map(|e| {
                let p = e.path();
                if p.is_dir() && p.join("bin").join("java.exe").exists() {
                    Some(p)
                } else {
                    None
                }
            })
        });

        let mut sys_sdkmanager_exists = false;
        if let Ok(env_android) = std::env::var("ANDROID_HOME") {
            let sys_android = PathBuf::from(env_android);
            sys_sdkmanager_exists = sys_android.join("cmdline-tools").join("latest").join("bin").join("sdkmanager.bat").exists()
                || sys_android.join("cmdline-tools").join("latest").join("cmdline-tools").join("bin").join("sdkmanager.bat").exists()
                || sys_android.join("cmdline-tools").join("bin").join("sdkmanager.bat").exists();
                
            if !sys_sdkmanager_exists {
                let cmdline_tools_root = sys_android.join("cmdline-tools");
                if cmdline_tools_root.exists() {
                    if let Ok(entries) = fs::read_dir(&cmdline_tools_root) {
                        for entry in entries.flatten() {
                            let ep = entry.path();
                            if ep.is_dir() && (ep.join("bin").join("sdkmanager.bat").exists() || ep.join("cmdline-tools").join("bin").join("sdkmanager.bat").exists()) {
                                sys_sdkmanager_exists = true;
                                break;
                            }
                        }
                    }
                }
            }
        }

        let sdk_cmdline_dir = androflit.join("sdk").join("cmdline-tools").join("latest");
        let sdk_bin_exists = sdk_cmdline_dir.join("bin").join("sdkmanager.bat").exists()
            || sdk_cmdline_dir.join("cmdline-tools").join("bin").join("sdkmanager.bat").exists();

        if !sdk_bin_exists && !sys_sdkmanager_exists {
            let zip_url = "https://dl.google.com/android/repository/commandlinetools-win-10406996_latest.zip";
            let download_dir = androflit.join("resources").join("downloads");
            let _ = fs::create_dir_all(&download_dir);
            let dest = download_dir.join("sdk_tools.zip");

            if dest.exists() && dest.metadata().map(|m| m.len()).unwrap_or(0) > 100_000 {
                let _ = app.emit("download-progress", downloader::ProgressPayload {
                    step: "SDK_Tools".to_string(), progress: 75.0, status: "Found existing SDK Tools zip, resuming extraction...".to_string(),
                });
            } else {
                let _ = app.emit("download-progress", downloader::ProgressPayload {
                    step: "SDK_Tools".to_string(), progress: 5.0, status: "Downloading Android SDK Command-line Tools...".to_string(),
                });
                if let Err(e) = downloader::download_file(zip_url, &dest, &app, "SDK_Tools") {
                    let _ = fs::remove_file(&dest);
                    return Err(format!("NETWORK_ERROR: SDK Tools download failed: {}", e));
                }
            }

            let extract_dest = sdk_cmdline_dir.clone();
            let _ = fs::create_dir_all(&extract_dest);
            let _ = app.emit("download-progress", downloader::ProgressPayload {
                step: "SDK_Tools".to_string(), progress: 80.0, status: "Extracting SDK Tools...".to_string(),
            });
            if let Err(e) = downloader::unzip_file(&dest, &extract_dest, &app, "SDK_Tools") {
                let _ = fs::remove_file(&dest);
                return Err(format!("SDK Tools extraction failed: {}", e));
            }
            let _ = fs::remove_file(&dest);

            flatten_cmdline_tools(&androflit);

            let _ = app.emit("package-complete", serde_json::json!({"package": "sdk_tools"}));
        } else {
            let _ = app.emit("package-complete", serde_json::json!({"package": "sdk_tools"}));
        }

        flatten_cmdline_tools(&androflit);

        let mut sdk_manager_bat = androflit.join("sdk").join("cmdline-tools").join("latest").join("cmdline-tools").join("bin").join("sdkmanager.bat");
        if !sdk_manager_bat.exists() {
            sdk_manager_bat = androflit.join("sdk").join("cmdline-tools").join("latest").join("bin").join("sdkmanager.bat");
        }
        
        // System fallback search
        if !sdk_manager_bat.exists() {
            if let Ok(env_android) = std::env::var("ANDROID_HOME") {
                let sys_android = PathBuf::from(env_android);
                let p1 = sys_android.join("cmdline-tools").join("latest").join("bin").join("sdkmanager.bat");
                let p2 = sys_android.join("cmdline-tools").join("latest").join("cmdline-tools").join("bin").join("sdkmanager.bat");
                let p3 = sys_android.join("cmdline-tools").join("bin").join("sdkmanager.bat");
                if p1.exists() {
                    sdk_manager_bat = p1;
                } else if p2.exists() {
                    sdk_manager_bat = p2;
                } else if p3.exists() {
                    sdk_manager_bat = p3;
                } else {
                    let cmdline_tools_root = sys_android.join("cmdline-tools");
                    if cmdline_tools_root.exists() {
                        if let Ok(entries) = fs::read_dir(&cmdline_tools_root) {
                            for entry in entries.flatten() {
                                let ep = entry.path();
                                if ep.is_dir() {
                                    let path = ep.join("bin").join("sdkmanager.bat");
                                    if path.exists() {
                                        sdk_manager_bat = path;
                                        break;
                                    }
                                    let path_nested = ep.join("cmdline-tools").join("bin").join("sdkmanager.bat");
                                    if path_nested.exists() {
                                        sdk_manager_bat = path_nested;
                                        break;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        let compile_sdk = health.compile_sdk.unwrap_or(34);
        let java_home = jdk_home.unwrap_or_else(|| androflit.join("jdk-17.0.2"));
        let sdk_home = androflit.join("sdk");

        if sdk_manager_bat.exists() {
            if !java_home.as_os_str().is_empty() {
                let sdk_root_path = if sdk_manager_bat.starts_with(&androflit) {
                    androflit.join("sdk")
                } else {
                    PathBuf::from(std::env::var("ANDROID_HOME").unwrap_or_else(|_| androflit.join("sdk").to_string_lossy().to_string()))
                };

                let _ = app.emit("download-progress", downloader::ProgressPayload {
                    step: "SDK_Platform".to_string(), progress: 45.0, status: "Accepting Android SDK licenses...".to_string(),
                });

                // Auto-accept licenses
                let mut lic_cmd = std::process::Command::new(&sdk_manager_bat);
                lic_cmd.arg(format!("--sdk_root={}", sdk_root_path.to_string_lossy()))
                   .arg("--licenses")
                   .env("JAVA_HOME", &java_home)
                   .env("ANDROID_HOME", &sdk_root_path)
                   .creation_flags(CREATE_NO_WINDOW)
                   .stdin(std::process::Stdio::piped())
                   .stdout(std::process::Stdio::null())
                   .stderr(std::process::Stdio::null());

                if let Ok(mut lic_child) = lic_cmd.spawn() {
                    if let Some(mut stdin) = lic_child.stdin.take() {
                        use std::io::Write;
                        for _ in 0..20 {
                            let _ = writeln!(stdin, "y");
                        }
                    }
                    let _ = lic_child.wait();
                }

                let _ = app.emit("download-progress", downloader::ProgressPayload {
                    step: "SDK_Platform".to_string(), progress: 50.0, status: format!("Installing Android Platform {}...", compile_sdk),
                });

                let mut cmd = std::process::Command::new(&sdk_manager_bat);
                cmd.arg(format!("--sdk_root={}", sdk_root_path.to_string_lossy()))
                   .arg(format!("platforms;android-{}", compile_sdk))
                   .env("JAVA_HOME", &java_home)
                   .env("ANDROID_HOME", &sdk_root_path)
                   .creation_flags(CREATE_NO_WINDOW)
                   .stdout(std::process::Stdio::piped())
                   .stderr(std::process::Stdio::null()); // Avoid deadlock!

                if let Ok(mut child) = cmd.spawn() {
                    if let Some(stdout) = child.stdout.take() {
                        use std::io::{BufRead, BufReader};
                        let reader = BufReader::new(stdout);
                        for line in reader.lines().flatten() {
                            if CANCEL_FIX.load(Ordering::Relaxed) {
                                let _ = child.kill();
                                break;
                            }
                            let line_trim = line.trim();
                            if !line_trim.is_empty() {
                                let _ = app.emit("download-progress", downloader::ProgressPayload {
                                    step: "SDK_Platform".to_string(), progress: 60.0, status: format!("sdkmanager: {}", line_trim),
                                });
                            }
                        }
                    }
                    let _ = child.wait();
                }
                
                // Verify platform directory actually exists
                let platform_dir = sdk_root_path.join("platforms").join(format!("android-{}", compile_sdk));
                if !platform_dir.exists() {
                    return Err(format!("Failed to install SDK Platform android-{}. Please check your internet connection.", compile_sdk));
                }

                // Try to install build-tools in a separate non-blocking command
                let _ = app.emit("download-progress", downloader::ProgressPayload {
                    step: "SDK_Platform".to_string(), progress: 85.0, status: format!("Installing Build-Tools {}.0.0...", compile_sdk),
                });

                let mut cmd_bt = std::process::Command::new(&sdk_manager_bat);
                cmd_bt.arg(format!("--sdk_root={}", sdk_root_path.to_string_lossy()))
                   .arg(format!("build-tools;{}.0.0", compile_sdk))
                   .env("JAVA_HOME", &java_home)
                   .env("ANDROID_HOME", &sdk_root_path)
                   .creation_flags(CREATE_NO_WINDOW)
                   .stdout(std::process::Stdio::null())
                   .stderr(std::process::Stdio::null());
                
                if let Ok(mut child_bt) = cmd_bt.spawn() {
                    let _ = child_bt.wait();
                }

                let _ = app.emit("package-complete", serde_json::json!({"package": "sdk_platform"}));
            } else {
                return Err("Java Development Kit path is missing or invalid. Please run fix again.".to_string());
            }
        } else {
            return Err("Android sdkmanager tool could not be found or downloaded. Please try again.".to_string());
        }

        // Register paths globally!
        let _ = app.emit("download-progress", downloader::ProgressPayload {
            step: "ENV_Paths".to_string(), progress: 95.0, status: "Configuring global environment variables permanently...".to_string(),
        });
        setup_env_paths(&app, Some(&java_home), Some(&sdk_home));

        let _ = app.emit("download-progress", downloader::ProgressPayload {
            step: "ENV_Paths".to_string(), progress: 100.0, status: "Environment variables successfully updated! Please RESTART your editor (VS Code, Android Studio, etc.) or terminal for the changes to take effect!".to_string(),
        });

        Ok("Project is now completely healthy and configured.".to_string())
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn sync_environment_paths(app: AppHandle) -> Result<String, String> {
    let androflit = scanner::get_androflit_dir();
    
    let jdk_home: Option<PathBuf> = fs::read_dir(&androflit).ok().and_then(|entries| {
        entries.flatten().find_map(|e| {
            let p = e.path();
            if p.is_dir() && p.join("bin").join("java.exe").exists() {
                Some(p)
            } else {
                None
            }
        })
    });
    let java_home = jdk_home.unwrap_or_else(|| androflit.join("jdk-17.0.2"));
    let sdk_home = androflit.join("sdk");
    
    setup_env_paths(&app, Some(&java_home), Some(&sdk_home));
    Ok("Environment variables successfully synchronized!".to_string())
}

fn setup_env_paths(_app: &tauri::AppHandle, jdk_path: Option<&std::path::Path>, sdk_path: Option<&std::path::Path>) {
    let mut paths_to_add = Vec::new();

    let clean_path = |p: std::path::PathBuf| {
        let mut s = p.to_string_lossy().to_string();
        if s.starts_with(r"\\?\") {
            s = s[4..].to_string();
        }
        std::path::PathBuf::from(s)
    };

    // 1. Add bundled tools to PATH
    #[cfg(not(target_os = "windows"))]
    let mut exe_dir = None;
    #[cfg(not(target_os = "windows"))]
    if let Ok(exe) = std::env::current_exe() {
        exe_dir = exe.parent().map(|p| p.to_path_buf());
    }

    #[cfg(target_os = "windows")]
    {
        let pt_windows = clean_path(std::path::PathBuf::from("C:\\AndroFlit\\sdk\\platform-tools"));
        let sc_windows = clean_path(std::path::PathBuf::from("C:\\AndroFlit\\resources\\scrcpy"));
        if pt_windows.exists() {
            paths_to_add.push(pt_windows);
        }
        if sc_windows.exists() {
            paths_to_add.push(sc_windows);
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(res_dir) = _app.path().resource_dir() {
            let pt1 = res_dir.join("platform-tools");
            let pt2 = res_dir.join("resources").join("platform-tools");
            let pt3 = exe_dir.as_ref().map(|d| d.join("platform-tools")).unwrap_or_default();
            let pt4 = exe_dir.as_ref().map(|d| d.join("resources").join("platform-tools")).unwrap_or_default();
            
            let adb_dir = if pt1.exists() { pt1 } else if pt2.exists() { pt2 } else if pt3.exists() { pt3 } else { pt4 };
            if adb_dir.exists() {
                paths_to_add.push(clean_path(adb_dir));
            }

            let sc1 = res_dir.join("scrcpy");
            let sc2 = res_dir.join("resources").join("scrcpy");
            let sc3 = exe_dir.as_ref().map(|d| d.join("scrcpy")).unwrap_or_default();
            let sc4 = exe_dir.as_ref().map(|d| d.join("resources").join("scrcpy")).unwrap_or_default();

            let scrcpy_dir = if sc1.exists() { sc1 } else if sc2.exists() { sc2 } else if sc3.exists() { sc3 } else { sc4 };
            if scrcpy_dir.exists() {
                paths_to_add.push(clean_path(scrcpy_dir));
            }
        }
    }

    // 2. Add JDK to PATH and set JAVA_HOME
    if let Some(jdk) = jdk_path {
        if jdk.exists() {
            let clean_jdk = clean_path(jdk.to_path_buf());
            std::env::set_var("JAVA_HOME", &clean_jdk);
            // Write as REG_EXPAND_SZ so child processes (flutter, sdkmanager.bat) inherit it properly
            let _ = std::process::Command::new("powershell")
                .args(&["-NoProfile", "-Command",
                    &format!("[Environment]::SetEnvironmentVariable('JAVA_HOME', '{}', 'User')",
                        clean_jdk.to_string_lossy().replace("'", "''"))
                ])
                .creation_flags(0x08000000)
                .output();
            
            let bin_dir = clean_jdk.join("bin");
            if bin_dir.exists() {
                paths_to_add.push(bin_dir);
            }
        }
    }

    // 3. Add SDK to PATH and set ANDROID_HOME
    if let Some(sdk) = sdk_path {
        if sdk.exists() {
            let clean_sdk = clean_path(sdk.to_path_buf());
            std::env::set_var("ANDROID_HOME", &clean_sdk);
            // Write as REG_EXPAND_SZ so child processes (flutter, sdkmanager.bat) inherit it properly
            let _ = std::process::Command::new("powershell")
                .args(&["-NoProfile", "-Command",
                    &format!("[Environment]::SetEnvironmentVariable('ANDROID_HOME', '{}', 'User')",
                        clean_sdk.to_string_lossy().replace("'", "''"))
                ])
                .creation_flags(0x08000000)
                .output();
            let pt_dir = clean_sdk.join("platform-tools");
            if pt_dir.exists() {
                paths_to_add.push(pt_dir);
            }
            
            let cmd_dir = clean_sdk.join("cmdline-tools").join("latest").join("bin");
            if cmd_dir.exists() {
                paths_to_add.push(cmd_dir);
            }
            let cmd_dir_nested = clean_sdk.join("cmdline-tools").join("latest").join("cmdline-tools").join("bin");
            if cmd_dir_nested.exists() {
                paths_to_add.push(cmd_dir_nested);
            }
        }
    }

    // Update current process PATH
    if !paths_to_add.is_empty() {
        if let Ok(current_path) = std::env::var("PATH") {
            let mut current_paths: Vec<PathBuf> = std::env::split_paths(&current_path).collect();
            for p in &paths_to_add {
                if !current_paths.contains(p) {
                    current_paths.push(p.clone());
                }
            }
            if let Ok(new_path) = std::env::join_paths(current_paths) {
                std::env::set_var("PATH", new_path);
            }
        }
    }

    // 4. Update the user PATH variable persistently on Windows using PowerShell
    if !paths_to_add.is_empty() {
        let paths_str: Vec<String> = paths_to_add.iter().map(|p| p.to_string_lossy().to_string()).collect();
        let paths_joined = paths_str.join(";");
        let paths_joined_escaped = paths_joined.replace("'", "''");

        let ps_script = format!(
            "$current = [Environment]::GetEnvironmentVariable('Path', 'User'); \
             $new = $current; \
             $to_add = '{}'.Split(';'); \
             foreach ($p in $to_add) {{ \
                 if ($p -and $current -notlike '*'+$p+'*') {{ \
                     if ($new -and !$new.EndsWith(';')) {{ $new += ';' }}; \
                     $new += $p; \
                 }} \
             }} \
             if ($new -ne $current) {{ \
                 [Environment]::SetEnvironmentVariable('Path', $new, 'User'); \
             }}",
            paths_joined_escaped
        );

        let _ = std::process::Command::new("powershell")
            .args(&["-Command", &ps_script])
            .creation_flags(0x08000000)
            .output();
    }
}

fn log_message(msg: &str) {
    let androflit = scanner::get_androflit_dir();
    let _ = fs::create_dir_all(&androflit);
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(androflit.join("startup.log")) {
        use std::io::Write;
        let _ = writeln!(f, "{}", msg);
    }
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            select_directory,
            select_file,
            scan_project,
            get_connected_devices,
            start_mirroring,
            stop_mirroring,
            get_toolchain_status,
            clear_toolchain_cache,
            fix_project,
            cancel_fix,
            fix_bundled_tools,
            open_cache_folder,
            start_adb_server,
            sync_environment_paths,
            import_tool_from_path
        ])
        .setup(|app| {
            let app_handle = app.handle().clone();
            let path = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
            log_message(&format!("App started. Current dir: {}", path.display()));
            
            tauri::async_runtime::spawn(async move {
                // Auto-install platform-tools & scrcpy on first launch
                let androflit = scanner::get_androflit_dir();
                let adb_missing = !androflit.join("sdk").join("platform-tools").join("adb.exe").exists();
                let scrcpy_missing = !androflit.join("resources").join("scrcpy").join("scrcpy.exe").exists();
                if adb_missing || scrcpy_missing {
                    log_message("First launch detected: auto-installing bundled tools...");
                    let _ = fix_bundled_tools(app_handle.clone()).await;
                }
                // Auto-start ADB server after tools are ready
                let _ = start_adb_server(app_handle.clone());
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn copy_dir_all(src: impl AsRef<Path>, dst: impl AsRef<Path>) -> std::io::Result<()> {
    fs::create_dir_all(&dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        if ty.is_dir() {
            copy_dir_all(entry.path(), dst.as_ref().join(entry.file_name()))?;
        } else {
            fs::copy(entry.path(), dst.as_ref().join(entry.file_name()))?;
        }
    }
    Ok(())
}
