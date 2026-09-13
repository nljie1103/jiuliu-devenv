use chrono::Utc;
use serde::Serialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    env,
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn hidden_command(program: &str) -> Command {
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ToolInstallation {
    tool: String,
    family: String,
    category: String,
    entry_type: String,
    executable: String,
    version: String,
    source: String,
    active: bool,
    note: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct EnvironmentIssue {
    level: String,
    title: String,
    description: String,
    family: Option<String>,
    penalty: u8,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct EnvironmentVariable {
    name: String,
    value: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct StoragePathInfo {
    id: String,
    label: String,
    path: String,
    purpose: String,
    owner: String,
    lifecycle: String,
    exists: bool,
    planned: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ScanReport {
    generated_at: String,
    hostname: String,
    username: String,
    os: String,
    health_score: u8,
    installations: Vec<ToolInstallation>,
    issues: Vec<EnvironmentIssue>,
    environment_variables: Vec<EnvironmentVariable>,
    path_entries: Vec<String>,
    storage_paths: Vec<StoragePathInfo>,
}

#[derive(Clone, Copy)]
struct ToolSpec {
    command: &'static str,
    family: &'static str,
    category: &'static str,
    entry_type: &'static str,
    args: &'static [&'static str],
    primary: bool,
}

const TOOLS: &[ToolSpec] = &[
    ToolSpec { command: "python", family: "Python", category: "runtime", entry_type: "runtime", args: &["--version"], primary: true },
    ToolSpec { command: "python3", family: "Python", category: "runtime", entry_type: "alternate", args: &["--version"], primary: false },
    ToolSpec { command: "pip", family: "Python", category: "runtime", entry_type: "companion", args: &["--version"], primary: false },
    ToolSpec { command: "py", family: "Python", category: "runtime", entry_type: "companion", args: &["--version"], primary: false },
    ToolSpec { command: "uv", family: "Python", category: "runtime", entry_type: "companion", args: &["--version"], primary: false },
    ToolSpec { command: "pipx", family: "Python", category: "runtime", entry_type: "companion", args: &["--version"], primary: false },
    ToolSpec { command: "conda", family: "Python", category: "runtime", entry_type: "companion", args: &["--version"], primary: false },

    ToolSpec { command: "node", family: "Node.js", category: "runtime", entry_type: "runtime", args: &["--version"], primary: true },
    ToolSpec { command: "npm", family: "Node.js", category: "runtime", entry_type: "companion", args: &["--version"], primary: false },
    ToolSpec { command: "pnpm", family: "Node.js", category: "runtime", entry_type: "companion", args: &["--version"], primary: false },
    ToolSpec { command: "corepack", family: "Node.js", category: "runtime", entry_type: "companion", args: &["--version"], primary: false },
    ToolSpec { command: "yarn", family: "Node.js", category: "runtime", entry_type: "companion", args: &["--version"], primary: false },

    ToolSpec { command: "java", family: "Java", category: "runtime", entry_type: "runtime", args: &["-version"], primary: true },
    ToolSpec { command: "javac", family: "Java", category: "runtime", entry_type: "companion", args: &["-version"], primary: false },
    ToolSpec { command: "php", family: "PHP", category: "runtime", entry_type: "runtime", args: &["-v"], primary: true },
    ToolSpec { command: "dotnet", family: ".NET", category: "runtime", entry_type: "runtime", args: &["--version"], primary: true },
    ToolSpec { command: "go", family: "Go", category: "runtime", entry_type: "runtime", args: &["version"], primary: true },
    ToolSpec { command: "rustc", family: "Rust", category: "runtime", entry_type: "runtime", args: &["--version"], primary: true },
    ToolSpec { command: "cargo", family: "Rust", category: "runtime", entry_type: "companion", args: &["--version"], primary: false },
    ToolSpec { command: "rustup", family: "Rust", category: "runtime", entry_type: "companion", args: &["--version"], primary: false },
    ToolSpec { command: "ruby", family: "Ruby", category: "runtime", entry_type: "runtime", args: &["--version"], primary: true },
    ToolSpec { command: "deno", family: "Deno", category: "runtime", entry_type: "runtime", args: &["--version"], primary: true },
    ToolSpec { command: "bun", family: "Bun", category: "runtime", entry_type: "runtime", args: &["--version"], primary: true },

    ToolSpec { command: "gcc", family: "GCC", category: "toolchain", entry_type: "toolchain", args: &["--version"], primary: true },
    ToolSpec { command: "g++", family: "GCC", category: "toolchain", entry_type: "companion", args: &["--version"], primary: false },
    ToolSpec { command: "clang", family: "LLVM/Clang", category: "toolchain", entry_type: "toolchain", args: &["--version"], primary: true },
    ToolSpec { command: "cmake", family: "CMake", category: "toolchain", entry_type: "toolchain", args: &["--version"], primary: true },
    ToolSpec { command: "ninja", family: "Ninja", category: "toolchain", entry_type: "toolchain", args: &["--version"], primary: true },
    ToolSpec { command: "mvn", family: "Maven", category: "toolchain", entry_type: "toolchain", args: &["--version"], primary: true },
    ToolSpec { command: "gradle", family: "Gradle", category: "toolchain", entry_type: "toolchain", args: &["--version"], primary: true },

    ToolSpec { command: "code", family: "VS Code", category: "ide", entry_type: "application", args: &["--version"], primary: true },
    ToolSpec { command: "code-insiders", family: "VS Code Insiders", category: "ide", entry_type: "application", args: &["--version"], primary: true },
    ToolSpec { command: "cursor", family: "Cursor", category: "ide", entry_type: "application", args: &["--version"], primary: true },
    ToolSpec { command: "zed", family: "Zed", category: "ide", entry_type: "application", args: &["--version"], primary: true },

    ToolSpec { command: "codex", family: "Codex", category: "ai", entry_type: "cli", args: &["--version"], primary: true },
    ToolSpec { command: "claude", family: "Claude Code", category: "ai", entry_type: "cli", args: &["--version"], primary: true },
    ToolSpec { command: "gemini", family: "Gemini CLI", category: "ai", entry_type: "cli", args: &["--version"], primary: true },
    ToolSpec { command: "aider", family: "Aider", category: "ai", entry_type: "cli", args: &["--version"], primary: true },
    ToolSpec { command: "opencode", family: "OpenCode", category: "ai", entry_type: "cli", args: &["--version"], primary: true },
    ToolSpec { command: "workbuddy", family: "WorkBuddy", category: "ai", entry_type: "cli", args: &["--version"], primary: true },

    ToolSpec { command: "git", family: "Git", category: "devtools", entry_type: "cli", args: &["--version"], primary: true },
    ToolSpec { command: "gh", family: "GitHub CLI", category: "devtools", entry_type: "cli", args: &["--version"], primary: true },
    ToolSpec { command: "ssh", family: "SSH", category: "devtools", entry_type: "cli", args: &["-V"], primary: true },
    ToolSpec { command: "pwsh", family: "PowerShell", category: "devtools", entry_type: "cli", args: &["-NoProfile", "-Command", "$PSVersionTable.PSVersion.ToString()"], primary: true },
    ToolSpec { command: "powershell", family: "Windows PowerShell", category: "devtools", entry_type: "cli", args: &["-NoProfile", "-Command", "$PSVersionTable.PSVersion.ToString()"], primary: true },
    ToolSpec { command: "wsl", family: "WSL", category: "devtools", entry_type: "cli", args: &["--version"], primary: true },
    ToolSpec { command: "docker", family: "Docker", category: "devtools", entry_type: "cli", args: &["--version"], primary: true },
    ToolSpec { command: "podman", family: "Podman", category: "devtools", entry_type: "cli", args: &["--version"], primary: true },
    ToolSpec { command: "nmap", family: "Nmap", category: "devtools", entry_type: "cli", args: &["--version"], primary: true },

    ToolSpec { command: "adb", family: "ADB", category: "sdk", entry_type: "sdk", args: &["version"], primary: true },
    ToolSpec { command: "nvcc", family: "CUDA", category: "sdk", entry_type: "sdk", args: &["--version"], primary: true },
    ToolSpec { command: "mysql", family: "MySQL", category: "sdk", entry_type: "service", args: &["--version"], primary: true },
    ToolSpec { command: "psql", family: "PostgreSQL", category: "sdk", entry_type: "service", args: &["--version"], primary: true },
    ToolSpec { command: "redis-server", family: "Redis", category: "sdk", entry_type: "service", args: &["--version"], primary: true },
    ToolSpec { command: "aws", family: "AWS CLI", category: "sdk", entry_type: "cli", args: &["--version"], primary: true },
    ToolSpec { command: "az", family: "Azure CLI", category: "sdk", entry_type: "cli", args: &["--version"], primary: true },
    ToolSpec { command: "gcloud", family: "Google Cloud CLI", category: "sdk", entry_type: "cli", args: &["--version"], primary: true },
];

fn output_text(output: &Output) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if stdout.is_empty() { stderr } else { stdout }
}

fn command_output(program: &str, args: &[&str]) -> Option<Output> {
    hidden_command(program).args(args).output().ok()
}

fn quote_cmd_arg(value: &str) -> String {
    if value.contains(' ') || value.contains('&') || value.contains('(') || value.contains(')') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

fn path_command_output(path: &str, args: &[&str]) -> Option<Output> {
    let extension = Path::new(path)
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    if extension == "cmd" || extension == "bat" {
        let mut line = format!("\"{}\"", path.replace('"', "\"\""));
        for arg in args {
            line.push(' ');
            line.push_str(&quote_cmd_arg(arg));
        }
        hidden_command("cmd.exe")
            .args(["/d", "/s", "/c", &line])
            .output()
            .ok()
    } else {
        hidden_command(path).args(args).output().ok()
    }
}

fn first_nonempty_line(text: &str) -> String {
    text.lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("")
        .trim()
        .to_string()
}

fn run_command_version(path: &str, args: &[&str]) -> String {
    path_command_output(path, args)
        .map(|output| first_nonempty_line(&output_text(&output)))
        .unwrap_or_default()
}

fn where_paths(command: &str) -> Vec<String> {
    let output = match command_output("where.exe", &[command]) {
        Some(output) if output.status.success() => output,
        _ => return Vec::new(),
    };

    let raw = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect::<Vec<_>>();

    let lowered = raw.iter().map(|value| value.to_lowercase()).collect::<HashSet<_>>();
    let mut seen = HashSet::new();
    let mut result = Vec::new();

    for path in raw {
        let p = Path::new(&path);
        let has_extension = p.extension().is_some();
        if !has_extension {
            let cmd_twin = format!("{}.cmd", path).to_lowercase();
            let bat_twin = format!("{}.bat", path).to_lowercase();
            if lowered.contains(&cmd_twin) || lowered.contains(&bat_twin) {
                continue;
            }
        }

        let key = path.to_lowercase();
        if seen.insert(key) {
            result.push(path);
        }
    }

    result
}

fn is_windows_app_alias(path: &str) -> bool {
    path.to_ascii_lowercase().contains("\\microsoft\\windowsapps\\")
}

fn looks_like_failed_alias(version: &str) -> bool {
    let value = version.to_ascii_lowercase();
    value.contains("not found") || value.contains("microsoft store") || value.contains("app execution aliases")
}

fn path_source(path: &str) -> String {
    let lower = path.to_ascii_lowercase();
    if is_windows_app_alias(path) {
        "Windows App Alias".to_string()
    } else if lower.contains("\\.cargo\\bin\\") {
        "Cargo / rustup".to_string()
    } else if lower.contains("\\program files\\nodejs\\") {
        "Node.js installation".to_string()
    } else if lower.contains("\\microsoft\\winget\\packages\\") {
        "WinGet".to_string()
    } else {
        "PATH".to_string()
    }
}

fn scan_command_tools() -> Vec<ToolInstallation> {
    let mut installations = Vec::new();
    let mut active_family = HashSet::new();
    let mut seen = HashSet::new();

    for spec in TOOLS {
        for path in where_paths(spec.command) {
            let version = run_command_version(&path, spec.args);
            let alias = is_windows_app_alias(&path) || looks_like_failed_alias(&version);
            let entry_type = if alias { "alias" } else { spec.entry_type };
            let active = spec.primary && !alias && active_family.insert(spec.family.to_string());
            let key = format!("{}|{}|{}", spec.family, path.to_lowercase(), entry_type);
            if !seen.insert(key) {
                continue;
            }

            installations.push(ToolInstallation {
                tool: spec.command.to_string(),
                family: spec.family.to_string(),
                category: spec.category.to_string(),
                entry_type: entry_type.to_string(),
                executable: path.clone(),
                version: if version.is_empty() { "已检测到".to_string() } else { version },
                source: path_source(&path),
                active,
                note: if alias { Some("系统应用执行别名，不是独立安装版本。".to_string()) } else { None },
            });
        }
    }

    installations
}

fn powershell_json(script: &str) -> Option<Value> {
    let output = command_output(
        "powershell.exe",
        &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script],
    )?;
    if !output.status.success() {
        return None;
    }

    let text = String::from_utf8_lossy(&output.stdout)
        .trim_start_matches('\u{feff}')
        .trim()
        .to_string();
    if text.is_empty() {
        return Some(Value::Array(Vec::new()));
    }
    serde_json::from_str(&text).ok()
}

fn json_array(value: Value) -> Vec<Value> {
    match value {
        Value::Array(items) => items,
        Value::Null => Vec::new(),
        item => vec![item],
    }
}

fn string_field(value: &Value, name: &str) -> String {
    value.get(name).and_then(Value::as_str).unwrap_or("").trim().to_string()
}

fn classify_installed_app(display_name: &str) -> Option<(String, String)> {
    let lower = display_name.to_ascii_lowercase();

    let exact = |family: &str, category: &str| Some((family.to_string(), category.to_string()));

    if lower.contains("visual studio code") { return exact("VS Code", "ide"); }
    if lower == "cursor" || lower.starts_with("cursor ") { return exact("Cursor", "ide"); }
    if lower.contains("android studio") { return exact("Android Studio", "ide"); }
    if lower.contains("intellij idea") { return exact("IntelliJ IDEA", "ide"); }
    if lower.contains("pycharm") { return exact("PyCharm", "ide"); }
    if lower.contains("clion") { return exact("CLion", "ide"); }
    if lower.contains("webstorm") { return exact("WebStorm", "ide"); }
    if lower.contains("rider") { return exact("Rider", "ide"); }
    if lower.contains("goland") { return exact("GoLand", "ide"); }
    if lower.contains("phpstorm") { return exact("PhpStorm", "ide"); }
    if lower.contains("datagrip") { return exact("DataGrip", "ide"); }
    if lower.contains("zed") { return exact("Zed", "ide"); }
    if lower.contains("sublime text") { return exact("Sublime Text", "ide"); }
    if lower.contains("notepad++") { return exact("Notepad++", "ide"); }
    if lower.contains("010 editor") { return exact("010 Editor", "ide"); }
    if lower.contains("visual studio") && !lower.contains("installer") && !lower.contains("build tools") {
        return exact("Visual Studio", "ide");
    }

    if lower.contains("chatgpt") { return exact("ChatGPT", "ai"); }
    if lower.contains("claude") { return exact("Claude", "ai"); }
    if lower.contains("workbuddy") { return exact("WorkBuddy", "ai"); }
    if lower.contains("codex") { return exact("Codex", "ai"); }
    if lower.contains("gemini") { return exact("Gemini", "ai"); }

    if lower.contains("docker desktop") { return exact("Docker", "devtools"); }
    if lower.contains("podman") { return exact("Podman", "devtools"); }
    if lower == "git" || lower.starts_with("git version") { return exact("Git", "devtools"); }

    if lower.starts_with("python ") && !lower.contains("launcher") { return exact("Python", "runtime"); }
    if lower == "node.js" || lower.starts_with("node.js ") { return exact("Node.js", "runtime"); }
    if (lower.contains("jdk") || lower.contains("java se")) && !lower.contains("javascript") { return exact("Java", "runtime"); }
    if lower.contains("ruby") && lower.contains("installer") { return exact("Ruby", "runtime"); }

    if lower.starts_with("cmake") { return exact("CMake", "toolchain"); }
    if lower.contains("llvm") { return exact("LLVM/Clang", "toolchain"); }

    if lower.contains("mysql") { return exact("MySQL", "sdk"); }
    if lower.contains("postgresql") { return exact("PostgreSQL", "sdk"); }
    if lower.contains("redis") { return exact("Redis", "sdk"); }
    if lower.contains("cuda") { return exact("CUDA", "sdk"); }
    if lower.contains("android sdk") { return exact("Android SDK", "sdk"); }

    None
}

fn scan_registry_apps() -> Vec<ToolInstallation> {
    let script = r#"
$ErrorActionPreference='SilentlyContinue'
$paths=@(
 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*',
 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*',
 'HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*'
)
$items=Get-ItemProperty $paths | Where-Object { $_.DisplayName } | Select-Object DisplayName,DisplayVersion,InstallLocation,DisplayIcon,Publisher
ConvertTo-Json -InputObject @($items) -Compress
"#;

    let Some(value) = powershell_json(script) else { return Vec::new(); };
    let mut result = Vec::new();

    for item in json_array(value) {
        let display_name = string_field(&item, "DisplayName");
        let Some((family, category)) = classify_installed_app(&display_name) else { continue; };
        let version = string_field(&item, "DisplayVersion");
        let install_location = string_field(&item, "InstallLocation");
        let display_icon = string_field(&item, "DisplayIcon");
        let publisher = string_field(&item, "Publisher");
        let path = if !install_location.is_empty() { install_location } else { display_icon };

        result.push(ToolInstallation {
            tool: display_name.clone(),
            family,
            category,
            entry_type: "installation".to_string(),
            executable: path,
            version: if version.is_empty() { display_name.clone() } else { version },
            source: "Windows Registry".to_string(),
            active: false,
            note: if publisher.is_empty() { None } else { Some(publisher) },
        });
    }

    result
}

fn classify_appx(name: &str) -> Option<(String, String)> {
    let lower = name.to_ascii_lowercase();
    if lower.contains("chatgpt") || lower.contains("openai") { return Some(("ChatGPT".to_string(), "ai".to_string())); }
    if lower.contains("claude") || lower.contains("anthropic") { return Some(("Claude".to_string(), "ai".to_string())); }
    if lower.contains("workbuddy") { return Some(("WorkBuddy".to_string(), "ai".to_string())); }
    if lower.contains("codex") { return Some(("Codex".to_string(), "ai".to_string())); }
    None
}

fn scan_appx_apps() -> Vec<ToolInstallation> {
    let script = r#"
$ErrorActionPreference='SilentlyContinue'
$items=Get-AppxPackage | Where-Object {
 $_.Name -match 'ChatGPT|OpenAI|Claude|Anthropic|WorkBuddy|Codex' -or
 $_.PackageFullName -match 'ChatGPT|OpenAI|Claude|Anthropic|WorkBuddy|Codex'
} | Select-Object Name,@{n='Version';e={$_.Version.ToString()}},InstallLocation,PackageFullName
ConvertTo-Json -InputObject @($items) -Compress
"#;

    let Some(value) = powershell_json(script) else { return Vec::new(); };
    let mut result = Vec::new();
    for item in json_array(value) {
        let name = string_field(&item, "Name");
        let package = string_field(&item, "PackageFullName");
        let Some((family, category)) = classify_appx(&format!("{name} {package}")) else { continue; };
        result.push(ToolInstallation {
            tool: name,
            family,
            category,
            entry_type: "application".to_string(),
            executable: string_field(&item, "InstallLocation"),
            version: string_field(&item, "Version"),
            source: "Microsoft Store / AppX".to_string(),
            active: false,
            note: Some(package),
        });
    }
    result
}

fn scan_visual_studio() -> Vec<ToolInstallation> {
    let pf86 = env::var("ProgramFiles(x86)").unwrap_or_else(|_| "C:\\Program Files (x86)".to_string());
    let vswhere = Path::new(&pf86).join("Microsoft Visual Studio").join("Installer").join("vswhere.exe");
    if !vswhere.exists() {
        return Vec::new();
    }

    let Some(output) = hidden_command(vswhere.to_string_lossy().as_ref())
        .args(["-all", "-format", "json"])
        .output()
        .ok() else { return Vec::new(); };
    if !output.status.success() {
        return Vec::new();
    }
    let Ok(value) = serde_json::from_slice::<Value>(&output.stdout) else { return Vec::new(); };
    let mut result = Vec::new();

    for item in json_array(value) {
        let product_id = string_field(&item, "productId");
        let display_name = string_field(&item, "displayName");
        let installation_path = string_field(&item, "installationPath");
        let installation_version = string_field(&item, "installationVersion");
        if installation_path.is_empty() {
            continue;
        }

        if product_id.contains("BuildTools") || display_name.contains("生成工具") || display_name.contains("Build Tools") {
            result.push(ToolInstallation {
                tool: "vswhere".to_string(),
                family: "MSVC".to_string(),
                category: "toolchain".to_string(),
                entry_type: "suite".to_string(),
                executable: installation_path.clone(),
                version: if installation_version.is_empty() { display_name.clone() } else { format!("{} · {}", display_name, installation_version) },
                source: "Visual Studio Installer".to_string(),
                active: false,
                note: Some("Visual Studio Build Tools 实例".to_string()),
            });
        } else if display_name.contains("Visual Studio") {
            result.push(ToolInstallation {
                tool: "vswhere".to_string(),
                family: "Visual Studio".to_string(),
                category: "ide".to_string(),
                entry_type: "application".to_string(),
                executable: installation_path.clone(),
                version: if installation_version.is_empty() { display_name.clone() } else { format!("{} · {}", display_name, installation_version) },
                source: "Visual Studio Installer".to_string(),
                active: false,
                note: None,
            });
        }

        let msvc_root = Path::new(&installation_path).join("VC").join("Tools").join("MSVC");
        if let Ok(entries) = fs::read_dir(msvc_root) {
            for entry in entries.flatten() {
                if entry.path().is_dir() {
                    let version = entry.file_name().to_string_lossy().to_string();
                    result.push(ToolInstallation {
                        tool: "cl".to_string(),
                        family: "MSVC".to_string(),
                        category: "toolchain".to_string(),
                        entry_type: "toolchain".to_string(),
                        executable: entry.path().to_string_lossy().to_string(),
                        version: format!("MSVC {version}"),
                        source: "Visual Studio Installer".to_string(),
                        active: false,
                        note: None,
                    });
                }
            }
        }

        let msbuild = Path::new(&installation_path).join("MSBuild").join("Current").join("Bin").join("MSBuild.exe");
        if msbuild.exists() {
            result.push(ToolInstallation {
                tool: "MSBuild".to_string(),
                family: "MSBuild".to_string(),
                category: "toolchain".to_string(),
                entry_type: "toolchain".to_string(),
                executable: msbuild.to_string_lossy().to_string(),
                version: if installation_version.is_empty() { "MSBuild".to_string() } else { format!("MSBuild {installation_version}") },
                source: "Visual Studio Installer".to_string(),
                active: false,
                note: None,
            });
        }
    }

    result
}

fn scan_windows_sdk() -> Vec<ToolInstallation> {
    let pf86 = env::var("ProgramFiles(x86)").unwrap_or_else(|_| "C:\\Program Files (x86)".to_string());
    let root = Path::new(&pf86).join("Windows Kits").join("10");
    let lib = root.join("Lib");
    let mut result = Vec::new();

    if let Ok(entries) = fs::read_dir(&lib) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let version = entry.file_name().to_string_lossy().to_string();
            if !version.starts_with("10.") {
                continue;
            }
            result.push(ToolInstallation {
                tool: "Windows SDK".to_string(),
                family: "Windows SDK".to_string(),
                category: "toolchain".to_string(),
                entry_type: "sdk".to_string(),
                executable: root.to_string_lossy().to_string(),
                version,
                source: "Windows Kits".to_string(),
                active: false,
                note: None,
            });
        }
    }

    result
}

fn parse_bracket_path(line: &str) -> (String, String) {
    if let (Some(start), Some(end)) = (line.rfind('['), line.rfind(']')) {
        if end > start {
            return (line[..start].trim().to_string(), line[start + 1..end].trim().to_string());
        }
    }
    (line.trim().to_string(), String::new())
}

fn scan_dotnet_details() -> Vec<ToolInstallation> {
    let Some(dotnet) = where_paths("dotnet").into_iter().next() else { return Vec::new(); };
    let mut result = Vec::new();

    if let Some(output) = path_command_output(&dotnet, &["--list-sdks"]) {
        for line in output_text(&output).lines().filter(|line| !line.trim().is_empty()) {
            let (version, path) = parse_bracket_path(line);
            result.push(ToolInstallation {
                tool: "dotnet-sdk".to_string(),
                family: ".NET".to_string(),
                category: "runtime".to_string(),
                entry_type: "sdk".to_string(),
                executable: path,
                version: format!("SDK {version}"),
                source: ".NET host".to_string(),
                active: false,
                note: None,
            });
        }
    }

    if let Some(output) = path_command_output(&dotnet, &["--list-runtimes"]) {
        for line in output_text(&output).lines().filter(|line| !line.trim().is_empty()) {
            let (version, path) = parse_bracket_path(line);
            result.push(ToolInstallation {
                tool: "dotnet-runtime".to_string(),
                family: ".NET".to_string(),
                category: "runtime".to_string(),
                entry_type: "runtime-component".to_string(),
                executable: path,
                version,
                source: ".NET host".to_string(),
                active: false,
                note: None,
            });
        }
    }

    result
}

fn dedupe_installations(items: Vec<ToolInstallation>) -> Vec<ToolInstallation> {
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for item in items {
        let key = format!(
            "{}|{}|{}|{}|{}",
            item.family.to_lowercase(),
            item.category,
            item.entry_type,
            item.executable.to_lowercase(),
            item.version.to_lowercase()
        );
        if seen.insert(key) {
            result.push(item);
        }
    }
    result
}

fn category_rank(category: &str) -> u8 {
    match category {
        "runtime" => 0,
        "toolchain" => 1,
        "ide" => 2,
        "ai" => 3,
        "devtools" => 4,
        "sdk" => 5,
        _ => 9,
    }
}

fn entry_rank(entry_type: &str) -> u8 {
    match entry_type {
        "runtime" | "toolchain" | "application" | "cli" | "service" => 0,
        "installation" | "suite" | "sdk" => 1,
        "runtime-component" => 2,
        "companion" => 3,
        "alternate" => 4,
        "alias" => 5,
        _ => 6,
    }
}

fn scan_tools() -> Vec<ToolInstallation> {
    let mut items = scan_command_tools();
    items.extend(scan_registry_apps());
    items.extend(scan_appx_apps());
    items.extend(scan_visual_studio());
    items.extend(scan_windows_sdk());
    items.extend(scan_dotnet_details());

    let mut items = dedupe_installations(items);
    items.sort_by(|a, b| {
        category_rank(&a.category)
            .cmp(&category_rank(&b.category))
            .then(a.family.cmp(&b.family))
            .then(b.active.cmp(&a.active))
            .then(entry_rank(&a.entry_type).cmp(&entry_rank(&b.entry_type)))
            .then(a.version.cmp(&b.version))
    });
    items
}

fn path_entries() -> Vec<String> {
    env::var_os("PATH")
        .map(|value| {
            env::split_paths(&value)
                .map(|path| path.to_string_lossy().trim().to_string())
                .filter(|path| !path.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn environment_variables() -> Vec<EnvironmentVariable> {
    [
        "JAVA_HOME", "PYTHONHOME", "PYTHONPATH", "NODE_PATH", "GOPATH", "GOROOT",
        "CARGO_HOME", "RUSTUP_HOME", "CUDA_PATH", "ANDROID_HOME", "ANDROID_SDK_ROOT",
    ]
    .iter()
    .filter_map(|name| {
        env::var(name).ok().map(|value| EnvironmentVariable {
            name: (*name).to_string(),
            value,
        })
    })
    .collect()
}

fn is_soft_missing_path(path: &str) -> bool {
    let lower = path.to_ascii_lowercase().replace('/', "\\");
    lower.ends_with("\\.dotnet\\tools")
        || lower.ends_with("\\appdata\\roaming\\npm")
        || lower.contains("\\windowsapps")
}

fn analyze(installations: &[ToolInstallation], paths: &[String], variables: &[EnvironmentVariable]) -> Vec<EnvironmentIssue> {
    let mut issues = Vec::new();
    let mut grouped: BTreeMap<&str, Vec<&ToolInstallation>> = BTreeMap::new();

    for item in installations {
        grouped.entry(&item.family).or_default().push(item);
    }

    for family in ["Python", "Node.js", "Java", "PHP", ".NET", "Go", "Rust", "Ruby", "Deno", "Bun"] {
        let items = grouped.get(family).cloned().unwrap_or_default();
        let real_runtime = items
            .iter()
            .filter(|item| item.entry_type == "runtime" && item.source != "Windows App Alias")
            .copied()
            .collect::<Vec<_>>();
        if real_runtime.len() > 1 {
            let active = real_runtime.iter().find(|item| item.active).map(|item| item.version.as_str()).unwrap_or("未知");
            let locations = real_runtime
                .iter()
                .map(|item| item.executable.as_str())
                .take(3)
                .collect::<Vec<_>>()
                .join("；");
            issues.push(EnvironmentIssue {
                level: "warning".to_string(),
                title: format!("{family} 存在多个 PATH 运行时"),
                description: format!("当前生效：{active}。检测到 {} 个真实运行入口：{}{}", real_runtime.len(), locations, if real_runtime.len() > 3 { "……" } else { "" }),
                family: Some(family.to_string()),
                penalty: 8,
            });
        }

        let aliases = items.iter().filter(|item| item.entry_type == "alias").count();
        if aliases > 0 {
            issues.push(EnvironmentIssue {
                level: "warning".to_string(),
                title: format!("{family} 存在系统别名"),
                description: format!("检测到 {aliases} 个 Windows App Alias / 非真实运行入口。别名不会被计为独立安装版本。"),
                family: Some(family.to_string()),
                penalty: if family == "Python" { 3 } else { 1 },
            });
        }
    }

    let mut path_seen = HashSet::new();
    for path in paths {
        let normalized = path.trim_end_matches(&['\\', '/'][..]).to_lowercase();
        if !normalized.is_empty() && !path_seen.insert(normalized) {
            issues.push(EnvironmentIssue {
                level: "warning".to_string(),
                title: "PATH 存在重复项".to_string(),
                description: format!("重复路径：{path}"),
                family: None,
                penalty: 5,
            });
        }
    }

    for path in paths {
        if path.contains('%') || Path::new(path).exists() {
            continue;
        }
        if is_soft_missing_path(path) {
            issues.push(EnvironmentIssue {
                level: "info".to_string(),
                title: "PATH 目录当前不存在".to_string(),
                description: format!("目录暂不存在：{path}。这是常见的按需生成目录，不计入健康度扣分。"),
                family: None,
                penalty: 0,
            });
        } else {
            issues.push(EnvironmentIssue {
                level: "warning".to_string(),
                title: "PATH 包含失效目录".to_string(),
                description: format!("目录不存在：{path}"),
                family: None,
                penalty: 3,
            });
        }
    }

    if let Some(java_home) = variables.iter().find(|item| item.name == "JAVA_HOME") {
        let java_exe = Path::new(&java_home.value).join("bin").join("java.exe");
        if !java_exe.exists() {
            issues.push(EnvironmentIssue {
                level: "error".to_string(),
                title: "JAVA_HOME 无效".to_string(),
                description: format!("JAVA_HOME 指向 {}，但其中没有 bin\\java.exe。", java_home.value),
                family: Some("Java".to_string()),
                penalty: 18,
            });
        }
    }

    if issues.is_empty() {
        issues.push(EnvironmentIssue {
            level: "info".to_string(),
            title: "未发现明显冲突".to_string(),
            description: "当前只读扫描范围内没有发现明显的 PATH 或环境变量冲突。".to_string(),
            family: None,
            penalty: 0,
        });
    }

    issues
}

fn health_score(issues: &[EnvironmentIssue]) -> u8 {
    let penalty: i32 = issues.iter().map(|issue| issue.penalty as i32).sum();
    (100 - penalty).clamp(0, 100) as u8
}

fn storage_paths() -> Vec<StoragePathInfo> {
    let local = env::var("LOCALAPPDATA").unwrap_or_else(|_| "%LOCALAPPDATA%".to_string());
    let app_root = PathBuf::from(&local).join("Jiuliu").join("DevEnv");
    let framework_root = PathBuf::from(&local).join("org.jiuliu.devenv");
    let tauri_nsis = PathBuf::from(&local).join("tauri").join("NSIS");

    let planned = [
        ("app-root", "应用数据根目录", app_root.clone(), "配置、索引和所有 DevEnv 自有数据的唯一根目录", "DevEnv", "按需创建；卸载时可统一清理"),
        ("environments", "托管环境目录", app_root.join("Environments"), "未来安装的 Python / Node / Java / PHP 等托管环境", "DevEnv", "仅首次安装环境时创建；可在 v0.2 改到 D 盘"),
        ("shims", "Shim 目录", app_root.join("shims"), "未来 PATH 只加入这一处，用于版本切换", "DevEnv", "首次接管 Runtime 时创建"),
        ("downloads", "下载目录", app_root.join("downloads"), "官方安装包下载与 .part 临时文件", "DevEnv", "默认安装成功后删除，可选保留缓存"),
        ("cache", "元数据缓存", app_root.join("cache"), "版本列表、manifest 等可再生成数据", "DevEnv", "可随时清空，不影响已安装环境"),
        ("staging", "安装过渡目录", app_root.join("staging"), "下载完成后的解压、校验与安装事务临时目录", "DevEnv", "安装成功/失败均自动清理；异常退出后下次启动回收"),
        ("transactions", "回滚记录", app_root.join("transactions"), "PATH / 环境变量 / 安装事务变更记录", "DevEnv", "只有发生写操作时创建"),
        ("logs", "日志目录", app_root.join("logs"), "诊断和安装日志", "DevEnv", "按需创建并提供一键清理"),
    ];

    let mut result = planned
        .into_iter()
        .map(|(id, label, path, purpose, owner, lifecycle)| StoragePathInfo {
            id: id.to_string(),
            label: label.to_string(),
            path: path.to_string_lossy().to_string(),
            purpose: purpose.to_string(),
            owner: owner.to_string(),
            lifecycle: lifecycle.to_string(),
            exists: path.exists(),
            planned: true,
        })
        .collect::<Vec<_>>();

    result.push(StoragePathInfo {
        id: "framework-webview".to_string(),
        label: "Tauri / WebView2 数据".to_string(),
        path: framework_root.to_string_lossy().to_string(),
        purpose: "窗口渲染所需的 WebView2 profile / cache。v0.1.x 唯一可能由程序框架自动创建的数据目录。".to_string(),
        owner: "Tauri / WebView2".to_string(),
        lifecycle: "框架自动管理；后续会在软件内提供明确的缓存清理入口".to_string(),
        exists: framework_root.exists(),
        planned: false,
    });

    result.push(StoragePathInfo {
        id: "build-nsis".to_string(),
        label: "NSIS 构建缓存（开发者）".to_string(),
        path: tauri_nsis.to_string_lossy().to_string(),
        purpose: "仅用于从源码构建 Setup.exe，不属于最终软件运行数据。".to_string(),
        owner: "Tauri CLI".to_string(),
        lifecycle: "手动预置后跨版本复用；普通最终用户不需要此目录".to_string(),
        exists: tauri_nsis.exists(),
        planned: false,
    });

    result
}

#[tauri::command]
fn scan_environment() -> ScanReport {
    let installations = scan_tools();
    let path_entries = path_entries();
    let environment_variables = environment_variables();
    let issues = analyze(&installations, &path_entries, &environment_variables);

    ScanReport {
        generated_at: Utc::now().to_rfc3339(),
        hostname: hostname::get()
            .map(|value| value.to_string_lossy().to_string())
            .unwrap_or_else(|_| "Unknown".to_string()),
        username: env::var("USERNAME").unwrap_or_else(|_| "Unknown".to_string()),
        os: format!("Windows {}", env::consts::ARCH),
        health_score: health_score(&issues),
        installations,
        issues,
        environment_variables,
        path_entries,
        storage_paths: storage_paths(),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![scan_environment])
        .run(tauri::generate_context!())
        .expect("error while running Jiuliu DevEnv");
}
