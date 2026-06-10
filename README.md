# 📱 AndroFlit

<p align="center">
  <img src="public/logo.png" alt="AndroFlit Logo" width="280" />
</p>

<p align="center">
  <strong>Streamline your mobile environment. Configure toolchains in a single click.</strong><br>
  An ultra-lightweight, standalone workspace utility built to scan, install, and automate Android SDK and JDK configurations for cross-platform workflows.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/License-MIT-blue.svg" alt="License MIT" />
  <img src="https://img.shields.io/badge/Platform-Windows-blue?style=flat&logo=windows" alt="Platform Windows" />
  <img src="https://img.shields.io/badge/Built%20With-Tauri%20%7C%20Rust%20%7C%20React-purple" alt="Tech Stack" />
</p>

---

## ⚡ The Philosophy

Setting up local development environments for **React Native CLI** and **Flutter** shouldn't mean sacrificing your system's memory, battery life, and storage to massive background processes or fighting cryptic path variables.

**AndroFlit is not an IDE or a code editor replacement.** It is a smart, purpose-built companion utility. Instead of forcing you through confusing manual environment configurations, AndroFlit reads what your workspace projects actually require and sets up the precise toolchain dependencies for you—leaving you fully isolated to build inside fast editors like VS Code.

---

## ✨ Core Architecture Ecosystem

### 📦 1. On-Demand Toolchain Provisioning
* **Dynamic Target Parsing:** Select any workspace root folder. The parsing engine scans your Android Gradle Plugins (`build.gradle`), checks your target hooks (`compileSdkVersion`), and flags exact missing versions.
* **Granular Extraction:** Automates background downloads for the specific **Java Development Kit (JDK 17)**, **Android SDK Command-Line Tools**, and target API levels without downloading unnecessary extras.
* **Silent License Pipeline:** Automatically processes and accepts all required Android SDK compiler licenses in the background, neutralizing command-line hangs.

### 🔌 2. High-Performance Device Workspace
* **Zero-Config Screen Mirroring:** Integrates a localized `scrcpy` and `adb` engine directly into the application. Mirror physical Android hardware over high-speed USB layers in real time with absolute zero setup friction.
* **Raw Log Cleaning:** Intelligently isolates and filters out standard `adb` background daemon notifications to guarantee 100% stable, precise attached hardware tracking.

### ⚙️ 3. Persistent Registry Management
* **System-Level Environmental Bindings:** Safely records environment registries across Windows profiles persistently. Registers custom user hooks:
  * **`JAVA_HOME`** $\rightarrow$ Points cleanly to AndroFlit's dynamic OpenJDK repository.
  * **`ANDROID_HOME`** $\rightarrow$ Points directly to AndroFlit's Android SDK profile folder.
* **Binary Paths:** Mounts absolute executable variables for `java`, `javac`, `adb`, `scrcpy`, and `sdkmanager` seamlessly to your Windows User **`Path`**.
* **Isolated Slates:** Built-in deep cache cleanup allows you to wipe all workspace dependencies, local binaries, and cache variables in a single click to reset clean testing states.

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
### Stack
- Tauri V2 (React, Vite, TailwindCSS, TypeScript)
- Rust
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
