use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashSet},
    env,
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    thread,
    time::Instant,
};

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
use winreg::{enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE}, RegKey};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn hidden_command(program: &str) -> Command {
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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
struct ManagementCapabilities {
    ownership: String,
    install_root: String,
    uninstall_strategy: String,
    uninstall_command: Option<String>,
    quiet_uninstall_command: Option<String>,
    uninstall_key: Option<String>,
    package_full_name: Option<String>,
    can_add_user_path: bool,
    can_remove_user_path: bool,
    can_add_system_path: bool,
    can_remove_system_path: bool,
    can_migrate: bool,
    can_reinstall: bool,
    can_uninstall: bool,
    can_clean_uninstall: bool,
    migrate_mode: String,
    note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ManagementRequest {
    action: String,
    installation: ToolInstallation,
    target_path: Option<String>,
    interactive_fallback: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ManagementStep {
    title: String,
    detail: String,
    risk: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ManagementPlan {
    supported: bool,
    requires_admin: bool,
    requires_confirmation: bool,
    title: String,
    summary: String,
    steps: Vec<ManagementStep>,
    warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct OperationResult {
    success: bool,
    message: String,
    details: Vec<String>,
    transaction_path: Option<String>,
    needs_rescan: bool,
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
    scan_duration_ms: u128,
    hostname: String,
    username: String,
    os: String,
    health_score: u8,
    installations: Vec<ToolInstallation>,
    issues: Vec<EnvironmentIssue>,
    environment_variables: Vec<EnvironmentVariable>,
    path_entries: Vec<String>,
    user_path_entries: Vec<String>,
    system_path_entries: Vec<String>,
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

    ToolSpec { command: "codex", family: "ChatGPT", category: "ai", entry_type: "companion", args: &["--version"], primary: false },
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

fn decode_output_bytes(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return String::new();
    }

    // A number of Windows tools (notably wsl.exe on some builds) emit UTF-16
    // when stdout is redirected. Detect BOM first, then the characteristic NUL pattern.
    let utf16_le = bytes.starts_with(&[0xFF, 0xFE])
        || (bytes.len() >= 8 && bytes.iter().skip(1).step_by(2).filter(|value| **value == 0).count() * 3 > bytes.len() / 2);
    if utf16_le {
        let start = if bytes.starts_with(&[0xFF, 0xFE]) { 2 } else { 0 };
        let words = bytes[start..]
            .chunks_exact(2)
            .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
            .collect::<Vec<_>>();
        return String::from_utf16_lossy(&words).trim_matches('\u{feff}').to_string();
    }

    let utf16_be = bytes.starts_with(&[0xFE, 0xFF]);
    if utf16_be {
        let words = bytes[2..]
            .chunks_exact(2)
            .map(|chunk| u16::from_be_bytes([chunk[0], chunk[1]]))
            .collect::<Vec<_>>();
        return String::from_utf16_lossy(&words).trim_matches('\u{feff}').to_string();
    }

    match String::from_utf8(bytes.to_vec()) {
        Ok(value) => value,
        Err(_) => String::from_utf8_lossy(bytes).into_owned(),
    }
}

fn output_text(output: &Output) -> String {
    let stdout = decode_output_bytes(&output.stdout).trim().to_string();
    let stderr = decode_output_bytes(&output.stderr).trim().to_string();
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
        // `call` + `/q` prevents cmd wrappers (VS Code/Cursor/npm etc.) from
        // echoing their own command line into captured stdout.
        let mut line = format!("call \"{}\"", path.replace('"', "\"\""));
        for arg in args {
            line.push(' ');
            line.push_str(&quote_cmd_arg(arg));
        }
        hidden_command("cmd.exe")
            .args(["/d", "/q", "/c", &line])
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
    // Avoid launching where.exe once for every tool. Resolving directly from PATH
    // removes dozens of short-lived processes and is substantially cheaper.
    let has_extension = Path::new(command).extension().is_some();
    let pathext = env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".to_string());
    let extensions = pathext
        .split(';')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.to_ascii_lowercase())
        .collect::<Vec<_>>();

    let Some(path_value) = env::var_os("PATH") else { return Vec::new(); };
    let mut seen = HashSet::new();
    let mut result = Vec::new();

    for directory in env::split_paths(&path_value) {
        let directory = PathBuf::from(directory.to_string_lossy().trim().trim_matches('"').to_string());
        if directory.as_os_str().is_empty() {
            continue;
        }

        let mut candidates = Vec::new();
        if has_extension {
            candidates.push(directory.join(command));
        } else {
            for extension in &extensions {
                candidates.push(directory.join(format!("{command}{extension}")));
            }
        }

        for candidate in candidates {
            if !candidate.exists() {
                continue;
            }
            let text = candidate.to_string_lossy().to_string();
            let key = text.to_ascii_lowercase();
            if seen.insert(key) {
                result.push(text);
            }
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

fn scan_tool_spec(spec: ToolSpec) -> Vec<ToolInstallation> {
    let mut installations = Vec::new();
    let mut active_assigned = false;

    for path in where_paths(spec.command) {
        let path_alias = is_windows_app_alias(&path);
        // Never execute Windows App Execution Alias stubs just to identify them.
        let version = if path_alias { String::new() } else { run_command_version(&path, spec.args) };
        let alias = path_alias || looks_like_failed_alias(&version);
        let entry_type = if alias { "alias" } else { spec.entry_type };
        let active = spec.primary && !alias && !active_assigned;
        if active { active_assigned = true; }

        installations.push(ToolInstallation {
            tool: spec.command.to_string(),
            family: spec.family.to_string(),
            category: spec.category.to_string(),
            entry_type: entry_type.to_string(),
            executable: path.clone(),
            version: if alias {
                "Windows App Alias".to_string()
            } else if version.is_empty() {
                "已检测到".to_string()
            } else {
                version
            },
            source: path_source(&path),
            active,
            note: if alias { Some("系统应用执行别名，不是独立安装版本。".to_string()) } else { None },
        });
    }

    installations
}

fn scan_command_tools() -> Vec<ToolInstallation> {
    // Bounded parallelism: four probes at a time. Fully sequential probing is slow,
    // while launching every CLI simultaneously causes CPU/disk spikes on weaker PCs.
    const MAX_PARALLEL: usize = 4;
    let mut installations = Vec::new();

    for chunk in TOOLS.chunks(MAX_PARALLEL) {
        thread::scope(|scope| {
            let handles = chunk
                .iter()
                .copied()
                .map(|spec| scope.spawn(move || scan_tool_spec(spec)))
                .collect::<Vec<_>>();
            for handle in handles {
                if let Ok(mut items) = handle.join() {
                    installations.append(&mut items);
                }
            }
        });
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

    let text = decode_output_bytes(&output.stdout)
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
    if lower.contains("visual studio build tools") || lower.contains("visual studio 生成工具") { return exact("MSVC", "toolchain"); }
    if lower.contains("visual studio") && !lower.contains("installer") && !lower.contains("build tools") {
        return exact("Visual Studio", "ide");
    }

    if lower.contains("chatgpt") { return exact("ChatGPT", "ai"); }
    if lower.contains("claude") { return exact("Claude", "ai"); }
    if lower.contains("workbuddy") { return exact("WorkBuddy", "ai"); }
    if lower.contains("codex") || lower.contains("openai.codex") { return exact("ChatGPT", "ai"); }
    if lower.contains("gemini") { return exact("Gemini", "ai"); }

    if lower.contains("docker desktop") { return exact("Docker", "devtools"); }
    if lower.contains("podman") { return exact("Podman", "devtools"); }
    if lower == "git" || lower.starts_with("git version") { return exact("Git", "devtools"); }
    if lower.contains("vmware workstation") || lower.contains("vmware player") { return exact("VMware", "devtools"); }
    if lower.contains("virtualbox") { return exact("VirtualBox", "devtools"); }
    if lower.contains("wireshark") { return exact("Wireshark", "devtools"); }
    if lower.contains("fiddler") { return exact("Fiddler", "devtools"); }
    if lower.contains("charles") && lower.contains("proxy") { return exact("Charles Proxy", "devtools"); }
    if lower.contains("burp suite") { return exact("Burp Suite", "devtools"); }
    if lower.contains("mitmproxy") { return exact("mitmproxy", "devtools"); }
    if lower == "npcap" || lower.starts_with("npcap ") || lower.contains("winpcap") { return exact("Npcap / WinPcap", "sdk"); }
    if lower.contains("apple mobile device support") || lower.contains("apple mobile device") { return exact("Apple Mobile Device", "sdk"); }
    if lower == "bonjour" || lower.starts_with("bonjour ") { return exact("Bonjour", "sdk"); }
    if lower.contains("google usb driver") || lower.contains("android usb driver") || lower.contains("adb driver") { return exact("Android USB Driver", "sdk"); }

    if lower.starts_with("python ") && !lower.contains("launcher") { return exact("Python", "runtime"); }
    if lower == "node.js" || lower.starts_with("node.js ") { return exact("Node.js", "runtime"); }
    if (lower.contains("jdk") || lower.contains("java se")) && !lower.contains("javascript") { return exact("Java", "runtime"); }
    if lower.contains("ruby") && lower.contains("installer") { return exact("Ruby", "runtime"); }

    if lower.starts_with("cmake") { return exact("CMake", "toolchain"); }
    if lower.contains("llvm") { return exact("LLVM/Clang", "toolchain"); }

    if lower.contains("mysql") { return exact("MySQL", "sdk"); }
    if lower.contains("postgresql") { return exact("PostgreSQL", "sdk"); }
    if lower == "redis" || lower.starts_with("redis ") || lower.contains("redis for windows") || lower.starts_with("memurai") { return exact("Redis", "sdk"); }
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
    if lower.contains("codex") { return Some(("ChatGPT".to_string(), "ai".to_string())); }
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

fn classify_dev_driver_service(name: &str) -> Option<(String, String, String)> {
    let lower = name.to_ascii_lowercase();
    if lower.contains("npcap") || lower == "npf" || lower.contains("winpcap") {
        return Some(("Npcap / WinPcap".to_string(), "sdk".to_string(), "driver".to_string()));
    }
    if lower.contains("vmware") || lower.starts_with("vmnet") || lower.starts_with("vmusb") {
        return Some(("VMware".to_string(), "devtools".to_string(), "driver".to_string()));
    }
    if lower.contains("apple mobile device") || lower.contains("usbaapl") {
        return Some(("Apple Mobile Device".to_string(), "sdk".to_string(), "driver".to_string()));
    }
    if lower.contains("android") || lower.contains("adb") || lower.contains("google usb") {
        return Some(("Android USB Driver".to_string(), "sdk".to_string(), "driver".to_string()));
    }
    if lower.contains("libusb") {
        return Some(("libusb".to_string(), "sdk".to_string(), "driver".to_string()));
    }
    None
}

fn scan_dev_driver_services() -> Vec<ToolInstallation> {
    // Lightweight targeted service/driver inventory. This deliberately avoids a
    // full PnP/WMI driver walk during the normal scan.
    let script = r#"
$ErrorActionPreference='SilentlyContinue'
$items=Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Services\*' | Where-Object {
 $_.PSChildName -match 'Npcap|NPF|WinPcap|VMware|VMnet|VMUSB|Apple|usbaapl|Android|ADB|libusb' -or
 $_.DisplayName -match 'Npcap|WinPcap|VMware|Apple Mobile Device|Android|ADB|libusb'
} | Select-Object @{n='Name';e={$_.PSChildName}},DisplayName,ImagePath,Start,Type
ConvertTo-Json -InputObject @($items) -Compress
"#;

    let Some(value) = powershell_json(script) else { return Vec::new(); };
    let mut result = Vec::new();
    for item in json_array(value) {
        let service_name = string_field(&item, "Name");
        let display_name = string_field(&item, "DisplayName");
        let identity = format!("{service_name} {display_name}");
        let Some((family, category, entry_type)) = classify_dev_driver_service(&identity) else { continue; };
        result.push(ToolInstallation {
            tool: if display_name.is_empty() { service_name.clone() } else { display_name },
            family,
            category,
            entry_type,
            executable: string_field(&item, "ImagePath"),
            version: "Windows 驱动 / 服务".to_string(),
            source: "Windows Services Registry".to_string(),
            active: false,
            note: if service_name.is_empty() { None } else { Some(format!("服务/驱动名：{service_name}")) },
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
        "runtime" | "toolchain" | "application" | "cli" | "service" | "driver" => 0,
        "installation" | "suite" | "sdk" => 1,
        "runtime-component" => 2,
        "companion" => 3,
        "alternate" => 4,
        "alias" => 5,
        _ => 6,
    }
}

fn scan_metadata_collectors() -> Vec<ToolInstallation> {
    // Metadata collectors are heavier than PATH probing (PowerShell / registry / SDK
    // inventory). Run only two at once: this shortens total scan time without
    // spawning a burst of expensive processes on low-end machines.
    let collectors: [fn() -> Vec<ToolInstallation>; 6] = [
        scan_registry_apps,
        scan_appx_apps,
        scan_dev_driver_services,
        scan_visual_studio,
        scan_windows_sdk,
        scan_dotnet_details,
    ];
    let mut result = Vec::new();
    for chunk in collectors.chunks(2) {
        thread::scope(|scope| {
            let handles = chunk.iter().copied().map(|collector| scope.spawn(collector)).collect::<Vec<_>>();
            for handle in handles {
                if let Ok(mut items) = handle.join() {
                    result.append(&mut items);
                }
            }
        });
    }
    result
}

fn scan_tools() -> Vec<ToolInstallation> {
    let mut items = scan_command_tools();
    items.extend(scan_metadata_collectors());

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
                .map(|path| path.to_string_lossy().trim().trim_matches('"').to_string())
                .filter(|path| !path.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn split_path_value(value: &str) -> Vec<String> {
    value
        .split(';')
        .map(|path| path.trim().trim_matches('"').to_string())
        .filter(|path| !path.is_empty())
        .collect()
}

#[cfg(windows)]
fn scoped_path_entries() -> (Vec<String>, Vec<String>) {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let user = hkcu
        .open_subkey("Environment")
        .ok()
        .and_then(|key| key.get_value::<String, _>("Path").ok())
        .map(|value| split_path_value(&value))
        .unwrap_or_default();

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let system = hklm
        .open_subkey("SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Environment")
        .ok()
        .and_then(|key| key.get_value::<String, _>("Path").ok())
        .map(|value| split_path_value(&value))
        .unwrap_or_default();

    (user, system)
}

#[cfg(not(windows))]
fn scoped_path_entries() -> (Vec<String>, Vec<String>) {
    (path_entries(), Vec::new())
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

fn normalize_path(path: &str) -> String {
    path.trim()
        .trim_matches('"')
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_ascii_lowercase()
}

fn path_parent(path: &str) -> String {
    Path::new(path)
        .parent()
        .map(|value| value.to_string_lossy().to_string())
        .unwrap_or_default()
}

fn runtime_layout_root(family: &str, executable: &str) -> String {
    let normalized = executable.replace('/', "\\");
    let lower = normalized.to_ascii_lowercase();

    let marker_root = |marker: &str| -> Option<String> {
        let pos = lower.find(marker)?;
        let end = pos + marker.len();
        Some(normalized[..end].trim_end_matches('\\').to_string())
    };

    if lower.contains("\\microsoft\\winget\\packages\\") {
        return "WinGet Packages".to_string();
    }
    if lower.contains("\\common files\\oracle\\java\\javapath\\") {
        return "Oracle Java javapath shim".to_string();
    }
    if family == "Python" {
        if let Some(root) = marker_root("\\programs\\python") { return root; }
        if let Some(root) = marker_root("\\pyenv") { return root; }
    }
    if family == "Java" {
        if let Some(root) = marker_root("\\program files\\java") { return root; }
        if let Some(root) = marker_root("\\temurin") { return root; }
    }
    if family == "Node.js" {
        if let Some(root) = marker_root("\\nvm") { return root; }
        if let Some(root) = marker_root("\\program files\\nodejs") { return root; }
    }
    if family == "Rust" {
        if let Some(root) = marker_root("\\.cargo") { return root; }
        if let Some(root) = marker_root("\\.rustup") { return root; }
    }

    Path::new(executable)
        .parent()
        .and_then(Path::parent)
        .map(|value| value.to_string_lossy().to_string())
        .unwrap_or_else(|| path_parent(executable))
}

fn version_token(value: &str) -> Option<String> {
    value
        .split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .find(|part| part.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) && part.contains('.'))
        .map(|part| part.trim_matches('.').to_string())
}

fn first_real_for_tool<'a>(items: &'a [&ToolInstallation], tool: &str) -> Option<&'a ToolInstallation> {
    items.iter().copied().find(|item| item.tool.eq_ignore_ascii_case(tool) && item.entry_type != "alias")
}

fn analyze(
    installations: &[ToolInstallation],
    paths: &[String],
    user_paths: &[String],
    system_paths: &[String],
    variables: &[EnvironmentVariable],
) -> Vec<EnvironmentIssue> {
    let mut issues = Vec::new();
    let mut grouped: BTreeMap<&str, Vec<&ToolInstallation>> = BTreeMap::new();

    for item in installations {
        grouped.entry(&item.family).or_default().push(item);
    }

    const RUNTIMES: &[&str] = &["Python", "Node.js", "Java", "PHP", ".NET", "Go", "Rust", "Ruby", "Deno", "Bun"];
    for family in RUNTIMES {
        let items = grouped.get(family).cloned().unwrap_or_default();
        let real_runtime = items
            .iter()
            .filter(|item| item.entry_type == "runtime" && item.source != "Windows App Alias")
            .copied()
            .collect::<Vec<_>>();

        // Multiple versions are normal. They only become a health problem when the
        // command entry points disagree or installations are scattered across unrelated roots.
        if real_runtime.len() > 1 {
            let active = real_runtime.iter().find(|item| item.active).map(|item| item.version.as_str()).unwrap_or("未知");
            issues.push(EnvironmentIssue {
                level: "info".to_string(),
                title: format!("{family} 检测到多个版本"),
                description: format!("检测到 {} 个真实运行入口，当前生效：{active}。多版本本身是正常开发需求，不扣健康分。", real_runtime.len()),
                family: Some((*family).to_string()),
                penalty: 0,
            });

            let mut roots = HashSet::new();
            for item in &real_runtime {
                let root = runtime_layout_root(family, &item.executable);
                if !root.to_ascii_lowercase().contains("javapath shim") {
                    roots.insert(normalize_path(&root));
                }
            }
            if roots.len() > 1 {
                issues.push(EnvironmentIssue {
                    level: "warning".to_string(),
                    title: format!("{family} 版本目录较分散"),
                    description: format!("多个版本分布在 {} 个不同的管理根目录。多版本不扣分，但同一运行时散落在不同安装体系/目录会增加 PATH 与迁移维护成本。", roots.len()),
                    family: Some((*family).to_string()),
                    penalty: 4,
                });
            }
        }

        let aliases = items.iter().filter(|item| item.entry_type == "alias").count();
        if aliases > 0 {
            let alias_is_problem = real_runtime.is_empty();
            issues.push(EnvironmentIssue {
                level: if alias_is_problem { "warning".to_string() } else { "info".to_string() },
                title: if alias_is_problem { format!("{family} 只有系统别名") } else { format!("{family} 存在系统别名") },
                description: if alias_is_problem {
                    format!("检测到 {aliases} 个 Windows App Alias，但没有发现真实运行时。命令可能只会跳转 Microsoft Store。")
                } else {
                    format!("检测到 {aliases} 个 Windows App Alias，同时存在真实运行时；别名不计为独立版本，也不扣健康分。")
                },
                family: Some((*family).to_string()),
                penalty: if alias_is_problem { 5 } else { 0 },
            });
        }

        let install_records = items.iter().filter(|item| item.entry_type == "installation" || item.entry_type == "suite").count();
        if install_records > 0 && real_runtime.is_empty() && ![".NET"].contains(family) {
            issues.push(EnvironmentIssue {
                level: "warning".to_string(),
                title: format!("{family} 已安装但没有可用命令入口"),
                description: "检测到了安装记录，但当前 PATH / shim 中没有发现可直接调用的运行时。若这是有意的项目内隔离可以忽略，否则建议添加用户 PATH 或交给版本管理器接管。".to_string(),
                family: Some((*family).to_string()),
                penalty: 4,
            });
        }

        // Only compare commands that are expected to represent the same active toolchain.
        if *family == "Python" {
            if let (Some(a), Some(b)) = (first_real_for_tool(&items, "python"), first_real_for_tool(&items, "python3")) {
                if let (Some(av), Some(bv)) = (version_token(&a.version), version_token(&b.version)) {
                    if av != bv {
                        issues.push(EnvironmentIssue {
                            level: "warning".to_string(),
                            title: "Python 命令入口版本不一致".to_string(),
                            description: format!("python 当前识别为 {av}，python3 当前识别为 {bv}。多版本本身正常，但两个常用入口指向不同版本容易导致脚本与终端行为不一致。"),
                            family: Some("Python".to_string()),
                            penalty: 7,
                        });
                    }
                }
            }
        }
        if *family == "Java" {
            if let (Some(java), Some(javac)) = (first_real_for_tool(&items, "java"), first_real_for_tool(&items, "javac")) {
                if let (Some(jv), Some(jcv)) = (version_token(&java.version), version_token(&javac.version)) {
                    if jv != jcv {
                        issues.push(EnvironmentIssue {
                            level: "error".to_string(),
                            title: "Java / Javac 版本不一致".to_string(),
                            description: format!("java 为 {jv}，javac 为 {jcv}。这通常表示 JRE/JDK 或 PATH 顺序不一致。"),
                            family: Some("Java".to_string()),
                            penalty: 10,
                        });
                    }
                }
            }
        }
    }

    // PATH hygiene: aggregate duplicates instead of deducting once per repeated line.
    let mut seen = HashSet::new();
    let mut duplicates = Vec::new();
    for path in paths {
        let normalized = normalize_path(path);
        if !normalized.is_empty() && !seen.insert(normalized) {
            duplicates.push(path.clone());
        }
    }
    if !duplicates.is_empty() {
        issues.push(EnvironmentIssue {
            level: "warning".to_string(),
            title: "PATH 存在重复项".to_string(),
            description: format!("发现 {} 个重复 PATH 条目。重复添加不会提供额外能力，只会增加解析混乱。示例：{}", duplicates.len(), duplicates.iter().take(3).cloned().collect::<Vec<_>>().join("；")),
            family: None,
            penalty: (2 + duplicates.len() as u8).min(8),
        });
    }

    let user_set = user_paths.iter().map(|p| normalize_path(p)).filter(|p| !p.is_empty()).collect::<HashSet<_>>();
    let system_set = system_paths.iter().map(|p| normalize_path(p)).filter(|p| !p.is_empty()).collect::<HashSet<_>>();
    let cross_scope = user_set.intersection(&system_set).cloned().collect::<Vec<_>>();
    if !cross_scope.is_empty() {
        issues.push(EnvironmentIssue {
            level: "warning".to_string(),
            title: "用户 PATH 与系统 PATH 重复".to_string(),
            description: format!("发现 {} 个目录同时添加到了用户 PATH 和系统 PATH。通常保留一个作用域即可，重复添加容易造成维护混乱。示例：{}", cross_scope.len(), cross_scope.iter().take(3).cloned().collect::<Vec<_>>().join("；")),
            family: None,
            penalty: (3 + cross_scope.len() as u8).min(8),
        });
    }

    let mut missing = Vec::new();
    for path in paths {
        if path.contains('%') || Path::new(path).exists() || is_soft_missing_path(path) {
            continue;
        }
        missing.push(path.clone());
    }
    if !missing.is_empty() {
        issues.push(EnvironmentIssue {
            level: "warning".to_string(),
            title: "PATH 包含失效目录".to_string(),
            description: format!("发现 {} 个当前不存在的 PATH 目录。示例：{}", missing.len(), missing.iter().take(3).cloned().collect::<Vec<_>>().join("；")),
            family: None,
            penalty: (2 + missing.len() as u8).min(10),
        });
    }

    for path in paths.iter().filter(|path| is_soft_missing_path(path) && !Path::new(path).exists()) {
        issues.push(EnvironmentIssue {
            level: "info".to_string(),
            title: "PATH 目录当前不存在".to_string(),
            description: format!("目录暂不存在：{path}。这是常见的按需生成目录，不计入健康度扣分。"),
            family: None,
            penalty: 0,
        });
    }

    // Environment variables: invalid homes are more important than having many versions.
    for variable in variables {
        let parts = if ["PYTHONPATH", "NODE_PATH"].contains(&variable.name.as_str()) {
            split_path_value(&variable.value)
        } else {
            vec![variable.value.clone()]
        };
        let invalid = parts.iter().filter(|value| !value.contains('%') && !Path::new(value).exists()).cloned().collect::<Vec<_>>();
        if !invalid.is_empty() {
            let penalty = if variable.name == "JAVA_HOME" { 10 } else { 6 };
            issues.push(EnvironmentIssue {
                level: if variable.name == "JAVA_HOME" { "error".to_string() } else { "warning".to_string() },
                title: format!("{} 指向无效目录", variable.name),
                description: format!("无效值：{}", invalid.join("；")),
                family: if variable.name.starts_with("JAVA") { Some("Java".to_string()) } else if variable.name.starts_with("PYTHON") { Some("Python".to_string()) } else { None },
                penalty,
            });
        }
    }

    // System-drive concentration is a storage suggestion, not a health fault.
    let c_drive_assets = installations.iter().filter(|item| {
        let p = normalize_path(&item.executable);
        !p.is_empty()
            && p.starts_with("c:\\")
            && !p.starts_with("c:\\windows\\")
            && item.entry_type != "driver"
            && item.entry_type != "runtime-component"
    }).count();
    if c_drive_assets >= 8 {
        issues.push(EnvironmentIssue {
            level: "info".to_string(),
            title: "较多开发资产位于系统盘".to_string(),
            description: format!("当前扫描到至少 {c_drive_assets} 条开发资产记录位于 C 盘。C 盘安装本身没有问题，也不扣健康分；后续安装大型 SDK、多个 Runtime 与工具链时会优先建议可配置的非系统盘目录。"),
            family: None,
            penalty: 0,
        });
    }

    if issues.is_empty() {
        issues.push(EnvironmentIssue {
            level: "info".to_string(),
            title: "未发现明显冲突".to_string(),
            description: "当前扫描范围内没有发现明显的 PATH、入口、目录布局或环境变量冲突。".to_string(),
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

    // Keep small control data in LocalAppData, but do not force large runtimes,
    // downloads and staging onto the system drive. D: is only a recommendation
    // when it exists; the real installer will ask the user before creating it.
    let system_drive = env::var("SystemDrive").unwrap_or_else(|_| "C:".to_string()).to_ascii_lowercase();
    let d_drive = PathBuf::from("D:\\");
    let workspace_root = if system_drive != "d:" && d_drive.exists() {
        PathBuf::from("D:\\JiuliuDevEnv")
    } else {
        app_root.join("workspace")
    };

    let planned = [
        ("app-root", "应用数据根目录", app_root.clone(), "仅保存配置、索引、回滚记录和小型日志；避免大型环境挤占系统盘", "DevEnv", "按需创建；卸载时可统一清理"),
        ("environments", "托管环境目录", workspace_root.join("Environments"), "未来安装的 Python / Node / Java / PHP 等托管环境；首次安装前允许修改", "DevEnv", "仅首次安装环境时创建；优先建议空间充足的非系统盘"),
        ("shims", "Shim 目录", app_root.join("shims"), "PATH 只加入这一处，用于版本切换，避免每个版本重复写 PATH", "DevEnv", "首次接管 Runtime 时创建"),
        ("downloads", "下载目录", workspace_root.join("downloads"), "官方安装包下载与 .part 临时文件", "DevEnv", "默认安装成功后删除，可选保留缓存"),
        ("cache", "元数据缓存", workspace_root.join("cache"), "版本列表、manifest 等可再生成数据", "DevEnv", "可随时清空，不影响已安装环境"),
        ("staging", "安装过渡目录", workspace_root.join("staging"), "下载完成后的解压、校验与安装事务临时目录", "DevEnv", "安装成功/失败均自动清理；异常退出后下次启动回收"),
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
        purpose: "窗口渲染所需的 WebView2 profile / cache。由 Tauri / WebView2 框架自动管理。".to_string(),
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


fn ps_quote(value: &str) -> String {
    value.replace('\\', "\\").replace('\'', "''")
}

fn clean_path_text(value: &str) -> String {
    value.trim().trim_matches('"').split(',').next().unwrap_or("").trim().to_string()
}

fn install_root_for(installation: &ToolInstallation) -> String {
    let raw = clean_path_text(&installation.executable);
    if raw.is_empty() {
        return String::new();
    }
    let path = Path::new(&raw);
    if path.is_dir() {
        return raw;
    }
    path.parent()
        .map(|value| value.to_string_lossy().to_string())
        .unwrap_or(raw)
}

fn app_root() -> PathBuf {
    let local = env::var("LOCALAPPDATA").unwrap_or_else(|_| "%LOCALAPPDATA%".to_string());
    PathBuf::from(local).join("Jiuliu").join("DevEnv")
}

fn is_managed_path(path: &str) -> bool {
    if path.is_empty() { return false; }
    let managed = app_root().join("Environments");
    Path::new(path).starts_with(managed)
}

fn is_system_owned(installation: &ToolInstallation, root: &str) -> bool {
    let lower = root.to_ascii_lowercase();
    installation.source == "Windows"
        || lower.starts_with("c:\\windows")
        || matches!(installation.family.as_str(), "Windows PowerShell" | "SSH" | "WSL") && lower.contains("\\windows\\")
}

#[derive(Debug, Clone)]
struct UninstallInfo {
    score: i64,
    display_name: String,
    install_location: String,
    uninstall_string: String,
    quiet_uninstall_string: String,
    registry_path: String,
}

fn uninstall_info(installation: &ToolInstallation) -> Option<UninstallInfo> {
    let exe = ps_quote(&clean_path_text(&installation.executable));
    let root = ps_quote(&install_root_for(installation));
    let family = ps_quote(&installation.family);
    let script = format!(r#"
$ErrorActionPreference='SilentlyContinue'
$exe='{exe}'
$root='{root}'
$family='{family}'
$paths=@(
 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*',
 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*',
 'HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*'
)
$all=Get-ItemProperty $paths | Where-Object {{$_.DisplayName}}
$scored=foreach($i in $all) {{
  $score=0
  $loc=[string]$i.InstallLocation
  $icon=([string]$i.DisplayIcon).Trim('"').Split(',')[0]
  $name=[string]$i.DisplayName
  if($root -and $loc -and $root.StartsWith($loc,[System.StringComparison]::OrdinalIgnoreCase)) {{$score+=100}}
  if($exe -and $icon -and $exe.StartsWith($icon,[System.StringComparison]::OrdinalIgnoreCase)) {{$score+=90}}
  if($family -and $name -and $name.IndexOf($family,[System.StringComparison]::OrdinalIgnoreCase) -ge 0) {{$score+=20}}
  if($score -gt 0) {{
    [pscustomobject]@{{Score=$score;DisplayName=$name;InstallLocation=$loc;UninstallString=[string]$i.UninstallString;QuietUninstallString=[string]$i.QuietUninstallString;RegistryPath=$i.PSPath}}
  }}
}}
$best=$scored | Sort-Object Score -Descending | Select-Object -First 1
if($best) {{$best | ConvertTo-Json -Compress}}
"#);
    let value = powershell_json(&script)?;
    if value.is_null() { return None; }
    if !value.is_object() { return None; }
    Some(UninstallInfo {
        score: value.get("Score").and_then(Value::as_i64).unwrap_or(0),
        display_name: string_field(&value, "DisplayName"),
        install_location: string_field(&value, "InstallLocation"),
        uninstall_string: string_field(&value, "UninstallString"),
        quiet_uninstall_string: string_field(&value, "QuietUninstallString"),
        registry_path: string_field(&value, "RegistryPath"),
    })
}

fn detect_uninstall_strategy(installation: &ToolInstallation, info: Option<&UninstallInfo>, managed: bool, system_owned: bool) -> String {
    if managed { return "managed".to_string(); }
    if installation.source == "Microsoft Store / AppX" { return "appx".to_string(); }
    if let Some(info) = info {
        let joined = format!("{} {}", info.uninstall_string, info.quiet_uninstall_string).to_ascii_lowercase();
        if joined.contains("msiexec") { return "msi".to_string(); }
        if !info.quiet_uninstall_string.is_empty() { return "quiet-uninstall".to_string(); }
        if !info.uninstall_string.is_empty() { return "uninstall-string".to_string(); }
    }
    if !system_owned && matches!(installation.family.as_str(), "PHP" | "Deno" | "Bun" | "Ninja") {
        return "portable".to_string();
    }
    "none".to_string()
}

fn build_management_capabilities(installation: &ToolInstallation) -> ManagementCapabilities {
    let root = install_root_for(installation);
    let managed = is_managed_path(&root);
    let system_owned = is_system_owned(installation, &root);
    let info = uninstall_info(installation);
    let strategy = detect_uninstall_strategy(installation, info.as_ref(), managed, system_owned);
    let is_alias = installation.entry_type == "alias";
    let path_candidate = !is_alias && !root.is_empty() && Path::new(&root).exists();
    let portable_migrate = managed || (strategy == "portable" && matches!(installation.family.as_str(), "PHP" | "Deno" | "Bun" | "Ninja"));
    let confident_uninstaller = info.as_ref().map(|v| v.score >= 80 || matches!(installation.entry_type.as_str(), "installation" | "application" | "suite")).unwrap_or(false);
    let can_uninstall = !is_alias && !system_owned && strategy != "none" && (strategy == "portable" || strategy == "managed" || strategy == "appx" || confident_uninstaller);
    let ownership = if managed { "managed" } else if system_owned { "system" } else if root.is_empty() { "unknown" } else { "external" };

    ManagementCapabilities {
        ownership: ownership.to_string(),
        install_root: root,
        uninstall_strategy: strategy.clone(),
        uninstall_command: info.as_ref().map(|v| v.uninstall_string.clone()).filter(|v| !v.is_empty()),
        quiet_uninstall_command: info.as_ref().map(|v| v.quiet_uninstall_string.clone()).filter(|v| !v.is_empty()),
        uninstall_key: info.as_ref().map(|v| v.registry_path.clone()).filter(|v| !v.is_empty()),
        package_full_name: if installation.source == "Microsoft Store / AppX" { installation.note.clone() } else { None },
        can_add_user_path: path_candidate,
        can_remove_user_path: path_candidate,
        can_add_system_path: path_candidate,
        can_remove_system_path: path_candidate,
        can_migrate: portable_migrate,
        can_reinstall: managed,
        can_uninstall,
        can_clean_uninstall: can_uninstall || portable_migrate,
        migrate_mode: if portable_migrate { "move".to_string() } else if info.is_some() && !system_owned { "reinstall".to_string() } else { "none".to_string() },
        note: if system_owned {
            Some("Windows 系统组件默认不允许由 DevEnv 卸载或迁移。".to_string())
        } else if !portable_migrate && info.is_some() {
            Some("该环境由安装器管理。迁移需要对应 Provider 执行“同版本卸载 + 新目录重装”，避免直接搬目录破坏注册信息。".to_string())
        } else if strategy == "portable" {
            Some("已识别为可迁移的便携式环境；迁移会同步更新 PATH，并把旧目录放入事务隔离区。".to_string())
        } else {
            None
        },
    }
}

fn step(title: &str, detail: String, risk: &str) -> ManagementStep {
    ManagementStep { title: title.to_string(), detail, risk: risk.to_string() }
}

fn management_plan_for(request: &ManagementRequest) -> ManagementPlan {
    let caps = build_management_capabilities(&request.installation);
    let mut steps = Vec::new();
    let mut warnings = Vec::new();
    let root = if caps.install_root.is_empty() { "未识别".to_string() } else { caps.install_root.clone() };
    let (supported, requires_admin, title, summary) = match request.action.as_str() {
        "add-user-path" => {
            steps.push(step("备份用户 PATH", "创建事务记录，保存修改前的用户 PATH。".to_string(), "safe"));
            steps.push(step("添加目录", format!("把 {root} 添加到当前用户 PATH；不会添加重复项。"), "safe"));
            (caps.can_add_user_path, false, "添加到用户环境", "仅修改当前用户 PATH；新终端会自动使用新值。")
        }
        "remove-user-path" => {
            steps.push(step("备份用户 PATH", "创建事务记录，保存修改前的用户 PATH。".to_string(), "safe"));
            steps.push(step("移除目录", format!("从当前用户 PATH 移除与 {root} 完全匹配或位于其下的条目。"), "warning"));
            (caps.can_remove_user_path, false, "从用户环境移除", "不会删除环境本体，只移除用户级 PATH 入口。")
        }
        "add-system-path" => {
            steps.push(step("请求管理员权限", "Windows 将显示一次 UAC。".to_string(), "warning"));
            steps.push(step("修改系统 PATH", format!("把 {root} 添加到系统 PATH。"), "warning"));
            (caps.can_add_system_path, true, "添加到系统环境", "修改 Machine PATH，需要管理员权限。")
        }
        "remove-system-path" => {
            steps.push(step("请求管理员权限", "Windows 将显示一次 UAC。".to_string(), "warning"));
            steps.push(step("修改系统 PATH", format!("移除与 {root} 完全匹配或位于其下的系统 PATH 条目。"), "warning"));
            (caps.can_remove_system_path, true, "从系统环境移除", "不会删除环境本体，只移除系统级 PATH 入口。")
        }
        "migrate" => {
            let target = request.target_path.clone().unwrap_or_default();
            steps.push(step("预检", format!("检查源目录 {root}、目标目录 {target} 和文件占用。"), "safe"));
            steps.push(step("复制并校验", "复制完整目录到目标位置，完成后比较文件数量和关键可执行文件。".to_string(), "warning"));
            steps.push(step("更新环境引用", "把用户 PATH 中指向旧目录的条目替换为新目录。系统 PATH 如有匹配会单独请求 UAC。".to_string(), "warning"));
            steps.push(step("隔离旧目录", "旧目录不会立即永久删除，而是进入 DevEnv transactions 隔离区，便于人工恢复。".to_string(), "warning"));
            if caps.migrate_mode == "reinstall" { warnings.push("该环境由安装器管理，不能安全地直接移动目录；需要 Provider 支持“同版本重装到新目录”。当前版本不会执行。".to_string()); }
            (caps.can_migrate && !target.trim().is_empty(), caps.can_migrate, "迁移安装位置", "仅对确认可重定位的环境开放真实目录迁移。")
        }
        "reinstall" => {
            steps.push(step("保存状态", "记录版本、路径、PATH 与关联信息。".to_string(), "safe"));
            steps.push(step("重新获取同版本", "从对应官方 Provider 获取并校验同版本安装包。".to_string(), "warning"));
            steps.push(step("恢复关联", "安装完成后恢复 PATH、shim 和项目关联。".to_string(), "warning"));
            warnings.push("v0.2.2 只为 DevEnv 托管环境预留重装事务接口；外部环境需要对应官方 Provider 后才会开放。".to_string());
            (caps.can_reinstall, false, "重新安装", "保持版本和主要配置不变，重新部署环境本体。")
        }
        "uninstall" => {
            steps.push(step("识别卸载方式", format!("策略：{}。优先静默卸载；无法静默时才调用官方卸载界面。", caps.uninstall_strategy), "safe"));
            steps.push(step("执行卸载", "等待卸载程序结束，再刷新扫描结果。".to_string(), "warning"));
            (caps.can_uninstall, caps.uninstall_strategy != "portable" && caps.uninstall_strategy != "appx", "一键卸载", "优先静默卸载，不主动扫描并删除残留文件。")
        }
        "clean-uninstall" => {
            steps.push(step("创建事务备份", "备份用户 PATH、相关环境变量和本次操作元数据。".to_string(), "safe"));
            steps.push(step("执行卸载", format!("策略：{}；优先静默，必要时回退官方卸载程序。", caps.uninstall_strategy), "warning"));
            steps.push(step("清理高置信度残留", format!("移除指向 {root} 的 PATH / 环境变量，并处理明确属于该安装的残留目录。"), "danger"));
            steps.push(step("保留隔离区", "残留目录优先移动到 transactions/quarantine，而不是立即永久删除。".to_string(), "warning"));
            warnings.push("共享运行库、名称模糊的注册表项和无法确认归属的目录不会自动删除。".to_string());
            (caps.can_clean_uninstall, caps.uninstall_strategy != "portable" && caps.uninstall_strategy != "appx", "彻底卸载", "卸载后清理高置信度残留；默认不碰共享组件。")
        }
        _ => (false, false, "未知操作", "该操作未实现。"),
    };

    ManagementPlan {
        supported,
        requires_admin,
        requires_confirmation: !matches!(request.action.as_str(), "add-user-path" | "remove-user-path"),
        title: title.to_string(),
        summary: summary.to_string(),
        steps,
        warnings,
    }
}

fn transaction_dir(action: &str, family: &str) -> Result<PathBuf, String> {
    let safe_family = family.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect::<String>();
    let stamp = Utc::now().format("%Y%m%d-%H%M%S%.3fZ").to_string();
    let dir = app_root().join("transactions").join(format!("{stamp}-{action}-{safe_family}"));
    fs::create_dir_all(&dir).map_err(|e| format!("无法创建事务目录：{e}"))?;
    Ok(dir)
}

fn current_path(scope: &str) -> Result<String, String> {
    let target = if scope == "Machine" { "Machine" } else { "User" };
    let script = format!("[Environment]::GetEnvironmentVariable('Path','{target}')");
    let output = command_output("powershell.exe", &["-NoProfile", "-NonInteractive", "-Command", &script])
        .ok_or_else(|| "无法读取 PATH".to_string())?;
    if !output.status.success() { return Err(output_text(&output)); }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn split_path_string(value: &str) -> Vec<String> {
    value.split(';').map(str::trim).filter(|v| !v.is_empty()).map(str::to_string).collect()
}

fn path_is_under(value: &str, root: &str) -> bool {
    let normalize = |s: &str| s.trim().trim_matches('"').trim_end_matches(&['\\','/'][..]).replace('/', "\\").to_ascii_lowercase();
    let value = normalize(value);
    let root = normalize(root);
    !root.is_empty() && (value == root || value.starts_with(&(root + "\\")))
}

fn write_transaction_snapshot(dir: &Path, request: &ManagementRequest, user_path: &str, machine_path: Option<&str>) -> Result<(), String> {
    let payload = serde_json::json!({
        "createdAt": Utc::now().to_rfc3339(),
        "action": request.action,
        "family": request.installation.family,
        "version": request.installation.version,
        "executable": request.installation.executable,
        "userPathBefore": user_path,
        "machinePathBefore": machine_path,
    });
    fs::write(dir.join("transaction.json"), serde_json::to_vec_pretty(&payload).map_err(|e| e.to_string())?)
        .map_err(|e| format!("无法写入事务记录：{e}"))
}

fn set_path(scope: &str, new_value: &str, transaction: &Path) -> Result<(), String> {
    let escaped = ps_quote(new_value);
    if scope == "Machine" {
        let script_path = transaction.join("set-machine-path.ps1");
        let script = format!("[Environment]::SetEnvironmentVariable('Path','{escaped}','Machine')\n");
        fs::write(&script_path, script).map_err(|e| format!("无法创建提权脚本：{e}"))?;
        let script_arg = script_path.to_string_lossy().replace('"', "\"\"");
        let launcher = format!("$p=Start-Process powershell.exe -Verb RunAs -Wait -PassThru -ArgumentList '-NoProfile -ExecutionPolicy Bypass -File \"{script_arg}\"'; exit $p.ExitCode");
        let output = command_output("powershell.exe", &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &launcher])
            .ok_or_else(|| "无法请求管理员权限".to_string())?;
        if !output.status.success() { return Err("系统 PATH 修改被取消或执行失败。".to_string()); }
        let _ = fs::remove_file(script_path);
        Ok(())
    } else {
        let script = format!("[Environment]::SetEnvironmentVariable('Path','{escaped}','User')");
        let output = command_output("powershell.exe", &["-NoProfile", "-NonInteractive", "-Command", &script])
            .ok_or_else(|| "无法修改用户 PATH".to_string())?;
        if output.status.success() { Ok(()) } else { Err(output_text(&output)) }
    }
}

fn update_path(scope: &str, root: &str, add: bool, transaction: &Path) -> Result<String, String> {
    let current = current_path(scope)?;
    let mut items = split_path_string(&current);
    if add {
        if !items.iter().any(|item| path_is_under(item, root) && path_is_under(root, item)) {
            items.push(root.to_string());
        }
    } else {
        items.retain(|item| !path_is_under(item, root));
    }
    let new_value = items.join(";");
    set_path(scope, &new_value, transaction)?;
    Ok(new_value)
}

fn split_windows_command_line(value: &str) -> (String, String) {
    let trimmed = value.trim();
    if trimmed.starts_with('"') {
        if let Some(end) = trimmed[1..].find('"') {
            let end = end + 1;
            return (trimmed[1..end].to_string(), trimmed[end + 1..].trim().to_string());
        }
    }
    let mut parts = trimmed.splitn(2, ' ');
    (parts.next().unwrap_or("").to_string(), parts.next().unwrap_or("").to_string())
}

fn msi_product_code(value: &str) -> Option<String> {
    let start = value.find('{')?;
    let end = value[start..].find('}')? + start;
    Some(value[start..=end].to_string())
}

fn execute_uninstaller(installation: &ToolInstallation, caps: &ManagementCapabilities, interactive_fallback: bool) -> Result<Vec<String>, String> {
    let mut details = Vec::new();
    if caps.uninstall_strategy == "appx" {
        let package = caps.package_full_name.clone().ok_or_else(|| "未取得 AppX PackageFullName".to_string())?;
        let script = format!("Remove-AppxPackage -Package '{}'", ps_quote(&package));
        let output = command_output("powershell.exe", &["-NoProfile", "-NonInteractive", "-Command", &script]).ok_or_else(|| "无法启动 AppX 卸载".to_string())?;
        if !output.status.success() { return Err(output_text(&output)); }
        details.push("已通过 Windows AppX API 卸载。".to_string());
        return Ok(details);
    }

    if caps.uninstall_strategy == "portable" || caps.uninstall_strategy == "managed" {
        details.push("便携式 / 托管环境不调用外部卸载器。".to_string());
        return Ok(details);
    }

    let quiet = caps.quiet_uninstall_command.clone().unwrap_or_default();
    let normal = caps.uninstall_command.clone().unwrap_or_default();
    let combined = if !quiet.is_empty() { quiet.clone() } else { normal.clone() };
    if caps.uninstall_strategy == "msi" {
        let code = msi_product_code(&combined).ok_or_else(|| "未能从 MSI 卸载命令解析 ProductCode。".to_string())?;
        let status = hidden_command("msiexec.exe").args(["/x", &code, "/qn", "/norestart"]).status().map_err(|e| e.to_string())?;
        if status.success() { details.push(format!("MSI 静默卸载完成：{code}")); return Ok(details); }
        if !interactive_fallback { return Err(format!("MSI 静默卸载失败，退出码：{:?}", status.code())); }
        let _ = Command::new("msiexec.exe").args(["/x", &code]).spawn().map_err(|e| e.to_string())?.wait();
        details.push("静默卸载失败，已回退到 Windows Installer 官方界面。".to_string());
        return Ok(details);
    }

    if !quiet.is_empty() {
        let status = hidden_command("cmd.exe").args(["/d", "/s", "/c", &quiet]).status().map_err(|e| format!("无法执行静默卸载器：{e}"))?;
        if status.success() { details.push("已执行官方 QuietUninstallString。".to_string()); return Ok(details); }
    }

    if !normal.is_empty() {
        let (exe, _) = split_windows_command_line(&normal);
        let lower = exe.to_ascii_lowercase();
        let silent_line = if lower.contains("unins") {
            format!("{normal} /VERYSILENT /SUPPRESSMSGBOXES /NORESTART")
        } else if lower.ends_with("uninstall.exe") || lower.ends_with("uninstaller.exe") {
            format!("{normal} /S")
        } else {
            String::new()
        };
        if !silent_line.is_empty() {
            let status = hidden_command("cmd.exe").args(["/d", "/s", "/c", &silent_line]).status().map_err(|e| format!("无法执行静默卸载器：{e}"))?;
            if status.success() { details.push("已使用已识别的官方静默参数完成卸载。".to_string()); return Ok(details); }
        }
        if interactive_fallback {
            let status = hidden_command("cmd.exe").args(["/d", "/s", "/c", &normal]).status().map_err(|e| format!("无法启动官方卸载器：{e}"))?;
            if !status.success() { return Err(format!("官方卸载器退出码：{:?}", status.code())); }
            details.push("该卸载器不支持可靠静默参数，已通过官方卸载界面完成处理。".to_string());
            return Ok(details);
        }
    }

    Err(format!("{} 没有可用的卸载方式。", installation.family))
}

fn copy_dir_recursive(source: &Path, target: &Path) -> Result<u64, String> {
    fs::create_dir_all(target).map_err(|e| e.to_string())?;
    let mut count = 0u64;
    for entry in fs::read_dir(source).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let from = entry.path();
        let to = target.join(entry.file_name());
        if from.is_dir() {
            count += copy_dir_recursive(&from, &to)?;
        } else {
            fs::copy(&from, &to).map_err(|e| format!("复制 {} 失败：{e}", from.display()))?;
            count += 1;
        }
    }
    Ok(count)
}

fn quarantine_path(source: &Path, transaction: &Path) -> Result<PathBuf, String> {
    if !source.exists() { return Ok(transaction.join("quarantine-empty")); }
    let name = source.file_name().and_then(|v| v.to_str()).unwrap_or("environment");
    let dest = transaction.join("quarantine").join(name);
    if let Some(parent) = dest.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
    if fs::rename(source, &dest).is_ok() { return Ok(dest); }
    copy_dir_recursive(source, &dest)?;
    fs::remove_dir_all(source).map_err(|e| format!("复制到隔离区后无法移除旧目录：{e}"))?;
    Ok(dest)
}


fn run_elevated_script(script: &str, transaction: &Path, name: &str) -> Result<(), String> {
    let script_path = transaction.join(name);
    fs::write(&script_path, script).map_err(|e| format!("无法创建提权脚本：{e}"))?;
    let script_arg = script_path.to_string_lossy().replace('"', "\"\"");
    let launcher = format!("$p=Start-Process powershell.exe -Verb RunAs -Wait -PassThru -ArgumentList '-NoProfile -ExecutionPolicy Bypass -File \"{script_arg}\"'; exit $p.ExitCode");
    let output = command_output("powershell.exe", &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &launcher])
        .ok_or_else(|| "无法请求管理员权限".to_string())?;
    let _ = fs::remove_file(script_path);
    if output.status.success() { Ok(()) } else { Err("管理员操作被取消或执行失败。".to_string()) }
}


fn machine_environment_has_reference(root: &str) -> bool {
    let escaped = ps_quote(root);
    let script = format!(r#"
$root='{escaped}'
$key='HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Environment'
$item=Get-ItemProperty $key
$found=$false
foreach($p in $item.PSObject.Properties) {{
  if($p.Name -in @('PSPath','PSParentPath','PSChildName','PSDrive','PSProvider','Path')) {{continue}}
  $v=[string]$p.Value
  if($v -and ($v.Equals($root,[System.StringComparison]::OrdinalIgnoreCase) -or $v.StartsWith($root+'\\',[System.StringComparison]::OrdinalIgnoreCase))) {{$found=$true;break}}
}}
if($found) {{'1'}} else {{'0'}}
"#);
    command_output("powershell.exe", &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &script])
        .map(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).trim() == "1")
        .unwrap_or(false)
}

fn cleanup_environment_variables(root: &str, transaction: &Path) -> Result<Vec<String>, String> {
    let escaped = ps_quote(root);
    let mut details = Vec::new();
    let user_script = format!(r#"
$root='{escaped}'
$key='HKCU:\Environment'
$item=Get-ItemProperty $key
foreach($p in $item.PSObject.Properties) {{
  if($p.Name -in @('PSPath','PSParentPath','PSChildName','PSDrive','PSProvider','Path')) {{continue}}
  $v=[string]$p.Value
  if($v -and ($v.Equals($root,[System.StringComparison]::OrdinalIgnoreCase) -or $v.StartsWith($root+'\\',[System.StringComparison]::OrdinalIgnoreCase))) {{
    Remove-ItemProperty -Path $key -Name $p.Name -ErrorAction SilentlyContinue
  }}
}}
"#);
    if let Some(output) = command_output("powershell.exe", &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &user_script]) {
        if output.status.success() { details.push("已清理用户级高置信度环境变量引用。".to_string()); }
    }

    let machine_script = format!(r#"
$root='{escaped}'
$key='HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Environment'
$item=Get-ItemProperty $key
foreach($p in $item.PSObject.Properties) {{
  if($p.Name -in @('PSPath','PSParentPath','PSChildName','PSDrive','PSProvider','Path')) {{continue}}
  $v=[string]$p.Value
  if($v -and ($v.Equals($root,[System.StringComparison]::OrdinalIgnoreCase) -or $v.StartsWith($root+'\\',[System.StringComparison]::OrdinalIgnoreCase))) {{
    Remove-ItemProperty -Path $key -Name $p.Name -ErrorAction SilentlyContinue
  }}
}}
"#);
    if current_path("Machine").map(|v| split_path_string(&v).iter().any(|item| path_is_under(item, root))).unwrap_or(false) {
        let _ = update_path("Machine", root, false, transaction)?;
        details.push("已从系统 PATH 移除安装目录引用。".to_string());
    }
    if machine_environment_has_reference(root) {
        run_elevated_script(&machine_script, transaction, "cleanup-machine-env.ps1")?;
        details.push("已清理系统级高置信度环境变量引用。".to_string());
    }
    Ok(details)
}

fn remove_registry_key_if_present(key: &str, transaction: &Path) -> Result<bool, String> {
    if key.is_empty() { return Ok(false); }
    let escaped = ps_quote(key);
    let script = format!("if(Test-Path -LiteralPath '{escaped}') {{ Remove-Item -LiteralPath '{escaped}' -Recurse -Force }}");
    if key.to_ascii_lowercase().contains("hkey_local_machine") {
        run_elevated_script(&script, transaction, "cleanup-registry.ps1")?;
        Ok(true)
    } else {
        let output = command_output("powershell.exe", &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &script])
            .ok_or_else(|| "无法清理注册表项".to_string())?;
        Ok(output.status.success())
    }
}

fn quarantine_with_elevation(source: &Path, transaction: &Path) -> Result<PathBuf, String> {
    match quarantine_path(source, transaction) {
        Ok(path) => Ok(path),
        Err(first_error) => {
            let name = source.file_name().and_then(|v| v.to_str()).unwrap_or("environment");
            let dest = transaction.join("quarantine").join(name);
            if let Some(parent) = dest.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
            let src = ps_quote(&source.to_string_lossy());
            let dst = ps_quote(&dest.to_string_lossy());
            let script = format!("Move-Item -LiteralPath '{src}' -Destination '{dst}' -Force");
            run_elevated_script(&script, transaction, "quarantine-elevated.ps1")
                .map_err(|e| format!("普通权限隔离失败：{first_error}；管理员隔离也失败：{e}"))?;
            Ok(dest)
        }
    }
}

fn cleanup_user_environment_references(root: &str, transaction: &Path) -> Result<Vec<String>, String> {
    let mut details = Vec::new();
    let before = current_path("User")?;
    let mut items = split_path_string(&before);
    let old_len = items.len();
    items.retain(|item| !path_is_under(item, root));
    if items.len() != old_len {
        set_path("User", &items.join(";"), transaction)?;
        details.push(format!("已从用户 PATH 移除 {} 个指向安装目录的条目。", old_len - items.len()));
    }
    Ok(details)
}


fn replace_environment_variables(old_root: &str, new_root: &str, transaction: &Path) -> Result<Vec<String>, String> {
    let old = ps_quote(old_root);
    let new = ps_quote(new_root);
    let mut details = Vec::new();
    let user_script = format!(r#"
$old='{old}'
$new='{new}'
$key='HKCU:\Environment'
$item=Get-ItemProperty $key
foreach($p in $item.PSObject.Properties) {{
  if($p.Name -in @('PSPath','PSParentPath','PSChildName','PSDrive','PSProvider','Path')) {{continue}}
  $v=[string]$p.Value
  if($v -and ($v.Equals($old,[System.StringComparison]::OrdinalIgnoreCase) -or $v.StartsWith($old+'\\',[System.StringComparison]::OrdinalIgnoreCase))) {{
    $nv=$new+$v.Substring($old.Length)
    Set-ItemProperty -Path $key -Name $p.Name -Value $nv
  }}
}}
"#);
    if let Some(output) = command_output("powershell.exe", &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &user_script]) {
        if output.status.success() { details.push("已更新用户级环境变量中的安装路径引用。".to_string()); }
    }

    let machine_script = format!(r#"
$old='{old}'
$new='{new}'
$key='HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Environment'
$item=Get-ItemProperty $key
foreach($p in $item.PSObject.Properties) {{
  if($p.Name -in @('PSPath','PSParentPath','PSChildName','PSDrive','PSProvider','Path')) {{continue}}
  $v=[string]$p.Value
  if($v -and ($v.Equals($old,[System.StringComparison]::OrdinalIgnoreCase) -or $v.StartsWith($old+'\\',[System.StringComparison]::OrdinalIgnoreCase))) {{
    $nv=$new+$v.Substring($old.Length)
    Set-ItemProperty -Path $key -Name $p.Name -Value $nv
  }}
}}
"#);
    if machine_environment_has_reference(old_root) {
        run_elevated_script(&machine_script, transaction, "migrate-machine-env.ps1")?;
        details.push("已更新系统级环境变量中的安装路径引用。".to_string());
    }
    Ok(details)
}

fn migrate_portable(request: &ManagementRequest, caps: &ManagementCapabilities, transaction: &Path) -> Result<Vec<String>, String> {
    let source = PathBuf::from(&caps.install_root);
    let target = PathBuf::from(request.target_path.clone().unwrap_or_default());
    if !source.exists() { return Err("源目录不存在。".to_string()); }
    if target.as_os_str().is_empty() { return Err("目标目录为空。".to_string()); }
    if target.exists() && fs::read_dir(&target).map(|mut v| v.next().is_some()).unwrap_or(false) {
        return Err("目标目录已经存在且非空。请选择空目录。".to_string());
    }
    let count = copy_dir_recursive(&source, &target)?;
    let exe_name = Path::new(&request.installation.executable).file_name().map(|v| v.to_owned());
    if let Some(exe_name) = exe_name {
        if !target.join(exe_name).exists() { return Err("目标目录缺少原关键可执行文件，迁移校验失败。".to_string()); }
    }
    let before = current_path("User")?;
    let replaced = split_path_string(&before).into_iter().map(|item| {
        if path_is_under(&item, &caps.install_root) {
            let old = PathBuf::from(&caps.install_root);
            let current = PathBuf::from(&item);
            let relative = current.strip_prefix(&old).unwrap_or(Path::new(""));
            target.join(relative).to_string_lossy().to_string()
        } else { item }
    }).collect::<Vec<_>>().join(";");
    let mut details = vec![format!("已复制 {count} 个文件到 {}。", target.display())];
    if replaced != before {
        set_path("User", &replaced, transaction)?;
        details.push("已更新用户 PATH 中的旧目录引用。".to_string());
    }
    if current_path("Machine").map(|v| split_path_string(&v).iter().any(|item| path_is_under(item, &caps.install_root))).unwrap_or(false) {
        let machine_before = current_path("Machine")?;
        let machine_replaced = split_path_string(&machine_before).into_iter().map(|item| {
            if path_is_under(&item, &caps.install_root) {
                let old = PathBuf::from(&caps.install_root);
                let current = PathBuf::from(&item);
                let relative = current.strip_prefix(&old).unwrap_or(Path::new(""));
                target.join(relative).to_string_lossy().to_string()
            } else { item }
        }).collect::<Vec<_>>().join(";");
        set_path("Machine", &machine_replaced, transaction)?;
        details.push("已更新系统 PATH 中的旧目录引用。".to_string());
    }
    details.extend(replace_environment_variables(&caps.install_root, &target.to_string_lossy(), transaction)?);
    let quarantined = quarantine_with_elevation(&source, transaction)?;
    details.push(format!("旧目录已进入隔离区：{}", quarantined.display()));
    Ok(details)
}

#[tauri::command]
fn get_management_capabilities(installation: ToolInstallation) -> ManagementCapabilities {
    build_management_capabilities(&installation)
}

#[tauri::command]
fn get_management_plan(request: ManagementRequest) -> ManagementPlan {
    management_plan_for(&request)
}

#[tauri::command]
fn execute_management_action(request: ManagementRequest) -> Result<OperationResult, String> {
    let caps = build_management_capabilities(&request.installation);
    let plan = management_plan_for(&request);
    if !plan.supported { return Err("当前安装类型尚不支持执行该操作。".to_string()); }

    let transaction = transaction_dir(&request.action, &request.installation.family)?;
    let user_path = current_path("User").unwrap_or_default();
    let machine_path = current_path("Machine").ok();
    write_transaction_snapshot(&transaction, &request, &user_path, machine_path.as_deref())?;
    let mut details = Vec::new();

    match request.action.as_str() {
        "add-user-path" => {
            update_path("User", &caps.install_root, true, &transaction)?;
            details.push(format!("已添加到用户 PATH：{}", caps.install_root));
        }
        "remove-user-path" => {
            update_path("User", &caps.install_root, false, &transaction)?;
            details.push(format!("已从用户 PATH 移除：{}", caps.install_root));
        }
        "add-system-path" => {
            update_path("Machine", &caps.install_root, true, &transaction)?;
            details.push(format!("已添加到系统 PATH：{}", caps.install_root));
        }
        "remove-system-path" => {
            update_path("Machine", &caps.install_root, false, &transaction)?;
            details.push(format!("已从系统 PATH 移除：{}", caps.install_root));
        }
        "migrate" => {
            details.extend(migrate_portable(&request, &caps, &transaction)?);
        }
        "uninstall" => {
            details.extend(execute_uninstaller(&request.installation, &caps, request.interactive_fallback.unwrap_or(true))?);
            if matches!(caps.uninstall_strategy.as_str(), "portable" | "managed") {
                details.extend(cleanup_user_environment_references(&caps.install_root, &transaction)?);
                let root = PathBuf::from(&caps.install_root);
                if root.exists() {
                    let quarantined = quarantine_with_elevation(&root, &transaction)?;
                    details.push(format!("环境目录已移动到隔离区：{}", quarantined.display()));
                }
            }
        }
        "clean-uninstall" => {
            details.extend(execute_uninstaller(&request.installation, &caps, request.interactive_fallback.unwrap_or(true))?);
            details.extend(cleanup_user_environment_references(&caps.install_root, &transaction)?);
            details.extend(cleanup_environment_variables(&caps.install_root, &transaction)?);
            let root = PathBuf::from(&caps.install_root);
            if root.exists() && !is_system_owned(&request.installation, &caps.install_root) {
                let quarantined = quarantine_with_elevation(&root, &transaction)?;
                details.push(format!("残留安装目录已移动到隔离区：{}", quarantined.display()));
            }
            if let Some(key) = caps.uninstall_key.as_ref() {
                if remove_registry_key_if_present(key, &transaction).unwrap_or(false) {
                    details.push("已清理确认属于该安装的卸载注册表项。".to_string());
                }
            }
        }
        "reinstall" => return Err("当前版本只为 DevEnv 托管环境预留重装事务接口；Provider 下载与重装将在后续版本接入。".to_string()),
        _ => return Err("未知管理操作。".to_string()),
    }

    Ok(OperationResult {
        success: true,
        message: format!("{} 已完成。", plan.title),
        details,
        transaction_path: Some(transaction.to_string_lossy().to_string()),
        needs_rescan: true,
    })
}


fn directory_size(path: &Path) -> u64 {
    if !path.exists() { return 0; }
    if path.is_file() { return path.metadata().map(|m| m.len()).unwrap_or(0); }
    fs::read_dir(path).map(|entries| {
        entries.flatten().map(|entry| directory_size(&entry.path())).sum()
    }).unwrap_or(0)
}

#[tauri::command]
fn purge_quarantine() -> Result<OperationResult, String> {
    let transactions = app_root().join("transactions");
    if !transactions.exists() {
        return Ok(OperationResult { success: true, message: "隔离区为空。".to_string(), details: vec![], transaction_path: None, needs_rescan: false });
    }
    let mut bytes = 0u64;
    let mut removed = 0u64;
    for entry in fs::read_dir(&transactions).map_err(|e| e.to_string())?.flatten() {
        let quarantine = entry.path().join("quarantine");
        if quarantine.exists() {
            bytes += directory_size(&quarantine);
            fs::remove_dir_all(&quarantine).map_err(|e| format!("无法清理 {}：{e}", quarantine.display()))?;
            removed += 1;
        }
    }
    Ok(OperationResult {
        success: true,
        message: "隔离区清理完成。".to_string(),
        details: vec![format!("清理 {} 个隔离目录，释放约 {:.2} MB。", removed, bytes as f64 / 1024.0 / 1024.0)],
        transaction_path: Some(transactions.to_string_lossy().to_string()),
        needs_rescan: false,
    })
}

fn build_scan_report() -> ScanReport {
    let started = Instant::now();
    let installations = scan_tools();
    let path_entries = path_entries();
    let (user_path_entries, system_path_entries) = scoped_path_entries();
    let environment_variables = environment_variables();
    let issues = analyze(
        &installations,
        &path_entries,
        &user_path_entries,
        &system_path_entries,
        &environment_variables,
    );

    ScanReport {
        generated_at: Utc::now().to_rfc3339(),
        scan_duration_ms: started.elapsed().as_millis(),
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
        user_path_entries,
        system_path_entries,
        storage_paths: storage_paths(),
    }
}

#[tauri::command]
async fn scan_environment() -> Result<ScanReport, String> {
    tauri::async_runtime::spawn_blocking(build_scan_report)
        .await
        .map_err(|error| format!("扫描任务异常：{error}"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![scan_environment, get_management_capabilities, get_management_plan, execute_management_action, purge_quarantine])
        .run(tauri::generate_context!())
        .expect("error while running Jiuliu DevEnv");
}
