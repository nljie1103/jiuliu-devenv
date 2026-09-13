package main

import (
    "context"
    "encoding/json"
    "fmt"
    "html/template"
    "log"
    "net"
    "net/http"
    "os"
    "os/exec"
    "path/filepath"
    "runtime"
    "sort"
    "strings"
    "sync"
    "time"
)

const appVersion = "0.1.0"

type Installation struct {
    Path    string `json:"path"`
    Version string `json:"version"`
    Source  string `json:"source,omitempty"`
}

type RuntimeInfo struct {
    ID            string         `json:"id"`
    Name          string         `json:"name"`
    Icon          string         `json:"icon"`
    Status        string         `json:"status"`
    Current       string         `json:"current"`
    Installations []Installation `json:"installations"`
    Issues        []string       `json:"issues"`
}

type PathIssue struct {
    Type    string `json:"type"`
    Entry   string `json:"entry"`
    Message string `json:"message"`
}

type ScanResult struct {
    Version      string                 `json:"version"`
    ScannedAt    string                 `json:"scannedAt"`
    Hostname     string                 `json:"hostname"`
    Username     string                 `json:"username"`
    OS           string                 `json:"os"`
    Arch         string                 `json:"arch"`
    Health       int                    `json:"health"`
    IssueCount   int                    `json:"issueCount"`
    Runtimes     []RuntimeInfo          `json:"runtimes"`
    Env          map[string]string      `json:"env"`
    PathEntries  []string               `json:"pathEntries"`
    PathIssues   []PathIssue            `json:"pathIssues"`
    RawChecks    map[string]interface{} `json:"rawChecks"`
}

var (
    scanMu sync.Mutex
)

func runOutput(timeout time.Duration, exe string, args ...string) (string, error) {
    ctx, cancel := context.WithTimeout(context.Background(), timeout)
    defer cancel()
    cmd := exec.CommandContext(ctx, exe, args...)
    out, err := cmd.CombinedOutput()
    s := strings.TrimSpace(string(out))
    if ctx.Err() == context.DeadlineExceeded {
        return s, fmt.Errorf("timeout")
    }
    return s, err
}

func whereAll(name string) []string {
    out, err := runOutput(2500*time.Millisecond, "where.exe", name)
    if err != nil && out == "" {
        return nil
    }
    seen := map[string]bool{}
    var paths []string
    for _, line := range strings.Split(strings.ReplaceAll(out, "\r\n", "\n"), "\n") {
        p := strings.TrimSpace(line)
        if p == "" { continue }
        key := strings.ToLower(p)
        if !seen[key] {
            seen[key] = true
            paths = append(paths, p)
        }
    }
    return paths
}

func firstLine(s string) string {
    s = strings.ReplaceAll(s, "\r\n", "\n")
    for _, line := range strings.Split(s, "\n") {
        line = strings.TrimSpace(line)
        if line != "" { return line }
    }
    return ""
}

func versionFor(path, tool string) string {
    var args []string
    switch tool {
    case "python": args = []string{"--version"}
    case "node": args = []string{"--version"}
    case "npm": args = []string{"--version"}
    case "java": args = []string{"-version"}
    case "javac": args = []string{"-version"}
    case "php": args = []string{"-v"}
    case "git": args = []string{"--version"}
    case "gcc", "g++", "clang", "clang++": args = []string{"--version"}
    case "cmake": args = []string{"--version"}
    case "ninja": args = []string{"--version"}
    case "dotnet": args = []string{"--version"}
    case "go": args = []string{"version"}
    case "rustc": args = []string{"--version"}
    case "cargo": args = []string{"--version"}
    default: args = []string{"--version"}
    }
    out, _ := runOutput(2500*time.Millisecond, path, args...)
    line := firstLine(out)
    if line == "" { return "未知版本" }
    if len(line) > 120 { line = line[:120] }
    return line
}

func runtimeFromWhere(id, name, icon string, exeNames ...string) RuntimeInfo {
    info := RuntimeInfo{ID:id, Name:name, Icon:icon, Status:"missing"}
    seenRoots := map[string]bool{}
    for _, exeName := range exeNames {
        paths := whereAll(exeName)
        tool := strings.TrimSuffix(strings.ToLower(filepath.Base(exeName)), ".exe")
        for _, p := range paths {
            // java.exe+javac.exe, gcc.exe+g++.exe, rustc.exe+cargo.exe in the same bin
            // are one toolchain, not multiple installations. Group by executable directory.
            root := strings.ToLower(filepath.Clean(filepath.Dir(p)))
            if seenRoots[root] { continue }
            seenRoots[root] = true
            info.Installations = append(info.Installations, Installation{Path:p, Version:versionFor(p, tool), Source:"PATH"})
        }
    }
    if len(info.Installations) > 0 {
        info.Status = "ok"
        info.Current = info.Installations[0].Version
    }
    if len(info.Installations) > 1 {
        info.Status = "warning"
        info.Issues = append(info.Issues, fmt.Sprintf("PATH 中检测到 %d 个可执行位置，可能存在版本优先级冲突", len(info.Installations)))
    }
    return info
}

func parsePythonLauncher() []Installation {
    out, _ := runOutput(3500*time.Millisecond, "py.exe", "-0p")
    if out == "" { return nil }
    var result []Installation
    for _, line := range strings.Split(strings.ReplaceAll(out, "\r\n", "\n"), "\n") {
        line = strings.TrimSpace(line)
        if line == "" { continue }
        // Typical: -V:3.12 * C:\...\python.exe
        idx := strings.Index(strings.ToLower(line), ":\\")
        if idx <= 0 { continue }
        start := strings.LastIndex(line[:idx], " ") + 1
        p := strings.TrimSpace(line[start:])
        p = strings.TrimPrefix(p, "*")
        p = strings.TrimSpace(p)
        if strings.HasSuffix(strings.ToLower(p), "python.exe") {
            result = append(result, Installation{Path:p, Version:versionFor(p,"python"), Source:"Python Launcher"})
        }
    }
    return result
}

func mergeInstallations(info *RuntimeInfo, extra []Installation) {
    seen := map[string]bool{}
    for _, i := range info.Installations { seen[strings.ToLower(i.Path)] = true }
    for _, i := range extra {
        if !seen[strings.ToLower(i.Path)] {
            seen[strings.ToLower(i.Path)] = true
            info.Installations = append(info.Installations, i)
        }
    }
    if len(info.Installations)>0 && info.Current=="" { info.Current=info.Installations[0].Version }
    if len(info.Installations)>1 {
        info.Status="warning"
        exists:=false
        for _,x:=range info.Issues { if strings.Contains(x,"检测到") {exists=true} }
        if !exists { info.Issues=append(info.Issues,fmt.Sprintf("检测到 %d 个安装位置，请确认当前默认版本",len(info.Installations))) }
    }
}

func scanRegistryHints() map[string]string {
    keys := []string{
        `HKCU\Software\Python\PythonCore`,
        `HKLM\Software\Python\PythonCore`,
        `HKLM\SOFTWARE\JavaSoft\JDK`,
        `HKLM\SOFTWARE\JavaSoft\Java Development Kit`,
    }
    outMap := map[string]string{}
    for _, k := range keys {
        out, _ := runOutput(1800*time.Millisecond, "reg.exe", "query", k, "/s")
        if out != "" {
            if len(out) > 3500 { out = out[:3500] + "\n…(truncated)" }
            outMap[k] = out
        }
    }
    return outMap
}

func scanPath() ([]string, []PathIssue) {
    raw := os.Getenv("PATH")
    var sep string
    if runtime.GOOS == "windows" { sep = ";" } else { sep = string(os.PathListSeparator) }
    parts := strings.Split(raw, sep)
    var entries []string
    var issues []PathIssue
    seen := map[string]int{}
    for _, p := range parts {
        p = strings.TrimSpace(strings.Trim(p, `"`))
        if p=="" { continue }
        entries = append(entries,p)
        key := strings.ToLower(filepath.Clean(p))
        seen[key]++
        if _, err := os.Stat(p); err != nil {
            issues=append(issues,PathIssue{Type:"missing",Entry:p,Message:"PATH 项指向不存在或当前不可访问的目录"})
        }
        low:=strings.ToLower(p)
        if strings.Contains(low,"python") || strings.Contains(low,"node") || strings.Contains(low,"java") || strings.Contains(low,"php") || strings.Contains(low,"mingw") || strings.Contains(low,"gcc") {
            // classified later visually
        }
    }
    for k,count := range seen {
        if count>1 { issues=append(issues,PathIssue{Type:"duplicate",Entry:k,Message:fmt.Sprintf("PATH 中重复出现 %d 次",count)}) }
    }
    sort.Slice(issues,func(i,j int)bool{return issues[i].Type<issues[j].Type})
    return entries,issues
}

func scanAll() ScanResult {
    scanMu.Lock()
    defer scanMu.Unlock()

    host,_:=os.Hostname()
    user:=os.Getenv("USERNAME")
    if user=="" {user=os.Getenv("USER")}
    pathEntries,pathIssues:=scanPath()

    runtimes:=[]RuntimeInfo{
        runtimeFromWhere("python","Python","PY","python.exe"),
        runtimeFromWhere("node","Node.js","JS","node.exe"),
        runtimeFromWhere("java","Java / JDK","JV","java.exe","javac.exe"),
        runtimeFromWhere("php","PHP","PH","php.exe"),
        runtimeFromWhere("git","Git","GT","git.exe"),
        runtimeFromWhere("cpp","C / C++ Toolchain","C+","gcc.exe","g++.exe","clang.exe","clang++.exe","cl.exe"),
        runtimeFromWhere("cmake","CMake / Ninja","CM","cmake.exe","ninja.exe"),
        runtimeFromWhere("dotnet",".NET",".N","dotnet.exe"),
        runtimeFromWhere("go","Go","GO","go.exe"),
        runtimeFromWhere("rust","Rust","RS","rustc.exe","cargo.exe"),
    }
    mergeInstallations(&runtimes[0],parsePythonLauncher())

    javaHome:=os.Getenv("JAVA_HOME")
    if javaHome!="" {
        if _,err:=os.Stat(javaHome); err!=nil {
            runtimes[2].Status="warning"
            runtimes[2].Issues=append(runtimes[2].Issues,"JAVA_HOME 指向不存在或不可访问的目录: "+javaHome)
        } else if len(runtimes[2].Installations)>0 {
            exeDir:=strings.ToLower(filepath.Clean(filepath.Dir(runtimes[2].Installations[0].Path)))
            expected:=strings.ToLower(filepath.Clean(filepath.Join(javaHome,"bin")))
            if exeDir!=expected {
                runtimes[2].Status="warning"
                runtimes[2].Issues=append(runtimes[2].Issues,"JAVA_HOME 与当前 PATH 中优先执行的 Java 不一致")
            }
        }
    }

    // Python store alias warning
    for _,ins:=range runtimes[0].Installations {
        if strings.Contains(strings.ToLower(ins.Path),`\microsoft\windowsapps\`) {
            runtimes[0].Status="warning"
            runtimes[0].Issues=append(runtimes[0].Issues,"检测到 Microsoft Store Python Alias，可能抢占 python 命令")
            break
        }
    }

    issueCount:=len(pathIssues)
    health:=100
    for i:=range runtimes {
        issueCount += len(runtimes[i].Issues)
        if runtimes[i].Status=="warning" { health-=8 }
    }
    health -= minInt(len(pathIssues)*3,24)
    if health<0 {health=0}

    envKeys:=[]string{"JAVA_HOME","NODE_PATH","NPM_CONFIG_PREFIX","PYTHONHOME","PYTHONPATH","GOPATH","GOROOT","RUSTUP_HOME","CARGO_HOME","VIRTUAL_ENV","CONDA_PREFIX"}
    env:=map[string]string{}
    for _,k:=range envKeys { if v:=os.Getenv(k);v!="" {env[k]=v} }

    raw:=map[string]interface{}{}
    if out,_:=runOutput(2200*time.Millisecond,"npm.cmd","config","get","prefix");out!="" {raw["npmPrefix"]=out}
    if out,_:=runOutput(2200*time.Millisecond,"pip.exe","--version");out!="" {raw["pip"]=out}
    raw["registryHints"]=scanRegistryHints()

    return ScanResult{
        Version:appVersion,ScannedAt:time.Now().Format(time.RFC3339),Hostname:host,Username:user,
        OS:"Windows",Arch:runtime.GOARCH,Health:health,IssueCount:issueCount,Runtimes:runtimes,
        Env:env,PathEntries:pathEntries,PathIssues:pathIssues,RawChecks:raw,
    }
}

func minInt(a,b int)int{if a<b{return a};return b}

var page = template.Must(template.New("page").Parse(`<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>DevEnv</title>
<style>
:root{--bg:#0a0a0b;--panel:#111113;--card:#151518;--muted:#8d8d98;--text:#f4f4f5;--border:#27272a;--accent:#fafafa;--accentText:#111113;--warn:#eab308;--danger:#ef4444;--ok:#22c55e;--soft:#1c1c20}
*{box-sizing:border-box} body{margin:0;font-family:Inter,ui-sans-serif,system-ui,-apple-system,"Segoe UI","Microsoft YaHei",sans-serif;background:var(--bg);color:var(--text);font-size:14px}
button{font:inherit}.app{display:grid;grid-template-columns:230px minmax(0,1fr);min-height:100vh}.sidebar{border-right:1px solid var(--border);padding:18px 14px;background:#0c0c0e}.brand{display:flex;align-items:center;gap:10px;padding:4px 8px 20px}.logo{width:30px;height:30px;border-radius:9px;background:var(--accent);color:var(--accentText);display:grid;place-items:center;font-weight:800}.brand b{font-size:15px}.nav{display:flex;flex-direction:column;gap:4px}.nav button{border:0;background:transparent;color:#a1a1aa;text-align:left;padding:9px 10px;border-radius:7px;cursor:pointer}.nav button:hover,.nav button.active{background:#18181b;color:#fff}.sideFoot{position:sticky;top:calc(100vh - 120px);margin-top:28px;padding:12px 8px;color:#71717a;font-size:12px}.main{min-width:0;padding:28px 34px 60px;max-width:1280px;width:100%;margin:auto}.top{display:flex;align-items:flex-start;justify-content:space-between;gap:20px;margin-bottom:26px}.title h1{font-size:27px;line-height:1.1;margin:0 0 7px}.title p{margin:0;color:var(--muted)}.actions{display:flex;gap:8px;flex-wrap:wrap}.btn{border:1px solid var(--border);background:#141417;color:#f4f4f5;border-radius:8px;padding:9px 12px;cursor:pointer}.btn:hover{background:#1d1d21}.btn.primary{background:var(--accent);color:var(--accentText);border-color:var(--accent)}.btn:disabled{opacity:.5;cursor:not-allowed}.summary{display:grid;grid-template-columns:220px 1fr;gap:14px;margin-bottom:18px}.card{background:var(--card);border:1px solid var(--border);border-radius:11px}.score{padding:20px}.scoreNum{font-size:38px;font-weight:750;letter-spacing:-2px}.scoreNum small{font-size:16px;color:var(--muted);font-weight:500;letter-spacing:0}.label{font-size:12px;color:var(--muted);margin-bottom:8px}.bar{height:6px;background:#25252a;border-radius:999px;overflow:hidden;margin:14px 0 9px}.bar span{height:100%;display:block;background:var(--accent);border-radius:999px}.issues{padding:18px 20px;display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:14px}.stat b{display:block;font-size:22px;margin-top:5px}.sectionHead{display:flex;align-items:center;justify-content:space-between;margin:28px 0 11px}.sectionHead h2{font-size:15px;margin:0}.sectionHead span{color:var(--muted);font-size:12px}.runtimeGrid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:10px}.runtime{padding:15px 16px;min-width:0}.runtimeTop{display:flex;align-items:center;gap:11px}.runtimeIcon{width:35px;height:35px;border:1px solid var(--border);border-radius:8px;display:grid;place-items:center;font-size:12px;font-weight:800;background:#1a1a1e}.runtimeName{font-weight:650}.runtimeVer{color:var(--muted);font-size:12px;margin-top:3px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}.badge{margin-left:auto;font-size:11px;border-radius:999px;padding:4px 7px;border:1px solid var(--border);color:#a1a1aa}.badge.ok{color:#86efac;border-color:#14532d;background:#052e16}.badge.warning{color:#fde047;border-color:#713f12;background:#2e2005}.badge.missing{color:#a1a1aa}.runtimeIssues{margin-top:12px;padding-top:11px;border-top:1px solid var(--border);color:#facc15;font-size:12px;line-height:1.6}.installList{margin-top:10px;display:none}.runtime.open .installList{display:block}.install{border-top:1px solid #222228;padding:9px 0}.install .v{font-size:12px}.install .p{font:11px ui-monospace,SFMono-Regular,Consolas,monospace;color:#71717a;margin-top:3px;word-break:break-all}.detailsBtn{margin-top:10px;border:0;background:transparent;color:#a1a1aa;padding:0;cursor:pointer;font-size:12px}.detailsBtn:hover{color:#fff}.tableWrap{overflow:auto;border:1px solid var(--border);border-radius:11px}.table{width:100%;border-collapse:collapse;background:var(--card)}.table th,.table td{text-align:left;padding:11px 13px;border-bottom:1px solid var(--border);vertical-align:top}.table th{color:#a1a1aa;font-size:11px;font-weight:600;background:#121215;position:sticky;top:0}.table td{font-size:12px}.mono{font-family:ui-monospace,SFMono-Regular,Consolas,monospace;word-break:break-all}.muted{color:var(--muted)}.empty{padding:18px;color:var(--muted);text-align:center}.loading{display:none;align-items:center;gap:8px;color:var(--muted)}.loading.show{display:flex}.dot{width:7px;height:7px;border-radius:50%;background:#fafafa;animation:pulse 1s infinite alternate}@keyframes pulse{to{opacity:.25}}.hidden{display:none!important}.envGrid{display:grid;grid-template-columns:1fr 1fr;gap:10px}.envItem{padding:13px 15px}.envItem b{display:block;font-size:12px;margin-bottom:6px}.envItem code{font-size:11px;color:#a1a1aa;word-break:break-all}.toast{position:fixed;right:20px;bottom:20px;background:#18181b;border:1px solid var(--border);padding:10px 13px;border-radius:8px;color:#fff;opacity:0;transform:translateY(8px);pointer-events:none;transition:.18s}.toast.show{opacity:1;transform:none}@media(max-width:880px){.app{grid-template-columns:1fr}.sidebar{display:none}.main{padding:22px 16px 50px}.summary{grid-template-columns:1fr}.runtimeGrid,.envGrid{grid-template-columns:1fr}.issues{grid-template-columns:repeat(3,1fr)}}
</style>
</head>
<body>
<div class="app">
  <aside class="sidebar">
    <div class="brand"><div class="logo">D</div><div><b>DevEnv</b><div class="muted" style="font-size:11px">Environment Manager</div></div></div>
    <div class="nav">
      <button class="active" data-target="overview">环境总览</button>
      <button data-target="runtimes">运行时</button>
      <button data-target="path">PATH 诊断</button>
      <button data-target="env">环境变量</button>
    </div>
    <div class="sideFoot">v{{.Version}} · Scanner Preview<br>只读模式，不修改系统</div>
  </aside>
  <main class="main">
    <div class="top" id="overview">
      <div class="title"><h1>开发环境总览</h1><p id="subtitle">正在读取这台 Windows 的开发环境…</p></div>
      <div class="actions">
        <div class="loading" id="loading"><span class="dot"></span>扫描中</div>
        <button class="btn" id="exportBtn" disabled>导出报告</button>
        <button class="btn primary" id="scanBtn">重新扫描</button>
      </div>
    </div>

    <div class="summary">
      <div class="card score">
        <div class="label">环境健康度</div><div class="scoreNum"><span id="health">--</span><small> / 100</small></div>
        <div class="bar"><span id="healthBar" style="width:0%"></span></div><div class="muted" id="healthDesc">等待扫描</div>
      </div>
      <div class="card issues">
        <div class="stat"><span class="muted">发现问题</span><b id="issueCount">--</b></div>
        <div class="stat"><span class="muted">已识别环境</span><b id="runtimeCount">--</b></div>
        <div class="stat"><span class="muted">PATH 项</span><b id="pathCount">--</b></div>
      </div>
    </div>

    <div class="sectionHead" id="runtimes"><h2>运行时与工具链</h2><span>点击卡片查看安装位置</span></div>
    <div class="runtimeGrid" id="runtimeGrid"></div>

    <div class="sectionHead" id="path"><h2>PATH 诊断</h2><span id="pathMeta"></span></div>
    <div class="tableWrap"><table class="table"><thead><tr><th style="width:48px">#</th><th>PATH</th><th style="width:150px">状态</th></tr></thead><tbody id="pathBody"></tbody></table></div>

    <div class="sectionHead" id="env"><h2>开发环境变量</h2><span>仅显示当前已设置的变量</span></div>
    <div class="envGrid" id="envGrid"></div>
  </main>
</div>
<div class="toast" id="toast"></div>
<script>
let lastScan=null;
const $=s=>document.querySelector(s);
const esc=s=>String(s??'').replace(/[&<>"']/g,m=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[m]));
function toast(msg){const t=$('#toast');t.textContent=msg;t.classList.add('show');setTimeout(()=>t.classList.remove('show'),1800)}
function healthText(v){if(v>=90)return '环境很干净';if(v>=75)return '总体正常，有少量可整理项';if(v>=55)return '存在多版本或 PATH 冲突';return '环境较混乱，建议优先治理'}
function render(data){lastScan=data;$('#health').textContent=data.health;$('#healthBar').style.width=data.health+'%';$('#healthDesc').textContent=healthText(data.health);$('#issueCount').textContent=data.issueCount;$('#runtimeCount').textContent=data.runtimes.filter(r=>r.installations.length).length;$('#pathCount').textContent=data.pathEntries.length;$('#subtitle').textContent=(data.hostname?data.hostname+' · ':'')+'扫描时间 '+new Date(data.scannedAt).toLocaleString();$('#exportBtn').disabled=false;
 const grid=$('#runtimeGrid');grid.innerHTML='';
 data.runtimes.forEach((r,idx)=>{const c=document.createElement('div');c.className='card runtime';const state=r.status==='warning'?'warning':r.installations.length?'ok':'missing';const label=state==='warning'?'需检查':state==='ok'?'正常':'未发现';c.innerHTML='<div class="runtimeTop"><div class="runtimeIcon">'+esc(r.icon)+'</div><div style="min-width:0"><div class="runtimeName">'+esc(r.name)+'</div><div class="runtimeVer">'+esc(r.current||'未检测到')+'</div></div><span class="badge '+state+'">'+label+'</span></div>'+(r.issues.length?'<div class="runtimeIssues">'+r.issues.map(x=>'⚠ '+esc(x)).join('<br>')+'</div>':'')+(r.installations.length?'<button class="detailsBtn" type="button">查看 '+r.installations.length+' 个位置 ▾</button><div class="installList">'+r.installations.map(i=>'<div class="install"><div class="v">'+esc(i.version)+' <span class="muted">· '+esc(i.source||'')+'</span></div><div class="p">'+esc(i.path)+'</div></div>').join('')+'</div>':''); const b=c.querySelector('.detailsBtn');if(b)b.addEventListener('click',()=>{c.classList.toggle('open');b.textContent=c.classList.contains('open')?'收起位置 ▴':'查看 '+r.installations.length+' 个位置 ▾'});grid.appendChild(c)});
 const issueMap=new Map(data.pathIssues.map(x=>[x.entry.toLowerCase(),x])); const body=$('#pathBody');body.innerHTML=''; data.pathEntries.forEach((p,i)=>{const issue=issueMap.get(p.toLowerCase());const tr=document.createElement('tr');tr.innerHTML='<td class="muted">'+(i+1)+'</td><td class="mono">'+esc(p)+'</td><td>'+(issue?'<span style="color:#facc15">⚠ '+esc(issue.type)+'</span>':'<span style="color:#86efac">正常</span>')+'</td>';body.appendChild(tr)});if(!data.pathEntries.length)body.innerHTML='<tr><td colspan="3" class="empty">没有读取到 PATH</td></tr>';$('#pathMeta').textContent=data.pathIssues.length?data.pathIssues.length+' 个异常':'未发现明显异常';
 const eg=$('#envGrid');eg.innerHTML='';const entries=Object.entries(data.env);if(!entries.length){eg.innerHTML='<div class="card empty" style="grid-column:1/-1">没有检测到额外开发环境变量</div>'}else entries.forEach(([k,v])=>{const d=document.createElement('div');d.className='card envItem';d.innerHTML='<b>'+esc(k)+'</b><code>'+esc(v)+'</code>';eg.appendChild(d)});
}
async function scan(){const btn=$('#scanBtn'),load=$('#loading');btn.disabled=true;load.classList.add('show');try{const r=await fetch('/api/scan',{cache:'no-store'});if(!r.ok)throw new Error('HTTP '+r.status);render(await r.json());toast('扫描完成')}catch(e){toast('扫描失败：'+e.message)}finally{btn.disabled=false;load.classList.remove('show')}}
$('#scanBtn').addEventListener('click',scan);
$('#exportBtn').addEventListener('click',()=>{if(!lastScan)return;const blob=new Blob([JSON.stringify(lastScan,null,2)],{type:'application/json'});const a=document.createElement('a');a.href=URL.createObjectURL(blob);a.download='DevEnv-report-'+new Date().toISOString().replace(/[:.]/g,'-')+'.json';a.click();setTimeout(()=>URL.revokeObjectURL(a.href),1000);toast('报告已导出')});
document.querySelectorAll('.nav button').forEach(b=>b.addEventListener('click',()=>{document.querySelectorAll('.nav button').forEach(x=>x.classList.remove('active'));b.classList.add('active');document.getElementById(b.dataset.target).scrollIntoView({behavior:'smooth',block:'start'})}));
scan();
</script>
</body></html>`))

func findEdge() string {
    if p,err:=exec.LookPath("msedge.exe");err==nil{return p}
    candidates:=[]string{
        filepath.Join(os.Getenv("ProgramFiles(x86)"),"Microsoft","Edge","Application","msedge.exe"),
        filepath.Join(os.Getenv("ProgramFiles"),"Microsoft","Edge","Application","msedge.exe"),
        filepath.Join(os.Getenv("LOCALAPPDATA"),"Microsoft","Edge","Application","msedge.exe"),
    }
    for _,p:=range candidates {if p!="" {if _,err:=os.Stat(p);err==nil{return p}}}
    return ""
}

func launchUI(url string) {
    edge:=findEdge()
    if edge!="" {
        profile:=filepath.Join(os.TempDir(),"DevEnv-Edge-Profile")
        cmd:=exec.Command(edge,"--app="+url,"--user-data-dir="+profile,"--no-first-run","--disable-default-apps")
        if err:=cmd.Start();err==nil {
            go func(){_ = cmd.Wait(); time.Sleep(400*time.Millisecond); os.Exit(0)}()
            return
        }
    }
    _ = exec.Command("rundll32.exe","url.dll,FileProtocolHandler",url).Start()
}

func main(){
    mux:=http.NewServeMux()
    mux.HandleFunc("/",func(w http.ResponseWriter,r *http.Request){if r.URL.Path!="/"{http.NotFound(w,r);return};w.Header().Set("Content-Type","text/html; charset=utf-8");_ = page.Execute(w,map[string]string{"Version":appVersion})})
    mux.HandleFunc("/api/scan",func(w http.ResponseWriter,r *http.Request){w.Header().Set("Content-Type","application/json; charset=utf-8");w.Header().Set("Cache-Control","no-store");json.NewEncoder(w).Encode(scanAll())})
    ln,err:=net.Listen("tcp","127.0.0.1:0");if err!=nil{log.Fatal(err)}
    url:="http://"+ln.Addr().String()+"/"
    go func(){if err:=http.Serve(ln,mux);err!=nil{os.Exit(1)}}()
    launchUI(url)
    select{}
}
