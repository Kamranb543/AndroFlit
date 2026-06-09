use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectHealth {
    pub project_type: String, // "ReactNative", "Flutter", "Unknown"
    pub has_android_folder: bool,
    pub compile_sdk: Option<u32>,
    pub target_sdk: Option<u32>,
    pub gradle_version: Option<String>,
    pub required_jdk: u32, // e.g. 17 or 11
    pub jdk_healthy: bool,
    pub sdk_healthy: bool,
    pub adb_healthy: bool,
    pub scrcpy_healthy: bool,
    pub missing_tools: Vec<String>,
    pub sdk_platform_path: Option<String>, // Where SDK Platform was found
}

pub fn get_androflit_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        PathBuf::from("C:\\AndroFlit")
    }
    #[cfg(not(target_os = "windows"))]
    {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".androflit")
    }
}

pub fn check_tool_health(app: &AppHandle) -> (bool, bool, bool, bool, Vec<String>) {
    let androflit = get_androflit_dir();
    
    // Automatically flatten command-line tools if nested
    crate::flatten_cmdline_tools(&androflit);
    
    let mut adb_healthy = false;
    let mut scrcpy_healthy = false;

    let mut exe_dir = None;
    if let Ok(exe) = std::env::current_exe() {
        exe_dir = exe.parent().map(|p| p.to_path_buf());
    }

    let mut adb_paths = Vec::new();
    let mut scrcpy_paths = Vec::new();

    // 1. Check AppHandle resource_dir
    if let Ok(res_dir) = app.path().resource_dir() {
        adb_paths.push(res_dir.join("platform-tools").join("adb.exe"));
        adb_paths.push(res_dir.join("resources").join("platform-tools").join("adb.exe"));
        scrcpy_paths.push(res_dir.join("scrcpy").join("scrcpy.exe"));
        scrcpy_paths.push(res_dir.join("resources").join("scrcpy").join("scrcpy.exe"));
    }

    // 2. Check exe_dir (always runs, even if resource_dir() is Err!)
    if let Some(ref dir) = exe_dir {
        adb_paths.push(dir.join("platform-tools").join("adb.exe"));
        adb_paths.push(dir.join("resources").join("platform-tools").join("adb.exe"));
        adb_paths.push(dir.join("..").join("resources").join("platform-tools").join("adb.exe"));
        
        scrcpy_paths.push(dir.join("scrcpy").join("scrcpy.exe"));
        scrcpy_paths.push(dir.join("resources").join("scrcpy").join("scrcpy.exe"));
        scrcpy_paths.push(dir.join("..").join("resources").join("scrcpy").join("scrcpy.exe"));
    }

    // 3. Check C:\AndroFlit local cache folders as ultimate fallback
    adb_paths.push(androflit.join("sdk").join("platform-tools").join("adb.exe"));
    adb_paths.push(androflit.join("platform-tools").join("adb.exe"));
    adb_paths.push(androflit.join("scrcpy").join("adb.exe"));
    scrcpy_paths.push(androflit.join("resources").join("scrcpy").join("scrcpy.exe"));
    scrcpy_paths.push(androflit.join("scrcpy").join("scrcpy.exe"));

    if adb_paths.iter().any(|p| p.exists()) {
        adb_healthy = true;
    }
    if scrcpy_paths.iter().any(|p| p.exists()) {
        scrcpy_healthy = true;
    }
    let sdk_manager_path = androflit
        .join("sdk")
        .join("cmdline-tools")
        .join("latest")
        .join("bin")
        .join("sdkmanager.bat");

    // Check System ANDROID_HOME
    let mut sdk_healthy = sdk_manager_path.exists();
    if !sdk_healthy {
        if let Ok(env_android) = std::env::var("ANDROID_HOME") {
            let p = PathBuf::from(env_android);
            if p.join("platform-tools").exists() || p.join("cmdline-tools").exists() {
                sdk_healthy = true;
            }
        }
    }

    // Check if any JDK is installed directly in .androflit/ (e.g. jdk-17.0.2/ extracted there)
    let mut jdk_healthy = false;
    
    // Scan the root .androflit directory for any folder containing bin/java.exe
    if androflit.exists() {
        if let Ok(entries) = fs::read_dir(&androflit) {
            for entry in entries.flatten() {
                let ep = entry.path();
                if ep.is_dir() && ep.join("bin").join("java.exe").exists() {
                    jdk_healthy = true;
                    break;
                }
            }
        }
    }

    // Also check .androflit/jdk/ subdirectory (legacy path)
    if !jdk_healthy {
        let jdk_dir = androflit.join("jdk");
        if jdk_dir.exists() {
            if let Ok(entries) = fs::read_dir(&jdk_dir) {
                for entry in entries.flatten() {
                    if entry.path().join("bin").join("java.exe").exists() {
                        jdk_healthy = true;
                        break;
                    }
                }
            }
        }
    }

    // Check System JAVA_HOME
    if !jdk_healthy {
        if let Ok(env_java) = std::env::var("JAVA_HOME") {
            let p = PathBuf::from(env_java);
            if p.join("bin").join("java.exe").exists() {
                jdk_healthy = true;
            }
        }
    }

    let mut missing = Vec::new();
    if !adb_healthy {
        missing.push("ADB (Platform Tools)".to_string());
    }
    if !jdk_healthy {
        missing.push("Java Development Kit (JDK 17)".to_string());
    }
    if !sdk_healthy {
        missing.push("Android Command-Line Tools (sdkmanager)".to_string());
    }
    if !scrcpy_healthy {
        missing.push("scrcpy (Screen Mirroring)".to_string());
    }

    (
        adb_healthy,
        jdk_healthy,
        sdk_healthy,
        scrcpy_healthy,
        missing,
    )
}

fn resolve_flutter_sdk_version(android_dir: &Path) -> Option<u32> {
    let local_properties_path = android_dir.join("local.properties");
    if !local_properties_path.exists() {
        return Some(36); // Default fallback for modern Flutter stable
    }

    if let Ok(content) = fs::read_to_string(&local_properties_path) {
        // 1. Try to find explicit user override in local.properties
        for line in content.lines() {
            if line.starts_with("flutter.compileSdkVersion") {
                if let Some(pos) = line.find('=') {
                    if let Ok(num) = line[pos + 1..].trim().parse::<u32>() {
                        return Some(num);
                    }
                }
            }
        }

        // 2. Try to locate the Flutter SDK path and read its default gradle values
        let mut flutter_sdk_path = None;
        for line in content.lines() {
            if line.starts_with("flutter.sdk") {
                if let Some(pos) = line.find('=') {
                    let path_str = line[pos + 1..].trim().replace("\\\\", "\\").replace("\\", "/");
                    flutter_sdk_path = Some(PathBuf::from(path_str));
                    break;
                }
            }
        }

        if let Some(sdk_path) = flutter_sdk_path {
            let gradle_file = sdk_path.join("packages").join("flutter_tools").join("gradle").join("flutter.gradle");
            if gradle_file.exists() {
                if let Ok(gradle_text) = fs::read_to_string(&gradle_file) {
                    for line in gradle_text.lines() {
                        let l = line.trim();
                        if l.contains("compileSdkVersion") && !l.starts_with("//") && !l.starts_with("/*") {
                            let mut digits = String::new();
                            for c in l.chars() {
                                if c.is_ascii_digit() {
                                    digits.push(c);
                                }
                            }
                            if let Ok(num) = digits.parse::<u32>() {
                                return Some(num);
                            }
                        }
                    }
                }
            }
        }
    }

    Some(36) // Fallback for modern stable Flutter
}

pub fn scan_dir(path_str: &str, app: &AppHandle) -> ProjectHealth {
    let root_path = Path::new(path_str);
    let mut project_type = "Unknown".to_string();
    let mut has_android_folder = false;
    let mut compile_sdk = None;
    let mut target_sdk = None;
    let mut gradle_version = None;
    let mut required_jdk = 17; // Default for modern projects

    if !root_path.exists() {
        let (adb, jdk, sdk, scrcpy, missing) = check_tool_health(app);
        return ProjectHealth {
            project_type,
            has_android_folder,
            compile_sdk,
            target_sdk,
            gradle_version,
            required_jdk,
            jdk_healthy: jdk,
            sdk_healthy: sdk,
            adb_healthy: adb,
            scrcpy_healthy: scrcpy,
            missing_tools: missing,
            sdk_platform_path: None,
        };
    }

    // 1. Detect project type
    let pubspec_path = root_path.join("pubspec.yaml");
    let package_json_path = root_path.join("package.json");
    let android_dir = root_path.join("android");

    if pubspec_path.exists() {
        project_type = "Flutter".to_string();
        has_android_folder = android_dir.exists();
    } else if package_json_path.exists() {
        project_type = "ReactNative".to_string();
        has_android_folder = android_dir.exists();
    } else if android_dir.exists() || root_path.join("build.gradle").exists() {
        project_type = "NativeAndroid".to_string();
        has_android_folder = true;
    }

    // 2. Parse Android properties if folder exists
    let search_dir = if project_type == "ReactNative" || project_type == "Flutter" {
        android_dir.clone()
    } else {
        root_path.to_path_buf()
    };

    if search_dir.exists() {
        // Scan build.gradle or build.gradle.kts for SDK versions
        let app_gradle_path = search_dir.join("app").join("build.gradle");
        let app_gradle_kts_path = search_dir.join("app").join("build.gradle.kts");
        let root_gradle_path = search_dir.join("build.gradle");
        let root_gradle_kts_path = search_dir.join("build.gradle.kts");

        let mut app_gradle_content = String::new();
        if app_gradle_path.exists() {
            let _ = fs::read_to_string(&app_gradle_path).map(|c| app_gradle_content = c);
        } else if app_gradle_kts_path.exists() {
            let _ = fs::read_to_string(&app_gradle_kts_path).map(|c| app_gradle_content = c);
        }
        
        let mut root_gradle_content = String::new();
        if root_gradle_path.exists() {
            let _ = fs::read_to_string(&root_gradle_path).map(|c| root_gradle_content = c);
        } else if root_gradle_kts_path.exists() {
            let _ = fs::read_to_string(&root_gradle_kts_path).map(|c| root_gradle_content = c);
        }

        let combined_content = format!("{}\n{}", app_gradle_content, root_gradle_content);

        if !combined_content.trim().is_empty() {
            compile_sdk = extract_number(&combined_content, r"compileSdk\s*=?\s*(\d+)");
            if compile_sdk.is_none() {
                compile_sdk = extract_number(&combined_content, r"compileSdkVersion\s*=?\s*(\d+)");
            }
            if compile_sdk.is_none() {
                compile_sdk = extract_number(&combined_content, r"flutter\.compileSdkVersion");
            }
            if compile_sdk.is_none() && project_type == "Flutter" {
                compile_sdk = resolve_flutter_sdk_version(&search_dir);
            }

            target_sdk = extract_number(&combined_content, r"targetSdk\s*=?\s*(\d+)");
            if target_sdk.is_none() {
                target_sdk = extract_number(&combined_content, r"targetSdkVersion\s*=?\s*(\d+)");
            }
            if target_sdk.is_none() {
                target_sdk = extract_number(&combined_content, r"flutter\.targetSdkVersion");
            }
        }

        // Scan Gradle wrapper properties
        let wrapper_path = search_dir
            .join("gradle")
            .join("wrapper")
            .join("gradle-wrapper.properties");
        if wrapper_path.exists() {
            if let Ok(properties) = fs::read_to_string(wrapper_path) {
                for line in properties.lines() {
                    if line.starts_with("distributionUrl") {
                        if let Some(pos) = line.find("gradle-") {
                            let sub = &line[pos + 7..];
                            if let Some(end) = sub.find("-") {
                                gradle_version = Some(sub[..end].to_string());
                            }
                        }
                    }
                }
            }
        }
    }

    // 3. Determine required JDK
    if let Some(ref grad_v) = gradle_version {
        if grad_v.starts_with("8") {
            required_jdk = 17;
        } else if grad_v.starts_with("7") {
            required_jdk = 11;
        } else if grad_v.starts_with("6") {
            required_jdk = 8;
        }
    } else if let Some(sdk) = compile_sdk {
        if sdk >= 34 {
            required_jdk = 17;
        } else {
            required_jdk = 11;
        }
    }

    // 4. Check tool health
    let (adb, jdk, sdk, scrcpy, mut missing) = check_tool_health(app);

    // Check if the specific required SDK platform is installed
    // Always check this independently - don't rely on sdk_healthy being true
    // Default to android-34 if compile_sdk could not be parsed from the project
    let mut sdk_platform_path: Option<String> = None;
    let sdk_v = compile_sdk.unwrap_or(34);
    {
        let mut platform_installed = false;

        // 1. Check AndroFlit's own cache: ~/.androflit/sdk/platforms/android-{sdk_v}
        let cache_platform_dir = get_androflit_dir()
            .join("sdk")
            .join("platforms")
            .join(format!("android-{}", sdk_v));
        if cache_platform_dir.exists() {
            platform_installed = true;
            sdk_platform_path = Some(cache_platform_dir.to_string_lossy().to_string());
        }

        // 2. Check system ANDROID_HOME: $ANDROID_HOME/platforms/android-{sdk_v}
        if !platform_installed {
            if let Ok(env_android) = std::env::var("ANDROID_HOME") {
                let sys_platform_dir = PathBuf::from(&env_android)
                    .join("platforms")
                    .join(format!("android-{}", sdk_v));
                if sys_platform_dir.exists() {
                    platform_installed = true;
                    sdk_platform_path = Some(sys_platform_dir.to_string_lossy().to_string());
                }
            }
        }

        // 3. Also check ANDROID_SDK_ROOT (alternate env var)
        if !platform_installed {
            if let Ok(env_sdk) = std::env::var("ANDROID_SDK_ROOT") {
                let sys_platform_dir = PathBuf::from(&env_sdk)
                    .join("platforms")
                    .join(format!("android-{}", sdk_v));
                if sys_platform_dir.exists() {
                    platform_installed = true;
                    sdk_platform_path = Some(sys_platform_dir.to_string_lossy().to_string());
                }
            }
        }

        if !platform_installed {
            missing.push(format!("SDK Platform android-{}", sdk_v));
        }
    }


    let jdk_healthy = jdk; // Simple boolean check for now
    let sdk_healthy = sdk;
    // We only strictly check for platform tools existence in the local cache if they aren't using system SDK.
    // Given the system SDK might already have the platform, we will trust it if sdk_healthy is true.

    ProjectHealth {
        project_type,
        has_android_folder,
        compile_sdk,
        target_sdk,
        gradle_version,
        required_jdk,
        jdk_healthy,
        sdk_healthy,
        adb_healthy: adb,
        scrcpy_healthy: scrcpy,
        missing_tools: missing,
        sdk_platform_path,
    }
}

fn extract_number(content: &str, pattern: &str) -> Option<u32> {
    // Simple helper to avoid importing regex crate for simple parsing
    // We can search for the pattern prefix and take digits
    let mut search_pos = 0;
    while let Some(index) = content[search_pos..].find(pattern.split(r"\s").next().unwrap()) {
        let abs_index = search_pos + index;
        let line_end = content[abs_index..]
            .find('\n')
            .unwrap_or(content.len() - abs_index);
        let line = &content[abs_index..abs_index + line_end];

        let mut digits = String::new();
        for c in line.chars() {
            if c.is_ascii_digit() {
                digits.push(c);
            }
        }
        if let Ok(num) = digits.parse::<u32>() {
            return Some(num);
        }
        search_pos = abs_index + 1;
        if search_pos >= content.len() {
            break;
        }
    }
    None
}
