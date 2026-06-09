use std::path::Path;
use std::fs;
use std::os::windows::process::CommandExt;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ToolchainStatus {
    pub androflit_dir: String,
    pub jdk_path: String,
    pub sdk_path: String,
    pub scrcpy_path: String,
    pub jdk_version: String,
    pub sdk_platforms: Vec<String>,
    pub cache_size_mb: f64,
    pub adb_healthy: bool,
    pub scrcpy_healthy: bool,
    pub java_home_set: bool,
    pub android_home_set: bool,
    pub jdk_in_path: bool,
    pub sdk_in_path: bool,
    pub scrcpy_in_path: bool,
}

fn get_user_registry_env(var: &str) -> Option<String> {
    let output = std::process::Command::new("reg")
        .args(&["query", "HKCU\\Environment", "/v", var])
        .creation_flags(0x08000000)
        .output()
        .ok()?;
    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            if line.contains(var) {
                if let Some(pos) = line.find("REG_SZ") {
                    return Some(line[pos + 6..].trim().to_string());
                }
                if let Some(pos) = line.find("REG_EXPAND_SZ") {
                    return Some(line[pos + 13..].trim().to_string());
                }
            }
        }
    }
    None
}

pub fn get_dir_size(path: &Path) -> u64 {
    let mut total_size = 0;
    if path.is_dir() {
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    total_size += get_dir_size(&path);
                } else if let Ok(metadata) = entry.metadata() {
                    total_size += metadata.len();
                }
            }
        }
    }
    total_size
}

pub fn check_toolchain_status(app: &tauri::AppHandle) -> ToolchainStatus {
    let androflit = crate::scanner::get_androflit_dir();
    
    // Check JDK directly under C:\AndroFlit starting with "jdk"
    let mut jdk_path_str = String::new();
    let mut jdk_version = "None".to_string();
    if let Ok(entries) = fs::read_dir(&androflit) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    if name.starts_with("jdk") {
                        let java_exe = path.join("bin").join("java.exe");
                        if java_exe.exists() {
                            jdk_path_str = path.to_string_lossy().to_string();
                            jdk_version = name.to_string();
                            break;
                        }
                    }
                }
            }
        }
    }

    // Check SDK platforms cached
    let sdk_path = androflit.join("sdk");
    let platforms_dir = sdk_path.join("platforms");
    let mut sdk_platforms = Vec::new();
    if platforms_dir.exists() {
        if let Ok(entries) = fs::read_dir(platforms_dir) {
            for entry in entries.flatten() {
                if entry.path().is_dir() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.starts_with("android-") {
                        sdk_platforms.push(name[8..].to_string());
                    }
                }
            }
        }
    }

    // Check scrcpy
    let scrcpy_exe = androflit.join("resources").join("scrcpy").join("scrcpy.exe");
    let scrcpy_path_str = if scrcpy_exe.exists() {
        scrcpy_exe.to_string_lossy().to_string()
    } else {
        String::new()
    };

    let total_bytes = get_dir_size(&androflit);
    let cache_size_mb = (total_bytes as f64) / 1_048_576.0;
    let (adb_h, _, _, scrcpy_h, _) = crate::scanner::check_tool_health(app);

    // Environment variables
    let reg_java_home = get_user_registry_env("JAVA_HOME");
    let reg_android_home = get_user_registry_env("ANDROID_HOME");
    let reg_path = get_user_registry_env("Path").unwrap_or_default().to_lowercase();

    let java_home_set = reg_java_home.is_some();
    let android_home_set = reg_android_home.is_some();
    let jdk_in_path = reg_path.contains("jdk") && reg_path.contains("bin");
    let sdk_in_path = reg_path.contains("platform-tools");
    let scrcpy_in_path = reg_path.contains("scrcpy");

    ToolchainStatus {
        androflit_dir: androflit.to_string_lossy().to_string(),
        jdk_path: jdk_path_str,
        sdk_path: if sdk_path.exists() { sdk_path.to_string_lossy().to_string() } else { String::new() },
        scrcpy_path: scrcpy_path_str,
        jdk_version,
        sdk_platforms,
        cache_size_mb,
        adb_healthy: adb_h,
        scrcpy_healthy: scrcpy_h,
        java_home_set,
        android_home_set,
        jdk_in_path,
        sdk_in_path,
        scrcpy_in_path,
    }
}

pub fn wipe_cache(_app: &tauri::AppHandle) -> Result<(), String> {
    let androflit = crate::scanner::get_androflit_dir();
    
    // Attempt to kill adb, scrcpy, and java processes that might be locking files in the cache
    let _ = std::process::Command::new("taskkill")
        .args(&["/IM", "adb.exe", "/F"])
        .creation_flags(0x08000000)
        .output();
    let _ = std::process::Command::new("taskkill")
        .args(&["/IM", "scrcpy.exe", "/F"])
        .creation_flags(0x08000000)
        .output();
    let _ = std::process::Command::new("taskkill")
        .args(&["/IM", "java.exe", "/F"])
        .creation_flags(0x08000000)
        .output();
        
    // Wait a brief moment for processes to release file handles
    std::thread::sleep(std::time::Duration::from_millis(500));

    if androflit.exists() {
        // Try to delete contents individually so that a single locked file doesn't stop the rest
        if let Ok(entries) = fs::read_dir(&androflit) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    let _ = fs::remove_dir_all(&path);
                } else {
                    let _ = fs::remove_file(&path);
                }
            }
        }
    }
    
    // Wiping User Registry environment variables and Path registrations
    let ps_script = "$current = [Environment]::GetEnvironmentVariable('Path', 'User'); \
                     if ($current) { \
                         $paths = $current.Split(';'); \
                         $newPaths = @(); \
                         foreach ($p in $paths) { \
                             if ($p -and $p -notlike '*androflit*') { \
                                 $newPaths += $p; \
                             } \
                         } \
                         $new = $newPaths -join ';'; \
                         [Environment]::SetEnvironmentVariable('Path', $new, 'User'); \
                     } \
                     [Environment]::SetEnvironmentVariable('ANDROID_HOME', $null, 'User'); \
                     [Environment]::SetEnvironmentVariable('JAVA_HOME', $null, 'User');";

    let _ = std::process::Command::new("powershell")
        .args(&["-Command", ps_script])
        .creation_flags(0x08000000)
        .output();

    // Try to restart ADB from resources (if any remains)
    if let Ok(_) = std::process::Command::new("adb").arg("start-server").creation_flags(0x08000000).output() {
        // Do nothing
    }

    Ok(())
}
