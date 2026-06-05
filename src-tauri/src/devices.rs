use serde::{Deserialize, Serialize};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use tauri::{AppHandle, Manager};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ConnectedDevice {
    pub id: String,
    pub model: String,
    pub status: String, // "device", "unauthorized", "offline"
}

// Windows creation flag for spawning a detached background process with no window
const CREATE_NO_WINDOW: u32 = 0x08000000;

fn get_local_adb_path(app: &AppHandle) -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        let p = PathBuf::from("C:\\AndroFlit\\sdk\\platform-tools\\adb.exe");
        if p.exists() {
            return p;
        }
    }

    let mut exe_dir = None;
    if let Ok(exe) = std::env::current_exe() {
        exe_dir = exe.parent().map(|p| p.to_path_buf());
    }

    if let Ok(res_dir) = app.path().resource_dir() {
        let p1 = res_dir.join("platform-tools").join("adb.exe");
        let p2 = res_dir.join("resources").join("platform-tools").join("adb.exe");
        let p3 = exe_dir.as_ref().map(|d| d.join("platform-tools").join("adb.exe")).unwrap_or_default();
        let p4 = exe_dir.as_ref().map(|d| d.join("resources").join("platform-tools").join("adb.exe")).unwrap_or_default();

        if p1.exists() { return p1; }
        if p2.exists() { return p2; }
        if p3.exists() { return p3; }
        if p4.exists() { return p4; }
        return res_dir.join("platform-tools").join("adb.exe"); // Fallback
    }
    PathBuf::from("adb")
}

fn get_local_scrcpy_path(app: &AppHandle) -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        let p = PathBuf::from("C:\\AndroFlit\\resources\\scrcpy\\scrcpy.exe");
        if p.exists() {
            return p;
        }
    }

    let mut exe_dir = None;
    if let Ok(exe) = std::env::current_exe() {
        exe_dir = exe.parent().map(|p| p.to_path_buf());
    }

    if let Ok(res_dir) = app.path().resource_dir() {
        let p1 = res_dir.join("scrcpy").join("scrcpy.exe");
        let p2 = res_dir.join("resources").join("scrcpy").join("scrcpy.exe");
        let p3 = exe_dir.as_ref().map(|d| d.join("scrcpy").join("scrcpy.exe")).unwrap_or_default();
        let p4 = exe_dir.as_ref().map(|d| d.join("resources").join("scrcpy").join("scrcpy.exe")).unwrap_or_default();

        if p1.exists() { return p1; }
        if p2.exists() { return p2; }
        if p3.exists() { return p3; }
        if p4.exists() { return p4; }
        return res_dir.join("scrcpy").join("scrcpy.exe"); // Fallback
    }
    PathBuf::from("scrcpy")
}

pub fn list_devices(app: &AppHandle) -> Vec<ConnectedDevice> {
    let adb_path = get_local_adb_path(app);
    let adb_cmd = if adb_path.exists() {
        adb_path.to_string_lossy().to_string()
    } else {
        "adb".to_string() // Fallback to system adb if cached doesn't exist yet
    };

    let output = match Command::new(&adb_cmd)
        .arg("devices")
        .arg("-l")
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    {
        Ok(out) => out,
        Err(_) => return Vec::new(), // ADB is missing entirely
    };

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut devices = Vec::new();
    let mut start_parsing = false;

    for line in stdout.lines() {
        if line.starts_with("List of devices attached") {
            start_parsing = true;
            continue;
        }

        if !start_parsing {
            continue;
        }

        if line.trim().is_empty() {
            continue;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 2 {
            let id = parts[0].to_string();
            let status = parts[1].to_string();
            let mut model = "Android Device".to_string();

            // Parse device properties from -l option (e.g. model:Pixel_4_XL)
            for part in &parts[2..] {
                if part.starts_with("model:") {
                    model = part[6..].replace("_", " ");
                    break;
                }
            }

            devices.push(ConnectedDevice { id, model, status });
        }
    }

    devices
}

pub fn spawn_mirror(device_id: &str, app: &AppHandle) -> Result<String, String> {
    let scrcpy_path = get_local_scrcpy_path(app);

    // Check if scrcpy is installed locally
    if !scrcpy_path.exists() {
        return Err("scrcpy screen mirroring engine is not installed yet. Please wait for it to be packaged.".to_string());
    }

    let adb_path = get_local_adb_path(app);
    let adb_path_str = if adb_path.exists() {
        adb_path.parent().unwrap().to_string_lossy().to_string()
    } else {
        "".to_string()
    };

    // Spawn scrcpy in the background as an independent process
    let mut cmd = Command::new(&scrcpy_path);
    cmd.arg("-s").arg(device_id);

    // If we have a local cached ADB, direct scrcpy to use it
    if !adb_path_str.is_empty() {
        cmd.env(
            "PATH",
            format!(
                "{};{}",
                adb_path_str,
                std::env::var("PATH").unwrap_or_default()
            ),
        );
    }

    // Windows specific: Spawn fully detached process with no window so the tauri app is not waiting
    cmd.creation_flags(CREATE_NO_WINDOW)
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    match cmd.spawn() {
        Ok(_) => Ok("Mirroring started in background successfully!".to_string()),
        Err(e) => Err(format!("Failed to start mirroring process: {}", e)),
    }
}

pub fn stop_mirroring() -> Result<String, String> {
    let mut cmd = Command::new("taskkill");
    cmd.arg("/IM")
        .arg("scrcpy.exe")
        .arg("/F")
        .creation_flags(CREATE_NO_WINDOW);

    match cmd.spawn() {
        Ok(_) => Ok("Stopped mirroring".to_string()),
        Err(e) => Err(format!("Failed to stop mirroring: {}", e)),
    }
}
