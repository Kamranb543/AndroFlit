# 📱 AndroFlit

<p align="center">
  <img src="public/logo.png" alt="AndroFlit Logo" width="300" />
</p>

**AndroFlit** is a premium, open-source desktop manager designed for React Native and Flutter developers on Windows. It automates the tedious setup of mobile development environments, repairs missing toolchains, and provides high-performance, zero-configuration device screen mirroring directly in one unified, modern dashboard.

---

## ✨ Key Features

1. **📦 Automated Mobile Environment Repair:**
   - Detects React Native and Flutter projects.
   - Automatically downloads, extracts, and configures the exact required **Java Development Kit (JDK 17)** and **Android SDK Command-Line Tools**.
   - Identifies the required `compileSdkVersion` of your loaded project and downloads the corresponding **Android SDK Platform** (e.g. API Level 34) automatically.
2. **🌐 Background License Auto-Acceptance:**
   - Auto-accepts all Android SDK licenses in the background during installation, avoiding silent command-line hangs.
3. **🔌 Zero-Config Screen Mirroring:**
   - Bundles high-performance screen mirroring powered by a local `scrcpy` engine.
   - Run latency-free screen mirroring with one click—no command-line setup required.
4. **⚙️ Persistent Environment Variable Registry:**
   - Automatically and permanently configures user-level environment variables on Windows:
     * Sets **`JAVA_HOME`** pointing to AndroFlit's OpenJDK folder.
     * Sets **`ANDROID_HOME`** pointing to AndroFlit's Android SDK folder.
     * Registers `java`, `javac` (JDK), `adb` (platform-tools), `scrcpy`, and `sdkmanager` (cmdline-tools) directly in your Windows User **`Path`**.
5. **🧹 Deep Cache Cleaner:**
   - Deletes all local downloads, caches, and bundled binaries with one click to let you test your configuration from a starting slate.
6. **🎯 Robust Device Detection:**
   - Filters out adb server start logs and daemon messages to ensure 100% accurate device listing.

---

## 💡 How to Check Your Environment Variables Manually

AndroFlit registers your environment variables persistently directly in the Windows User Registry. To check that they have been set correctly:

### Option A: The Windows GUI (Recommended)
1. Press `Windows Key + R` to open the Run dialog.
2. Type `rundll32.exe sysdm.cpl,EditEnvironmentVariables` and press **Enter**.
3. In the **User variables** panel at the top, verify that:
   - `JAVA_HOME` is set to AndroFlit's JDK path.
   - `ANDROID_HOME` is set to AndroFlit's SDK path.
   - `Path` contains the platform-tools, scrcpy, and JDK folders.

### Option B: Using PowerShell
Open a **new** PowerShell window and run:
```powershell
[Environment]::GetEnvironmentVariable("JAVA_HOME", "User")
[Environment]::GetEnvironmentVariable("ANDROID_HOME", "User")
[Environment]::GetEnvironmentVariable("Path", "User")
```

> [!IMPORTANT]  
> **⚠️ Critical Windows Behavior:**  
> When environment variables are updated, **already open command prompts, VS Code terminals, and editors do not pick up the changes automatically.** 
> You **MUST restart VS Code and close/reopen all active terminals** before running commands like `flutter run` or `adb` on your command line!

---

## 🛠️ Development & Building

### Prerequisites
- [Node.js](https://nodejs.org/) (v16+)
- [Rust & Cargo](https://www.rust-lang.org/tools/install)

### Setup & Run (Development Mode)
1. Install node dependencies:
   ```bash
   npm install
   ```
2. Start the Tauri development app:
   ```bash
   npm run tauri dev
   ```

### Compile Production Executable
To package the app as a standalone production installer (`.msi` and `.exe` bundles):
```bash
npm run tauri build
```
The final installer will be generated in `src-tauri/target/release/bundle/`.

---

## 📝 Architecture

- **Frontend:** React, TypeScript, TailwindCSS/Vanilla CSS, Vite.
- **Backend:** Rust, Tauri v2.
- **Core Dependencies:**
  - `scrcpy` (Mirroring engine)
  - `adb` (Android Debug Bridge)
  - `sdkmanager` (Android SDK platform installer)

---

## 📄 License
This project is open-source and licensed under the MIT License. Feel free to fork, contribute, and keep it growing!
