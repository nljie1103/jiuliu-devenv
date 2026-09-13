<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import {
  Boxes,
  CheckCircle2,
  ChevronRight,
  CircleAlert,
  Code2,
  Download,
  FolderCog,
  HardDrive,
  Home,
  ListRestart,
  MoveRight,
  Menu,
  MonitorCog,
  Moon,
  PackagePlus,
  RefreshCw,
  ServerCog,
  ShieldAlert,
  ShieldCheck,
  Settings,
  Sparkles,
  Sun,
  SquareTerminal,
  Trash2,
  Wrench,
  X,
} from '@lucide/vue'
import AppBadge from '@/components/ui/AppBadge.vue'
import AppButton from '@/components/ui/AppButton.vue'
import AppCard from '@/components/ui/AppCard.vue'
import RuntimeIcon from '@/components/RuntimeIcon.vue'
import type { CategoryId, ManagementAction, ManagementCapabilities, ManagementPlan, ManagementRequest, OperationResult, ScanReport, ToolInstallation } from '@/types/environment'

type Page = 'home' | 'installed' | 'install' | 'settings'
type GroupedEnvironment = { family: string; category: CategoryId; items: ToolInstallation[] }

const page = ref<Page>('home')
const collapsed = ref(false)
const scanning = ref(false)
const scanError = ref('')
const scanStale = ref(false)
const report = ref<ScanReport | null>(null)
const dark = ref(window.matchMedia?.('(prefers-color-scheme: dark)').matches ?? false)
const installedCategory = ref<CategoryId>('runtime')
const installCategory = ref<CategoryId>('runtime')
const selectedFamily = ref<string | null>(null)
const selectedInstallation = ref<ToolInstallation | null>(null)
const capabilities = ref<ManagementCapabilities | null>(null)
const managementPlan = ref<ManagementPlan | null>(null)
const managementAction = ref<ManagementAction | null>(null)
const managementBusy = ref(false)
const managementError = ref('')
const operationResult = ref<OperationResult | null>(null)
const migrationTarget = ref('')
const interactiveFallback = ref(true)
const storageBusy = ref(false)
const storageMessage = ref('')

const nav = [
  { id: 'home' as const, label: '首页', icon: Home },
  { id: 'installed' as const, label: '已安装环境', icon: Boxes },
  { id: 'install' as const, label: '安装新环境', icon: PackagePlus },
  { id: 'settings' as const, label: '设置', icon: Settings },
]

const categories = [
  { id: 'runtime' as const, label: '运行时', sublabel: 'Runtime', icon: Code2, description: '语言运行时、虚拟机与包生态' },
  { id: 'toolchain' as const, label: '编译 / 构建', sublabel: 'Toolchain', icon: Wrench, description: '编译器、SDK 与构建系统' },
  { id: 'ide' as const, label: 'IDE / 编辑器', sublabel: 'IDE & Editor', icon: MonitorCog, description: '代码编辑器与集成开发环境' },
  { id: 'ai' as const, label: 'AI 开发工具', sublabel: 'AI Tools', icon: Sparkles, description: 'AI 编程客户端与命令行工具' },
  { id: 'devtools' as const, label: '基础开发工具', sublabel: 'Dev Tools', icon: SquareTerminal, description: '版本控制、终端、容器与系统工具' },
  { id: 'sdk' as const, label: '服务 / SDK / 驱动', sublabel: 'Services, SDK & Drivers', icon: ServerCog, description: '数据库、GPU、移动 SDK、抓包驱动与开发设备驱动' },
]

const catalog = [
  { family: 'Python', category: 'runtime' as const, description: 'Python.org 官方发行版，多版本并存与项目级切换。', status: 'v0.2' },
  { family: 'Node.js', category: 'runtime' as const, description: 'Node.js 官方 LTS / Current，多版本管理。', status: 'v0.2' },
  { family: 'Java', category: 'runtime' as const, description: 'Temurin / Microsoft OpenJDK / Oracle 等发行版。', status: 'v0.2' },
  { family: 'PHP', category: 'runtime' as const, description: 'Windows PHP 官方构建，多版本并存。', status: 'v0.2' },
  { family: '.NET', category: 'runtime' as const, description: '.NET SDK 与 Runtime 检测和版本管理。', status: '后续' },
  { family: 'Go', category: 'runtime' as const, description: 'Go 官方工具链与版本管理。', status: '后续' },
  { family: 'Rust', category: 'runtime' as const, description: 'rustup / toolchain / target 统一管理。', status: '后续' },
  { family: 'Ruby', category: 'runtime' as const, description: 'Ruby Runtime 与包工具。', status: '后续' },
  { family: 'Deno', category: 'runtime' as const, description: 'Deno Runtime 与工具链。', status: '后续' },
  { family: 'Bun', category: 'runtime' as const, description: 'Bun Runtime 与包管理。', status: '后续' },

  { family: 'MSVC', category: 'toolchain' as const, description: 'Visual Studio Build Tools、MSVC 与 MSBuild。', status: '后续' },
  { family: 'Windows SDK', category: 'toolchain' as const, description: 'Windows SDK 多版本检测与管理。', status: '后续' },
  { family: 'LLVM/Clang', category: 'toolchain' as const, description: 'LLVM / Clang Windows Toolchain。', status: '后续' },
  { family: 'GCC / MinGW', category: 'toolchain' as const, description: 'GCC、MinGW-w64 与 MSYS2 Toolchain。', status: '后续' },
  { family: 'CMake', category: 'toolchain' as const, description: 'CMake 构建系统。', status: '后续' },
  { family: 'Ninja', category: 'toolchain' as const, description: 'Ninja 构建工具。', status: '后续' },
  { family: 'Maven / Gradle', category: 'toolchain' as const, description: 'Java 构建工具。', status: '后续' },

  { family: 'VS Code', category: 'ide' as const, description: 'Visual Studio Code 安装、版本与更新检测。', status: '后续' },
  { family: 'Cursor', category: 'ide' as const, description: 'Cursor 编辑器安装、版本与更新检测。', status: '后续' },
  { family: 'Visual Studio', category: 'ide' as const, description: 'Visual Studio IDE 实例与工作负载。', status: '后续' },
  { family: 'JetBrains', category: 'ide' as const, description: 'IDEA、PyCharm、CLion、Rider 等 IDE。', status: '后续' },
  { family: 'Zed', category: 'ide' as const, description: 'Zed 编辑器。', status: '后续' },

  { family: 'Claude Code', category: 'ai' as const, description: 'Claude Code CLI 与桌面工具。', status: '后续' },
  { family: 'ChatGPT', category: 'ai' as const, description: 'ChatGPT Desktop（含 Codex）与 Codex CLI 配套工具。', status: '后续' },
  { family: 'WorkBuddy', category: 'ai' as const, description: 'WorkBuddy 开发工具检测与管理。', status: '后续' },
  { family: 'Gemini CLI', category: 'ai' as const, description: 'Gemini CLI 与相关开发工具。', status: '后续' },

  { family: 'Git', category: 'devtools' as const, description: 'Git for Windows 检测、安装与升级。', status: 'v0.2' },
  { family: 'GitHub CLI', category: 'devtools' as const, description: 'GitHub CLI（gh）安装与版本管理。', status: '后续' },
  { family: 'SSH', category: 'devtools' as const, description: 'OpenSSH Client 与命令行环境。', status: '后续' },
  { family: 'PowerShell', category: 'devtools' as const, description: 'Windows PowerShell / PowerShell 7。', status: '后续' },
  { family: 'WSL', category: 'devtools' as const, description: 'WSL 版本、发行版与默认实例。', status: '后续' },
  { family: 'Docker', category: 'devtools' as const, description: 'Docker Desktop / Engine / Compose。', status: '后续' },
  { family: 'Podman', category: 'devtools' as const, description: 'Podman Desktop / CLI。', status: '后续' },
  { family: 'VMware', category: 'devtools' as const, description: 'VMware Workstation / Player、虚拟网卡与相关服务。', status: '后续' },
  { family: 'VirtualBox', category: 'devtools' as const, description: 'VirtualBox 虚拟机、网络组件与驱动。', status: '后续' },
  { family: 'Wireshark', category: 'devtools' as const, description: 'Wireshark 抓包工具及 Npcap 依赖。', status: '后续' },
  { family: 'Fiddler', category: 'devtools' as const, description: 'Fiddler Classic / Everywhere 与代理调试环境。', status: '后续' },
  { family: 'Charles Proxy', category: 'devtools' as const, description: 'Charles HTTP/HTTPS 调试代理。', status: '后续' },
  { family: 'Burp Suite', category: 'devtools' as const, description: 'Burp Suite Web 调试与安全测试工具。', status: '后续' },

  { family: 'Android SDK', category: 'sdk' as const, description: 'Android SDK、platform-tools 与 ADB。', status: '后续' },
  { family: 'CUDA', category: 'sdk' as const, description: 'CUDA Toolkit、驱动兼容与 cuDNN。', status: '后续' },
  { family: 'MySQL', category: 'sdk' as const, description: 'MySQL Server / Client 与服务状态。', status: '后续' },
  { family: 'PostgreSQL', category: 'sdk' as const, description: 'PostgreSQL Server / Client 与服务状态。', status: '后续' },
  { family: 'Redis', category: 'sdk' as const, description: 'Redis Server / Client。', status: '后续' },
  { family: 'Npcap / WinPcap', category: 'sdk' as const, description: 'Wireshark 等抓包工具使用的网络捕获驱动。', status: '后续' },
  { family: 'Apple Mobile Device', category: 'sdk' as const, description: 'iPhone / iPad USB 通信与开发相关组件。', status: '后续' },
  { family: 'Android USB Driver', category: 'sdk' as const, description: 'ADB / Fastboot 设备连接相关 USB 驱动。', status: '后续' },
  { family: 'AWS / Azure / GCloud', category: 'sdk' as const, description: '常见云平台 CLI 与 SDK。', status: '后续' },
]

const grouped = computed<GroupedEnvironment[]>(() => {
  const groups = new Map<string, GroupedEnvironment>()
  for (const item of report.value?.installations ?? []) {
    const category = normalizeCategory(item.category)
    const key = `${category}:${item.family}`
    const existing = groups.get(key)
    if (existing) existing.items.push(item)
    else groups.set(key, { family: item.family, category, items: [item] })
  }
  return [...groups.values()].sort((a, b) => {
    const categoryOrder = categories.findIndex((item) => item.id === a.category) - categories.findIndex((item) => item.id === b.category)
    return categoryOrder || a.family.localeCompare(b.family)
  })
})

const installedGroups = computed(() => grouped.value.filter((group) => group.category === installedCategory.value))
const filteredCatalog = computed(() => catalog.filter((item) => item.category === installCategory.value))
const selectedGroup = computed(() => grouped.value.find((group) => group.family === selectedFamily.value) ?? null)
const issueCount = computed(() => report.value?.issues.filter((issue) => issue.level !== 'info').length ?? 0)
const assetCount = computed(() => grouped.value.length)

const primaryGroups = computed(() => [...grouped.value]
  .sort((a, b) => familyIssues(b.family).length - familyIssues(a.family).length || a.family.localeCompare(b.family))
  .slice(0, 6))

function normalizeCategory(value: string): CategoryId {
  return ['runtime', 'toolchain', 'ide', 'ai', 'devtools', 'sdk'].includes(value) ? value as CategoryId : 'devtools'
}

function categoryCount(category: CategoryId) {
  return grouped.value.filter((group) => group.category === category).length
}

function familyIssues(family: string) {
  return report.value?.issues.filter((issue) => issue.family === family && issue.level !== 'info') ?? []
}

function activeItem(items: ToolInstallation[]) {
  return items.find((item) => item.active)
    ?? items.find((item) => item.entryType !== 'alias' && item.entryType !== 'companion')
    ?? items.find((item) => item.entryType !== 'alias')
    ?? items[0]
}

function realEntryCount(items: ToolInstallation[]) {
  return items.filter((item) => ['runtime', 'toolchain', 'application', 'cli', 'service'].includes(item.entryType)).length
}

function aliasCount(items: ToolInstallation[]) {
  return items.filter((item) => item.entryType === 'alias').length
}

function companionCount(items: ToolInstallation[]) {
  return items.filter((item) => item.entryType === 'companion').length
}

function sdkCount(items: ToolInstallation[]) {
  return items.filter((item) => item.entryType === 'sdk' || item.entryType === 'runtime-component').length
}

function groupSummary(group: GroupedEnvironment) {
  const parts: string[] = []
  const real = realEntryCount(group.items)
  const aliases = aliasCount(group.items)
  const companion = companionCount(group.items)
  const components = sdkCount(group.items)
  if (real) parts.push(`${real} 个主入口`)
  if (aliases) parts.push(`${aliases} 个别名`)
  if (companion) parts.push(`${companion} 个配套工具`)
  if (components) parts.push(`${components} 个 SDK / Runtime 组件`)
  const installs = group.items.filter((item) => item.entryType === 'installation' || item.entryType === 'suite').length
  if (installs) parts.push(`${installs} 个安装记录`)
  return parts.length ? parts.join(' · ') : `${group.items.length} 条记录`
}

function entryTypeLabel(value: string) {
  const labels: Record<string, string> = {
    runtime: '运行时入口',
    alternate: '备用入口',
    alias: '系统别名',
    companion: '配套工具',
    installation: '安装记录',
    suite: '工具套件',
    toolchain: '工具链',
    sdk: 'SDK',
    'runtime-component': 'Runtime 组件',
    application: '桌面应用',
    cli: 'CLI',
    service: '服务 / CLI',
    driver: '驱动 / 系统组件',
  }
  return labels[value] ?? value
}

function shortVersion(value: string) {
  const trimmed = value.replace(/\s+/g, ' ').trim()
  return trimmed.length > 76 ? `${trimmed.slice(0, 73)}...` : trimmed
}

async function scan() {
  scanning.value = true
  scanError.value = ''
  try {
    report.value = await invoke<ScanReport>('scan_environment')
    scanStale.value = false
  } catch (error) {
    scanError.value = String(error)
  } finally {
    scanning.value = false
  }
}


function actionableItem(item: ToolInstallation) {
  return !['alias', 'companion', 'alternate', 'runtime-component'].includes(item.entryType)
}

function ownershipLabel(value?: string) {
  const labels: Record<string, string> = { managed: 'DevEnv 托管', external: '外部安装', system: '系统组件', unknown: '未知来源' }
  return labels[value ?? 'unknown'] ?? value ?? '未知来源'
}

function uninstallStrategyLabel(value?: string) {
  const labels: Record<string, string> = {
    managed: 'DevEnv 托管', msi: 'Windows Installer (MSI)', 'quiet-uninstall': '官方静默卸载', 'uninstall-string': '官方卸载器',
    appx: 'Microsoft Store / AppX', portable: '便携式环境', none: '未识别',
  }
  return labels[value ?? 'none'] ?? value ?? '未识别'
}

async function openManagement(item: ToolInstallation) {
  selectedInstallation.value = item
  capabilities.value = null
  managementPlan.value = null
  managementAction.value = null
  managementError.value = ''
  operationResult.value = null
  migrationTarget.value = ''
  try {
    capabilities.value = await invoke<ManagementCapabilities>('get_management_capabilities', { installation: item })
  } catch (error) {
    managementError.value = String(error)
  }
}

function closeManagement() {
  selectedInstallation.value = null
  capabilities.value = null
  managementPlan.value = null
  managementAction.value = null
  managementError.value = ''
  operationResult.value = null
  migrationTarget.value = ''
}

async function prepareManagement(action: ManagementAction) {
  if (!selectedInstallation.value) return
  managementAction.value = action
  managementError.value = ''
  operationResult.value = null
  managementBusy.value = true
  try {
    const request: ManagementRequest = {
      action,
      installation: selectedInstallation.value,
      targetPath: action === 'migrate' ? migrationTarget.value.trim() : null,
      interactiveFallback: interactiveFallback.value,
    }
    managementPlan.value = await invoke<ManagementPlan>('get_management_plan', { request })
  } catch (error) {
    managementError.value = String(error)
  } finally {
    managementBusy.value = false
  }
}

async function executeManagement() {
  if (!selectedInstallation.value || !managementAction.value || !managementPlan.value?.supported) return
  managementError.value = ''
  operationResult.value = null
  managementBusy.value = true
  try {
    const request: ManagementRequest = {
      action: managementAction.value,
      installation: selectedInstallation.value,
      targetPath: managementAction.value === 'migrate' ? migrationTarget.value.trim() : null,
      interactiveFallback: interactiveFallback.value,
    }
    operationResult.value = await invoke<OperationResult>('execute_management_action', { request })
    if (operationResult.value.needsRescan) scanStale.value = true
  } catch (error) {
    managementError.value = String(error)
  } finally {
    managementBusy.value = false
  }
}


async function purgeQuarantine() {
  storageBusy.value = true
  storageMessage.value = ''
  try {
    const result = await invoke<OperationResult>('purge_quarantine')
    storageMessage.value = [result.message, ...result.details].join(' ')
    scanStale.value = true
  } catch (error) {
    storageMessage.value = String(error)
  } finally {
    storageBusy.value = false
  }
}

function setDark(value: boolean) {
  dark.value = value
  document.documentElement.classList.toggle('dark', value)
}

onMounted(() => {
  // Startup must stay instant and quiet. Scanning is only started by an explicit user action.
  setDark(dark.value)
})
</script>

<template>
  <div class="h-screen min-h-[620px] bg-background text-foreground">
    <div class="flex h-full min-w-0 overflow-hidden">
      <aside class="flex shrink-0 flex-col border-r border-border bg-sidebar transition-[width] duration-200" :class="collapsed ? 'w-[68px]' : 'w-[228px]'">
        <div class="flex h-16 items-center gap-2 border-b border-border px-3">
          <AppButton variant="ghost" size="icon" aria-label="展开或收起侧边栏" @click="collapsed = !collapsed"><Menu class="h-5 w-5" /></AppButton>
          <div v-if="!collapsed" class="min-w-0">
            <div class="truncate text-sm font-semibold">九流</div>
            <div class="truncate text-[11px] text-muted-foreground">构建环境安装与整理</div>
          </div>
        </div>

        <nav class="flex-1 space-y-1 p-2">
          <button v-for="item in nav" :key="item.id" type="button" class="flex h-10 w-full items-center rounded-md text-sm transition-colors" :class="[page === item.id ? 'bg-accent font-medium text-accent-foreground' : 'text-muted-foreground hover:bg-accent/60 hover:text-foreground', collapsed ? 'justify-center px-0' : 'gap-3 px-3']" :title="collapsed ? item.label : undefined" @click="page = item.id">
            <component :is="item.icon" class="h-[18px] w-[18px] shrink-0" />
            <span v-if="!collapsed">{{ item.label }}</span>
          </button>
        </nav>

        <div class="border-t border-border p-2">
          <div v-if="!collapsed" class="px-3 py-2 text-[11px] text-muted-foreground">v0.2.2 · 手动扫描 / 生命周期管理</div>
        </div>
      </aside>

      <main class="min-w-0 flex-1 overflow-y-auto">
        <header class="sticky top-0 z-10 flex h-16 items-center justify-between border-b border-border bg-background/95 px-6 backdrop-blur">
          <div>
            <h1 class="text-base font-semibold">{{ nav.find((item) => item.id === page)?.label }}</h1>
            <p v-if="page === 'home'" class="text-xs text-muted-foreground">查看这台 Windows 的开发资产与环境状态</p>
          </div>
          <div v-if="page === 'home' || page === 'installed'" class="flex items-center gap-2">
            <AppBadge v-if="scanStale && report" variant="warning">结果已变化，请手动扫描</AppBadge>
            <AppButton variant="outline" size="sm" :disabled="scanning" @click="scan">
              <RefreshCw class="h-3.5 w-3.5" :class="scanning ? 'animate-spin' : ''" />
              {{ scanning ? '正在扫描' : report ? '重新扫描' : '扫描环境' }}
            </AppButton>
          </div>
        </header>

        <div class="mx-auto max-w-[1320px] p-6">
          <div v-if="scanError" class="mb-5 rounded-lg border border-red-500/20 bg-red-500/10 p-4 text-sm text-red-600 dark:text-red-400">扫描失败：{{ scanError }}</div>

          <template v-if="page === 'home'">
            <AppCard v-if="!report && !scanning" class="p-10 text-center">
              <RefreshCw class="mx-auto h-8 w-8 text-muted-foreground" />
              <h2 class="mt-4 text-lg font-semibold">尚未扫描这台电脑</h2>
              <p class="mx-auto mt-2 max-w-xl text-sm leading-6 text-muted-foreground">为了保证启动速度，DevEnv 启动时不会自动扫描。点击后才会读取 PATH、注册表与开发工具版本；扫描采用限流并发：命令探测最多 4 路、较重的注册表 / AppX / SDK 收集最多 2 路，不会一次性启动几十个进程。</p>
              <AppButton class="mt-5" :disabled="scanning" @click="scan"><RefreshCw class="h-4 w-4" />开始扫描</AppButton>
            </AppCard>
            <template v-else>
            <div class="grid gap-4 lg:grid-cols-[1.3fr_.7fr]">
              <AppCard class="p-5">
                <div class="flex items-start justify-between gap-4">
                  <div>
                    <p class="text-sm font-medium">环境健康度</p>
                    <p class="mt-1 text-xs text-muted-foreground">多版本本身不扣分；只对入口不一致、目录分散、PATH 重复/失效和环境变量错误等真实混乱扣分</p>
                  </div>
                  <AppBadge :variant="(report?.healthScore ?? 0) >= 80 ? 'success' : (report?.healthScore ?? 0) >= 60 ? 'warning' : 'danger'">{{ scanning && !report ? '扫描中' : `${report?.healthScore ?? '--'} / 100` }}</AppBadge>
                </div>
                <div class="mt-6 flex items-end gap-4">
                  <div class="text-5xl font-semibold tracking-tight">{{ report?.healthScore ?? '--' }}</div>
                  <div class="pb-1 text-sm text-muted-foreground">{{ assetCount }} 类开发资产 · {{ issueCount }} 个需要关注的问题</div>
                </div>
                <div class="mt-5 h-2 overflow-hidden rounded-full bg-muted"><div class="h-full rounded-full bg-foreground transition-all" :style="{ width: `${report?.healthScore ?? 0}%` }"></div></div>
              </AppCard>

              <AppCard class="p-5">
                <p class="text-sm font-medium">扫描信息</p>
                <div class="mt-4 space-y-3 text-sm">
                  <div class="flex justify-between gap-4"><span class="text-muted-foreground">设备</span><span class="truncate">{{ report?.hostname ?? '—' }}</span></div>
                  <div class="flex justify-between gap-4"><span class="text-muted-foreground">用户</span><span class="truncate">{{ report?.username ?? '—' }}</span></div>
                  <div class="flex justify-between gap-4"><span class="text-muted-foreground">开发资产</span><span>{{ assetCount }}</span></div>
                  <div class="flex justify-between gap-4"><span class="text-muted-foreground">扫描记录</span><span>{{ report?.installations.length ?? 0 }}</span></div>
                  <div class="flex justify-between gap-4"><span class="text-muted-foreground">PATH 总项</span><span>{{ report?.pathEntries.length ?? 0 }}</span></div>
                  <div class="flex justify-between gap-4"><span class="text-muted-foreground">用户 / 系统 PATH</span><span>{{ report?.userPathEntries.length ?? 0 }} / {{ report?.systemPathEntries.length ?? 0 }}</span></div>
                  <div class="flex justify-between gap-4"><span class="text-muted-foreground">扫描耗时</span><span>{{ report ? `${(report.scanDurationMs / 1000).toFixed(2)} s` : '—' }}</span></div>
                </div>
              </AppCard>
            </div>

            <div class="mt-5 grid gap-2 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-6">
              <button v-for="category in categories" :key="category.id" type="button" class="rounded-xl border border-border bg-card p-3 text-left hover:bg-accent/50" @click="page = 'installed'; installedCategory = category.id">
                <div class="flex items-center justify-between"><component :is="category.icon" class="h-4 w-4" /><AppBadge variant="secondary">{{ categoryCount(category.id) }}</AppBadge></div>
                <div class="mt-2 truncate text-sm font-medium">{{ category.label }}</div>
                <div class="truncate text-[10px] text-muted-foreground">{{ category.sublabel }}</div>
              </button>
            </div>

            <div class="mt-7 flex items-center justify-between">
              <div><h2 class="text-sm font-semibold">重点环境概览</h2><p class="mt-1 text-xs text-muted-foreground">优先显示存在问题的环境，再展示其他主要开发资产。</p></div>
              <button type="button" class="flex items-center gap-1 text-xs text-muted-foreground hover:text-foreground" @click="page = 'installed'">查看全部 <ChevronRight class="h-3.5 w-3.5" /></button>
            </div>

            <div v-if="scanning && !report" class="mt-4 grid gap-3 md:grid-cols-2 xl:grid-cols-3"><div v-for="i in 6" :key="i" class="h-32 animate-pulse rounded-xl border border-border bg-muted/40"></div></div>
            <div v-else-if="primaryGroups.length" class="mt-4 grid gap-3 md:grid-cols-2 xl:grid-cols-3">
              <AppCard v-for="group in primaryGroups" :key="group.category + group.family" class="p-4">
                <div class="flex items-start gap-3">
                  <RuntimeIcon :family="group.family" />
                  <div class="min-w-0 flex-1">
                    <div class="flex items-center justify-between gap-2">
                      <span class="truncate font-medium">{{ group.family }}</span>
                      <AppBadge :variant="familyIssues(group.family).length ? 'warning' : 'success'">{{ familyIssues(group.family).length ? '需检查' : '正常' }}</AppBadge>
                    </div>
                    <p class="mt-1 truncate text-xs text-muted-foreground">{{ shortVersion(activeItem(group.items)?.version || '版本未知') }}</p>
                    <p class="mt-4 text-xs text-muted-foreground">{{ groupSummary(group) }}</p>
                  </div>
                </div>
              </AppCard>
            </div>

            <div class="mt-7">
              <h2 class="text-sm font-semibold">需要关注</h2>
              <div class="mt-3 space-y-2">
                <div v-for="issue in report?.issues.filter((item) => item.level !== 'info').slice(0, 6)" :key="issue.title + issue.description" class="flex gap-3 rounded-lg border border-border p-3">
                  <CircleAlert class="mt-0.5 h-4 w-4 shrink-0 text-amber-500" />
                  <div class="min-w-0 flex-1"><div class="flex items-center gap-2"><p class="text-sm font-medium">{{ issue.title }}</p><AppBadge v-if="issue.penalty > 0" variant="warning">-{{ issue.penalty }}</AppBadge></div><p class="mt-1 text-xs leading-5 text-muted-foreground">{{ issue.description }}</p></div>
                </div>
                <div v-if="report && issueCount === 0" class="flex gap-3 rounded-lg border border-border p-4"><CheckCircle2 class="h-4 w-4 text-emerald-500" /><span class="text-sm">暂未发现明显环境冲突。</span></div>
              </div>
            </div>
            </template>
          </template>

          <template v-else-if="page === 'installed'">
            <AppCard v-if="!report && !scanning" class="p-10 text-center">
              <Boxes class="mx-auto h-8 w-8 text-muted-foreground" />
              <h2 class="mt-4 text-lg font-semibold">需要先手动扫描</h2>
              <p class="mt-2 text-sm text-muted-foreground">启动不会自动扫描；扫描完成后再按六大分类展示已安装开发资产。</p>
              <AppButton class="mt-5" @click="scan"><RefreshCw class="h-4 w-4" />扫描环境</AppButton>
            </AppCard>
            <template v-else>
            <div class="mb-5">
              <h2 class="text-lg font-semibold">已安装环境</h2>
              <p class="mt-1 text-sm text-muted-foreground">先按分类筛选，再用卡片查看产品；版本、路径、别名和配套工具只在详情中展开。</p>
            </div>

            <div class="grid gap-2 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-6">
              <button v-for="category in categories" :key="category.id" type="button" class="min-w-0 rounded-xl border p-3 text-left transition-colors" :class="installedCategory === category.id ? 'border-foreground/20 bg-accent text-accent-foreground' : 'border-border bg-card hover:bg-accent/50'" @click="installedCategory = category.id">
                <div class="flex items-center justify-between gap-2"><component :is="category.icon" class="h-4 w-4 shrink-0" /><AppBadge variant="secondary">{{ categoryCount(category.id) }}</AppBadge></div>
                <div class="mt-2 truncate text-sm font-medium">{{ category.label }}</div><div class="truncate text-[10px] text-muted-foreground">{{ category.sublabel }}</div>
              </button>
            </div>

            <div class="mt-5 flex items-end justify-between gap-4">
              <div><h3 class="font-medium">{{ categories.find((item) => item.id === installedCategory)?.label }}</h3><p class="mt-1 text-xs text-muted-foreground">{{ categories.find((item) => item.id === installedCategory)?.description }}</p></div>
              <span class="text-xs text-muted-foreground">{{ installedGroups.length }} 类资产</span>
            </div>

            <div v-if="installedGroups.length" class="mt-3 grid gap-3 md:grid-cols-2 xl:grid-cols-3">
              <AppCard v-for="group in installedGroups" :key="group.category + group.family" class="flex min-h-[180px] flex-col p-4">
                <div class="flex items-start gap-3">
                  <RuntimeIcon :family="group.family" />
                  <div class="min-w-0 flex-1">
                    <div class="flex items-center justify-between gap-2"><span class="truncate font-medium">{{ group.family }}</span><AppBadge :variant="familyIssues(group.family).length ? 'warning' : 'success'">{{ familyIssues(group.family).length ? `${familyIssues(group.family).length} 问题` : '正常' }}</AppBadge></div>
                    <p class="mt-1 text-xs text-muted-foreground">{{ groupSummary(group) }}</p>
                  </div>
                </div>
                <div class="mt-5 min-w-0 flex-1"><p class="text-xs text-muted-foreground">当前 / 主要识别</p><p class="mt-1 line-clamp-2 text-sm font-medium leading-5">{{ shortVersion(activeItem(group.items)?.version || '版本未知') }}</p><p class="mt-2 truncate font-mono text-[11px] text-muted-foreground" :title="activeItem(group.items)?.executable">{{ activeItem(group.items)?.executable || '—' }}</p></div>
                <div class="mt-4 flex items-center justify-between border-t border-border pt-3"><span class="text-xs text-muted-foreground">共 {{ group.items.length }} 条扫描记录</span><AppButton variant="ghost" size="sm" @click="selectedFamily = group.family">查看详情</AppButton></div>
              </AppCard>
            </div>

            <AppCard v-else class="mt-3 p-10 text-center"><component :is="categories.find((item) => item.id === installedCategory)?.icon ?? Boxes" class="mx-auto h-7 w-7 text-muted-foreground" /><p class="mt-3 text-sm font-medium">当前分类暂无已识别资产</p><p class="mt-1 text-xs text-muted-foreground">v0.2.2 已扩大扫描范围，后续仍会继续补充更多应用识别规则。</p></AppCard>
            </template>
          </template>

          <template v-else-if="page === 'install'">
            <div class="mb-5 flex items-end justify-between gap-4"><div><h2 class="text-lg font-semibold">安装新环境</h2><p class="mt-1 text-sm text-muted-foreground">安装与已安装页面使用完全相同的六大分类；当前版本先完善生命周期管理，官方安装 Provider 将逐项接入。</p></div><AppBadge variant="outline">Preview</AppBadge></div>

            <div class="grid gap-2 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-6">
              <button v-for="category in categories" :key="category.id" type="button" class="min-w-0 rounded-xl border p-3 text-left transition-colors" :class="installCategory === category.id ? 'border-foreground/20 bg-accent text-accent-foreground' : 'border-border bg-card hover:bg-accent/50'" @click="installCategory = category.id">
                <div class="flex items-center justify-between gap-2"><component :is="category.icon" class="h-4 w-4 shrink-0" /><AppBadge variant="secondary">{{ catalog.filter((item) => item.category === category.id).length }}</AppBadge></div>
                <div class="mt-2 truncate text-sm font-medium">{{ category.label }}</div><div class="truncate text-[10px] text-muted-foreground">{{ category.sublabel }}</div>
              </button>
            </div>

            <div class="mt-5"><h3 class="font-medium">{{ categories.find((item) => item.id === installCategory)?.label }}</h3><p class="mt-1 text-xs text-muted-foreground">{{ categories.find((item) => item.id === installCategory)?.description }}</p></div>
            <div class="mt-3 grid gap-3 md:grid-cols-2 xl:grid-cols-3">
              <AppCard v-for="item in filteredCatalog" :key="item.family" class="flex min-h-44 flex-col p-5">
                <div class="flex items-center justify-between"><RuntimeIcon :family="item.family" /><AppBadge variant="secondary">{{ item.status }}</AppBadge></div>
                <h3 class="mt-4 font-medium">{{ item.family }}</h3><p class="mt-2 flex-1 text-xs leading-5 text-muted-foreground">{{ item.description }}</p>
                <AppButton class="mt-4 w-full" variant="outline" disabled><Download class="h-4 w-4" />{{ item.status === 'v0.2' ? 'Provider 开发中' : '后续接入' }}</AppButton>
              </AppCard>
            </div>
          </template>

          <template v-else>
            <div class="mb-5"><h2 class="text-lg font-semibold">设置</h2><p class="mt-1 text-sm text-muted-foreground">启动不自动扫描；目录必须透明、可解释、有生命周期。只有真正执行管理写操作时才按需创建 transactions；其余目录仍保持按需创建。</p></div>

            <AppCard class="p-5">
              <div class="flex items-start gap-3">
                <HardDrive class="mt-0.5 h-5 w-5 text-muted-foreground" />
                <div class="min-w-0 flex-1"><p class="font-medium">存储与目录规范</p><p class="mt-1 text-xs leading-5 text-muted-foreground">所有 DevEnv 自有数据只允许进入一个应用数据根目录；托管环境、下载、缓存和过渡目录都有固定职责。外部环境默认不做模糊删除。</p></div>
                <AppBadge variant="success">按需写入</AppBadge>
              </div>
              <div class="mt-4 grid gap-3 md:grid-cols-2 xl:grid-cols-3">
                <div v-for="item in report?.storagePaths ?? []" :key="item.id" class="rounded-lg border border-border p-4">
                  <div class="flex items-start justify-between gap-3"><div><p class="text-sm font-medium">{{ item.label }}</p><p class="mt-1 text-[11px] text-muted-foreground">{{ item.owner }}</p></div><AppBadge :variant="item.exists ? 'success' : item.planned ? 'secondary' : 'outline'">{{ item.exists ? '已存在' : item.planned ? '按需创建' : '未发现' }}</AppBadge></div>
                  <div class="mt-3 break-all rounded-md bg-muted/50 px-3 py-2 font-mono text-[11px] text-muted-foreground">{{ item.path }}</div>
                  <p class="mt-3 text-xs leading-5 text-muted-foreground">{{ item.purpose }}</p><p class="mt-2 text-[11px] leading-5 text-muted-foreground">生命周期：{{ item.lifecycle }}</p>
                </div>
              </div>
            </AppCard>

            <div class="mt-4 grid gap-4 lg:grid-cols-3">
              <AppCard class="p-5"><FolderCog class="h-5 w-5 text-muted-foreground" /><p class="mt-3 font-medium">环境安装目录</p><p class="mt-1 text-xs leading-5 text-muted-foreground">默认规划：%LOCALAPPDATA%\Jiuliu\DevEnv\Environments。后续 Provider 安装页会允许改到 D 盘；只有真正安装托管环境时才创建。</p></AppCard>
              <AppCard class="p-5"><Wrench class="h-5 w-5 text-muted-foreground" /><p class="mt-3 font-medium">下载与过渡目录</p><p class="mt-1 text-xs leading-5 text-muted-foreground">downloads 默认安装成功后删除安装包；staging 无论成功或失败都清理；cache 可随时清空且不能影响已安装环境。</p></AppCard>
              <AppCard class="p-5"><CheckCircle2 class="h-5 w-5 text-emerald-500" /><p class="mt-3 font-medium">安全边界</p><p class="mt-1 text-xs leading-5 text-muted-foreground">DevEnv 不拥有的文件与目录默认不做模糊删除。任何 PATH / 环境变量、迁移或卸载操作都会先展示计划并创建 transaction 记录。</p></AppCard>
            </div>

            <div class="mt-4 grid gap-4 lg:grid-cols-2">
              <AppCard class="p-5"><p class="font-medium">事务与隔离区</p><p class="mt-1 text-xs leading-5 text-muted-foreground">卸载/迁移时，为了避免误删，旧目录可能先进入 transactions/quarantine。确认无需恢复后可以一键释放空间；transaction.json 会保留作为操作记录。</p><div class="mt-4 flex items-center gap-3"><AppButton variant="outline" size="sm" :disabled="storageBusy" @click="purgeQuarantine"><Trash2 class="h-4 w-4" />{{ storageBusy ? '正在清理…' : '清理隔离区' }}</AppButton><span v-if="storageMessage" class="text-xs text-muted-foreground">{{ storageMessage }}</span></div></AppCard>
              <AppCard class="p-5"><p class="font-medium">外观</p><p class="mt-1 text-xs text-muted-foreground">主题状态当前只保存在本次运行内，不额外写配置文件。</p><div class="mt-4 flex gap-2"><AppButton :variant="!dark ? 'default' : 'outline'" size="sm" @click="setDark(false)"><Sun class="h-4 w-4" />浅色</AppButton><AppButton :variant="dark ? 'default' : 'outline'" size="sm" @click="setDark(true)"><Moon class="h-4 w-4" />深色</AppButton></div></AppCard>
            </div>
          </template>
        </div>
      </main>
    </div>

    <div v-if="selectedGroup" class="fixed inset-0 z-50 flex items-center justify-center bg-black/35 p-5" @click.self="selectedFamily = null">
      <AppCard class="max-h-[82vh] w-full max-w-4xl overflow-hidden shadow-2xl">
        <div class="flex items-center gap-3 border-b border-border p-5">
          <RuntimeIcon :family="selectedGroup.family" />
          <div class="min-w-0 flex-1"><div class="flex items-center gap-2"><h3 class="font-semibold">{{ selectedGroup.family }}</h3><AppBadge variant="secondary">{{ selectedGroup.items.length }} 条记录</AppBadge></div><p class="mt-1 text-xs text-muted-foreground">版本、当前生效入口、系统别名、安装记录与来源</p></div>
          <AppButton variant="ghost" size="icon" aria-label="关闭详情" @click="selectedFamily = null"><X class="h-4 w-4" /></AppButton>
        </div>
        <div class="max-h-[66vh] overflow-y-auto p-5">
          <div class="grid gap-3 md:grid-cols-2">
            <div v-for="item in selectedGroup.items" :key="item.entryType + item.executable + item.version" class="rounded-lg border border-border p-4">
              <div class="flex items-start justify-between gap-4">
                <div class="min-w-0"><div class="flex flex-wrap items-center gap-2"><AppBadge v-if="item.active" variant="success">当前生效</AppBadge><AppBadge :variant="item.entryType === 'alias' ? 'warning' : 'secondary'">{{ entryTypeLabel(item.entryType) }}</AppBadge></div><p class="mt-2 whitespace-pre-wrap text-sm font-medium leading-5">{{ item.version || '版本未知' }}</p></div>
                <AppBadge variant="outline">{{ item.source }}</AppBadge>
              </div>
              <div class="mt-3 break-all rounded-md bg-muted/50 px-3 py-2 font-mono text-[11px] text-muted-foreground">{{ item.executable || '路径未提供' }}</div>
              <p v-if="item.note" class="mt-2 text-xs leading-5 text-muted-foreground">{{ item.note }}</p>
              <div class="mt-4 flex justify-end">
                <AppButton v-if="actionableItem(item)" variant="outline" size="sm" @click="openManagement(item)"><Wrench class="h-3.5 w-3.5" />管理</AppButton>
                <span v-else class="text-[11px] text-muted-foreground">该记录由主环境统一管理</span>
              </div>
            </div>
          </div>
        </div>
      </AppCard>
    </div>

    <div v-if="selectedInstallation" class="fixed inset-0 z-[60] flex items-center justify-center bg-black/45 p-5" @click.self="closeManagement">
      <AppCard class="max-h-[88vh] w-full max-w-5xl overflow-hidden shadow-2xl">
        <div class="flex items-center gap-3 border-b border-border p-5">
          <RuntimeIcon :family="selectedInstallation.family" />
          <div class="min-w-0 flex-1">
            <div class="flex flex-wrap items-center gap-2"><h3 class="font-semibold">管理 {{ selectedInstallation.family }}</h3><AppBadge variant="secondary">{{ selectedInstallation.version }}</AppBadge></div>
            <p class="mt-1 truncate font-mono text-[11px] text-muted-foreground">{{ selectedInstallation.executable }}</p>
          </div>
          <AppButton variant="ghost" size="icon" aria-label="关闭管理" @click="closeManagement"><X class="h-4 w-4" /></AppButton>
        </div>

        <div class="max-h-[74vh] overflow-y-auto p-5">
          <div v-if="managementError" class="mb-4 rounded-lg border border-red-500/20 bg-red-500/10 p-3 text-sm text-red-600 dark:text-red-400">{{ managementError }}</div>
          <div v-if="operationResult" class="mb-4 rounded-lg border border-emerald-500/20 bg-emerald-500/10 p-4">
            <div class="flex items-center gap-2 text-sm font-medium"><CheckCircle2 class="h-4 w-4 text-emerald-500" />{{ operationResult.message }}</div>
            <ul class="mt-2 space-y-1 text-xs text-muted-foreground"><li v-for="detail in operationResult.details" :key="detail">• {{ detail }}</li></ul>
            <p v-if="operationResult.transactionPath" class="mt-2 break-all font-mono text-[10px] text-muted-foreground">事务记录：{{ operationResult.transactionPath }}</p>
          </div>

          <div v-if="!capabilities" class="py-12 text-center text-sm text-muted-foreground">正在分析安装类型与可管理能力…</div>
          <template v-else>
            <div class="grid gap-3 lg:grid-cols-3">
              <div class="rounded-xl border border-border p-4">
                <div class="flex items-center justify-between"><span class="text-sm font-medium">所有权</span><AppBadge variant="outline">{{ ownershipLabel(capabilities.ownership) }}</AppBadge></div>
                <p class="mt-3 break-all font-mono text-[11px] text-muted-foreground">{{ capabilities.installRoot || '未识别安装根目录' }}</p>
              </div>
              <div class="rounded-xl border border-border p-4">
                <div class="flex items-center justify-between"><span class="text-sm font-medium">卸载策略</span><AppBadge variant="outline">{{ uninstallStrategyLabel(capabilities.uninstallStrategy) }}</AppBadge></div>
                <p class="mt-3 text-xs leading-5 text-muted-foreground">优先静默卸载；无法可靠静默时才回退官方卸载界面。</p>
              </div>
              <div class="rounded-xl border border-border p-4">
                <div class="flex items-center justify-between"><span class="text-sm font-medium">迁移方式</span><AppBadge variant="outline">{{ capabilities.migrateMode === 'move' ? '真实目录迁移' : capabilities.migrateMode === 'reinstall' ? '需重装迁移' : '不可迁移' }}</AppBadge></div>
                <p class="mt-3 text-xs leading-5 text-muted-foreground">{{ capabilities.note || '当前未发现额外限制。' }}</p>
              </div>
            </div>

            <div class="mt-5 grid gap-4 lg:grid-cols-2">
              <section class="rounded-xl border border-border p-4">
                <div class="flex items-center gap-2"><ShieldCheck class="h-4 w-4" /><h4 class="text-sm font-semibold">系统环境</h4></div>
                <p class="mt-1 text-xs leading-5 text-muted-foreground">只调整 PATH，不移动或删除环境本体。系统级操作会触发一次 UAC。</p>
                <div class="mt-4 grid grid-cols-2 gap-2">
                  <AppButton variant="outline" size="sm" :disabled="!capabilities.canAddUserPath" @click="prepareManagement('add-user-path')">添加用户 PATH</AppButton>
                  <AppButton variant="outline" size="sm" :disabled="!capabilities.canRemoveUserPath" @click="prepareManagement('remove-user-path')">移除用户 PATH</AppButton>
                  <AppButton variant="outline" size="sm" :disabled="!capabilities.canAddSystemPath" @click="prepareManagement('add-system-path')">添加系统 PATH</AppButton>
                  <AppButton variant="outline" size="sm" :disabled="!capabilities.canRemoveSystemPath" @click="prepareManagement('remove-system-path')">移除系统 PATH</AppButton>
                </div>
              </section>

              <section class="rounded-xl border border-border p-4">
                <div class="flex items-center gap-2"><MoveRight class="h-4 w-4" /><h4 class="text-sm font-semibold">迁移安装位置</h4></div>
                <p class="mt-1 text-xs leading-5 text-muted-foreground">只有确认可重定位的便携式 / DevEnv 托管环境才直接搬目录；安装器型环境不会暴力移动。</p>
                <input v-model="migrationTarget" type="text" class="mt-3 h-9 w-full rounded-md border border-border bg-background px-3 text-sm outline-none focus:ring-2 focus:ring-ring" placeholder="例如 D:\JiuliuDevEnv\Environments\php\8.3" />
                <AppButton class="mt-2 w-full" variant="outline" size="sm" :disabled="!capabilities.canMigrate || !migrationTarget.trim()" @click="prepareManagement('migrate')"><MoveRight class="h-3.5 w-3.5" />迁移</AppButton>
              </section>
            </div>

            <section class="mt-4 rounded-xl border border-border p-4">
              <div class="flex items-center gap-2"><ListRestart class="h-4 w-4" /><h4 class="text-sm font-semibold">生命周期</h4></div>
              <div class="mt-3 grid gap-2 sm:grid-cols-3">
                <AppButton variant="outline" :disabled="!capabilities.canReinstall" @click="prepareManagement('reinstall')"><ListRestart class="h-4 w-4" />重新安装</AppButton>
                <AppButton variant="outline" :disabled="!capabilities.canUninstall" @click="prepareManagement('uninstall')"><Trash2 class="h-4 w-4" />一键卸载</AppButton>
                <AppButton variant="destructive" :disabled="!capabilities.canCleanUninstall" @click="prepareManagement('clean-uninstall')"><ShieldAlert class="h-4 w-4" />彻底卸载</AppButton>
              </div>
              <label class="mt-3 flex items-center gap-2 text-xs text-muted-foreground"><input v-model="interactiveFallback" type="checkbox" class="h-4 w-4" />静默卸载失败时，允许自动打开官方卸载界面</label>
            </section>

            <section v-if="managementPlan" class="mt-5 rounded-xl border border-border bg-muted/20 p-4">
              <div class="flex flex-wrap items-start justify-between gap-3">
                <div><div class="flex items-center gap-2"><h4 class="font-semibold">{{ managementPlan.title }}</h4><AppBadge :variant="managementPlan.supported ? 'success' : 'warning'">{{ managementPlan.supported ? '可执行' : '暂不支持' }}</AppBadge><AppBadge v-if="managementPlan.requiresAdmin" variant="warning">需要管理员权限</AppBadge></div><p class="mt-1 text-xs leading-5 text-muted-foreground">{{ managementPlan.summary }}</p></div>
                <AppButton v-if="managementPlan.supported" :disabled="managementBusy" @click="executeManagement">{{ managementBusy ? '正在执行…' : '确认执行' }}</AppButton>
              </div>
              <div class="mt-4 space-y-2">
                <div v-for="(item, index) in managementPlan.steps" :key="index" class="flex gap-3 rounded-lg border border-border bg-background p-3">
                  <span class="flex h-6 w-6 shrink-0 items-center justify-center rounded-full bg-muted text-[11px] font-medium">{{ index + 1 }}</span>
                  <div><p class="text-sm font-medium">{{ item.title }}</p><p class="mt-1 text-xs leading-5 text-muted-foreground">{{ item.detail }}</p></div>
                </div>
              </div>
              <div v-if="managementPlan.warnings.length" class="mt-3 rounded-lg border border-amber-500/20 bg-amber-500/10 p-3 text-xs leading-5 text-amber-700 dark:text-amber-300"><p v-for="warning in managementPlan.warnings" :key="warning">• {{ warning }}</p></div>
            </section>
          </template>
        </div>
      </AppCard>
    </div>
  </div>
</template>
