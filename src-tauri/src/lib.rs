use chrono::Utc;
use serde::Serialize;
use std::{
    collections::{BTreeMap, HashSet},
    env,
    path::Path,
    process::Command,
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
    executable: String,
    version: String,
    source: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct EnvironmentIssue {
    level: String,
    title: String,
    description: String,
    family: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct EnvironmentVariable {
    name: String,
    value: String,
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
}

#[derive(Clone, Copy)]
struct ToolSpec {
    executable: &'static str,
    family: &'static str,
    args: &'static [&'static str],
}

const TOOLS: &[ToolSpec] = &[
    ToolSpec { executable: "python.exe", family: "Python", args: &["--version"] },
    ToolSpec { executable: "python3.exe", family: "Python", args: &["--version"] },
    ToolSpec { executable: "node.exe", family: "Node.js", args: &["--version"] },
    ToolSpec { executable: "java.exe", family: "Java", args: &["-version"] },
    ToolSpec { executable: "php.exe", family: "PHP", args: &["-v"] },
    ToolSpec { executable: "git.exe", family: "Git", args: &["--version"] },
    ToolSpec { executable: "gcc.exe", family: "C/C++", args: &["--version"] },
    ToolSpec { executable: "clang.exe", family: "C/C++", args: &["--version"] },
    ToolSpec { executable: "cl.exe", family: "C/C++", args: &[] },
    ToolSpec { executable: "cmake.exe", family: "CMake", args: &["--version"] },
    ToolSpec { executable: "go.exe", family: "Go", args: &["version"] },
    ToolSpec { executable: "rustc.exe", family: "Rust", args: &["--version"] },
    ToolSpec { executable: "dotnet.exe", family: ".NET", args: &["--version"] },
];

fn run_command_version(path: &str, args: &[&str]) -> String {
    let output = match hidden_command(path).args(args).output() {
        Ok(output) => output,
        Err(_) => return String::new(),
    };

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    let combined = if stdout.is_empty() { stderr } else { stdout };

    combined
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("")
        .trim()
        .to_string()
}

fn where_paths(executable: &str) -> Vec<String> {
    let output = match hidden_command("where.exe").arg(executable).output() {
        Ok(output) if output.status.success() => output,
        _ => return Vec::new(),
    };

    let mut seen = HashSet::new();
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter_map(|line| {
            let normalized = line.to_lowercase();
            if seen.insert(normalized) {
                Some(line.to_string())
            } else {
                None
            }
        })
        .collect()
}

fn scan_tools() -> Vec<ToolInstallation> {
    let mut installations = Vec::new();
    let mut global_seen = HashSet::new();

    for spec in TOOLS {
        for path in where_paths(spec.executable) {
            let key = format!("{}|{}", spec.family, path.to_lowercase());
            if !global_seen.insert(key) {
                continue;
            }
            installations.push(ToolInstallation {
                tool: spec.executable.trim_end_matches(".exe").to_string(),
                family: spec.family.to_string(),
                version: run_command_version(&path, spec.args),
                executable: path,
                source: "PATH".to_string(),
            });
        }
    }

    installations.sort_by(|a, b| a.family.cmp(&b.family).then(a.executable.cmp(&b.executable)));
    installations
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
    ["JAVA_HOME", "PYTHONHOME", "PYTHONPATH", "NODE_PATH", "GOPATH", "GOROOT", "CARGO_HOME", "RUSTUP_HOME"]
        .iter()
        .filter_map(|name| {
            env::var(name).ok().map(|value| EnvironmentVariable {
                name: (*name).to_string(),
                value,
            })
        })
        .collect()
}

fn analyze(installations: &[ToolInstallation], paths: &[String], variables: &[EnvironmentVariable]) -> Vec<EnvironmentIssue> {
    let mut issues = Vec::new();
    let mut grouped: BTreeMap<&str, Vec<&ToolInstallation>> = BTreeMap::new();

    for item in installations {
        grouped.entry(&item.family).or_default().push(item);
    }

    for family in ["Python", "Node.js", "Java", "PHP", "Git"] {
        let items = grouped.get(family).cloned().unwrap_or_default();
        if items.len() > 1 {
            let locations = items
                .iter()
                .map(|item| item.executable.as_str())
                .take(3)
                .collect::<Vec<_>>()
                .join("；");
            issues.push(EnvironmentIssue {
                level: "warning".to_string(),
                title: format!("{family} 存在多个 PATH 入口"),
                description: format!("检测到 {} 个入口：{}{}", items.len(), locations, if items.len() > 3 { "……" } else { "" }),
                family: Some(family.to_string()),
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
            });
        }
    }

    for path in paths {
        if path.contains('%') {
            continue;
        }
        if !Path::new(path).exists() {
            issues.push(EnvironmentIssue {
                level: "warning".to_string(),
                title: "PATH 包含失效目录".to_string(),
                description: format!("目录不存在：{path}"),
                family: None,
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
            });
        }
    }

    let windows_apps_python = installations.iter().any(|item| {
        item.family == "Python" && item.executable.to_lowercase().contains("\\microsoft\\windowsapps\\")
    });
    if windows_apps_python {
        issues.push(EnvironmentIssue {
            level: "warning".to_string(),
            title: "检测到 Microsoft Store Python Alias".to_string(),
            description: "WindowsApps 中的 python.exe 可能抢占真实 Python。后续版本会提供安全诊断与关闭指引。".to_string(),
            family: Some("Python".to_string()),
        });
    }

    if issues.is_empty() {
        issues.push(EnvironmentIssue {
            level: "info".to_string(),
            title: "未发现明显冲突".to_string(),
            description: "当前只读扫描范围内没有发现明显的 PATH 或环境变量冲突。".to_string(),
            family: None,
        });
    }

    issues
}

fn health_score(issues: &[EnvironmentIssue]) -> u8 {
    let mut score: i32 = 100;
    for issue in issues {
        score -= match issue.level.as_str() {
            "error" => 18,
            "warning" => 8,
            _ => 0,
        };
    }
    score.clamp(0, 100) as u8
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
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![scan_environment])
        .run(tauri::generate_context!())
        .expect("error while running Jiuliu DevEnv");
}
