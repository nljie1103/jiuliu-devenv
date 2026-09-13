<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import {
  Boxes,
  CheckCircle2,
  ChevronRight,
  CircleAlert,
  Download,
  FolderCog,
  Home,
  Menu,
  Moon,
  PackagePlus,
  RefreshCw,
  Settings,
  Sun,
  Wrench,
} from '@lucide/vue'
import AppBadge from '@/components/ui/AppBadge.vue'
import AppButton from '@/components/ui/AppButton.vue'
import AppCard from '@/components/ui/AppCard.vue'
import RuntimeIcon from '@/components/RuntimeIcon.vue'
import type { ScanReport, ToolInstallation } from '@/types/environment'

type Page = 'home' | 'installed' | 'install' | 'settings'

const page = ref<Page>('home')
const collapsed = ref(false)
const scanning = ref(false)
const scanError = ref('')
const report = ref<ScanReport | null>(null)
const dark = ref(window.matchMedia?.('(prefers-color-scheme: dark)').matches ?? false)

const nav = [
  { id: 'home' as const, label: '首页', icon: Home },
  { id: 'installed' as const, label: '已安装环境', icon: Boxes },
  { id: 'install' as const, label: '安装新环境', icon: PackagePlus },
  { id: 'settings' as const, label: '设置', icon: Settings },
]

const familyOrder = ['Python', 'Node.js', 'Java', 'PHP', 'Git', 'C/C++', 'CMake', 'Go', 'Rust', '.NET']

const grouped = computed(() => {
  const groups = new Map<string, ToolInstallation[]>()
  for (const item of report.value?.installations ?? []) {
    const list = groups.get(item.family) ?? []
    list.push(item)
    groups.set(item.family, list)
  }
  return familyOrder
    .filter((name) => groups.has(name))
    .map((name) => ({ family: name, items: groups.get(name) ?? [] }))
})

const primaryGroups = computed(() => grouped.value.slice(0, 6))
const issueCount = computed(() => report.value?.issues.filter((issue) => issue.level !== 'info').length ?? 0)

const catalog = [
  { family: 'Python', description: 'Python.org 官方发行版，多版本并存与项目级切换。', status: 'v0.2' },
  { family: 'Node.js', description: 'Node.js 官方 LTS / Current，多版本管理。', status: 'v0.2' },
  { family: 'Java', description: 'Temurin / Microsoft OpenJDK / Oracle 等发行版。', status: 'v0.2' },
  { family: 'PHP', description: 'Windows PHP 官方构建，多版本并存。', status: 'v0.2' },
  { family: 'Git', description: 'Git for Windows 检测、安装与升级。', status: 'v0.2' },
  { family: 'C/C++', description: 'MSVC、LLVM/Clang、MinGW-w64 Toolchain 管理。', status: '后续' },
]

function familyIssues(family: string) {
  return report.value?.issues.filter((issue) => issue.family === family && issue.level !== 'info') ?? []
}

function preferredItem(items: ToolInstallation[]) {
  return items.find((item) => {
    const executable = item.executable.toLowerCase()
    const version = item.version.toLowerCase()
    return !executable.includes('\\microsoft\\windowsapps\\') && !version.includes('not found')
  }) ?? items[0]
}

async function scan() {
  scanning.value = true
  scanError.value = ''
  try {
    report.value = await invoke<ScanReport>('scan_environment')
  } catch (error) {
    scanError.value = String(error)
  } finally {
    scanning.value = false
  }
}

function setDark(value: boolean) {
  dark.value = value
  document.documentElement.classList.toggle('dark', value)
}

onMounted(() => {
  setDark(dark.value)
  void scan()
})
</script>

<template>
  <div class="h-screen min-h-[620px] bg-background text-foreground">
    <div class="flex h-full min-w-0 overflow-hidden">
      <aside
        class="flex shrink-0 flex-col border-r border-border bg-sidebar transition-[width] duration-200"
        :class="collapsed ? 'w-[68px]' : 'w-[228px]'"
      >
        <div class="flex h-16 items-center gap-2 border-b border-border px-3">
          <AppButton variant="ghost" size="icon" aria-label="展开或收起侧边栏" @click="collapsed = !collapsed">
            <Menu class="h-5 w-5" />
          </AppButton>
          <div v-if="!collapsed" class="min-w-0">
            <div class="truncate text-sm font-semibold">九流</div>
            <div class="truncate text-[11px] text-muted-foreground">构建环境安装与整理</div>
          </div>
        </div>

        <nav class="flex-1 space-y-1 p-2">
          <button
            v-for="item in nav"
            :key="item.id"
            type="button"
            class="flex h-10 w-full items-center rounded-md text-sm transition-colors"
            :class="[
              page === item.id ? 'bg-accent font-medium text-accent-foreground' : 'text-muted-foreground hover:bg-accent/60 hover:text-foreground',
              collapsed ? 'justify-center px-0' : 'gap-3 px-3',
            ]"
            :title="collapsed ? item.label : undefined"
            @click="page = item.id"
          >
            <component :is="item.icon" class="h-[18px] w-[18px] shrink-0" />
            <span v-if="!collapsed">{{ item.label }}</span>
          </button>
        </nav>

        <div class="border-t border-border p-2">
          <div v-if="!collapsed" class="px-3 py-2 text-[11px] text-muted-foreground">v0.1.8 · 只读扫描版</div>
        </div>
      </aside>

      <main class="min-w-0 flex-1 overflow-y-auto">
        <header class="sticky top-0 z-10 flex h-16 items-center justify-between border-b border-border bg-background/95 px-6 backdrop-blur">
          <div>
            <h1 class="text-base font-semibold">
              {{ nav.find((item) => item.id === page)?.label }}
            </h1>
            <p v-if="page === 'home'" class="text-xs text-muted-foreground">查看这台 Windows 的开发环境状态</p>
          </div>
          <AppButton v-if="page === 'home' || page === 'installed'" variant="outline" size="sm" :disabled="scanning" @click="scan">
            <RefreshCw class="h-3.5 w-3.5" :class="scanning ? 'animate-spin' : ''" />
            {{ scanning ? '正在扫描' : '重新扫描' }}
          </AppButton>
        </header>

        <div class="mx-auto max-w-[1180px] p-6">
          <div v-if="scanError" class="mb-5 rounded-lg border border-red-500/20 bg-red-500/10 p-4 text-sm text-red-600 dark:text-red-400">
            扫描失败：{{ scanError }}
          </div>

          <template v-if="page === 'home'">
            <div class="grid gap-4 lg:grid-cols-[1.35fr_.65fr]">
              <AppCard class="p-5">
                <div class="flex items-start justify-between gap-4">
                  <div>
                    <p class="text-sm font-medium">环境健康度</p>
                    <p class="mt-1 text-xs text-muted-foreground">根据 PATH、多版本和环境变量冲突计算</p>
                  </div>
                  <AppBadge :variant="(report?.healthScore ?? 0) >= 80 ? 'success' : (report?.healthScore ?? 0) >= 60 ? 'warning' : 'danger'">
                    {{ scanning && !report ? '扫描中' : `${report?.healthScore ?? '--'} / 100` }}
                  </AppBadge>
                </div>
                <div class="mt-6 flex items-end gap-4">
                  <div class="text-5xl font-semibold tracking-tight">{{ report?.healthScore ?? '--' }}</div>
                  <div class="pb-1 text-sm text-muted-foreground">发现 {{ issueCount }} 个需要关注的问题</div>
                </div>
                <div class="mt-5 h-2 overflow-hidden rounded-full bg-muted">
                  <div class="h-full rounded-full bg-foreground transition-all" :style="{ width: `${report?.healthScore ?? 0}%` }"></div>
                </div>
              </AppCard>

              <AppCard class="p-5">
                <p class="text-sm font-medium">扫描信息</p>
                <div class="mt-4 space-y-3 text-sm">
                  <div class="flex justify-between gap-4"><span class="text-muted-foreground">设备</span><span class="truncate">{{ report?.hostname ?? '—' }}</span></div>
                  <div class="flex justify-between gap-4"><span class="text-muted-foreground">用户</span><span class="truncate">{{ report?.username ?? '—' }}</span></div>
                  <div class="flex justify-between gap-4"><span class="text-muted-foreground">已发现环境</span><span>{{ report?.installations.length ?? 0 }}</span></div>
                  <div class="flex justify-between gap-4"><span class="text-muted-foreground">PATH 项</span><span>{{ report?.pathEntries.length ?? 0 }}</span></div>
                </div>
              </AppCard>
            </div>

            <div class="mt-7 flex items-center justify-between">
              <div>
                <h2 class="text-sm font-semibold">环境概览</h2>
                <p class="mt-1 text-xs text-muted-foreground">从当前 PATH 中识别到的主要 Runtime 与 Toolchain</p>
              </div>
              <button type="button" class="flex items-center gap-1 text-xs text-muted-foreground hover:text-foreground" @click="page = 'installed'">
                查看全部 <ChevronRight class="h-3.5 w-3.5" />
              </button>
            </div>

            <div v-if="scanning && !report" class="mt-4 grid gap-3 md:grid-cols-2 xl:grid-cols-3">
              <div v-for="i in 6" :key="i" class="h-32 animate-pulse rounded-xl border border-border bg-muted/40"></div>
            </div>
            <div v-else-if="primaryGroups.length" class="mt-4 grid gap-3 md:grid-cols-2 xl:grid-cols-3">
              <AppCard v-for="group in primaryGroups" :key="group.family" class="p-4">
                <div class="flex items-start gap-3">
                  <RuntimeIcon :family="group.family" />
                  <div class="min-w-0 flex-1">
                    <div class="flex items-center justify-between gap-2">
                      <span class="font-medium">{{ group.family }}</span>
                      <AppBadge :variant="familyIssues(group.family).length ? 'warning' : 'success'">
                        {{ familyIssues(group.family).length ? '需检查' : '正常' }}
                      </AppBadge>
                    </div>
                    <p class="mt-1 truncate text-xs text-muted-foreground">{{ preferredItem(group.items)?.version || '版本未知' }}</p>
                    <p class="mt-4 text-xs text-muted-foreground">发现 {{ group.items.length }} 个可执行入口</p>
                  </div>
                </div>
              </AppCard>
            </div>
            <AppCard v-else-if="report" class="mt-4 p-8 text-center text-sm text-muted-foreground">
              当前 PATH 中没有识别到受支持的开发环境。
            </AppCard>

            <div class="mt-7">
              <h2 class="text-sm font-semibold">需要关注</h2>
              <div class="mt-3 space-y-2">
                <div v-for="issue in report?.issues.filter((item) => item.level !== 'info').slice(0, 5)" :key="issue.title + issue.description" class="flex gap-3 rounded-lg border border-border p-3">
                  <CircleAlert class="mt-0.5 h-4 w-4 shrink-0 text-amber-500" />
                  <div class="min-w-0">
                    <p class="text-sm font-medium">{{ issue.title }}</p>
                    <p class="mt-1 text-xs leading-5 text-muted-foreground">{{ issue.description }}</p>
                  </div>
                </div>
                <div v-if="report && issueCount === 0" class="flex gap-3 rounded-lg border border-border p-4">
                  <CheckCircle2 class="h-4 w-4 text-emerald-500" />
                  <span class="text-sm">暂未发现明显环境冲突。</span>
                </div>
              </div>
            </div>
          </template>

          <template v-else-if="page === 'installed'">
            <div class="mb-5">
              <h2 class="text-lg font-semibold">已安装环境</h2>
              <p class="mt-1 text-sm text-muted-foreground">v0.1 只读取系统，不修改或卸载任何环境。</p>
            </div>

            <div class="space-y-3">
              <AppCard v-for="group in grouped" :key="group.family" class="overflow-hidden">
                <div class="flex items-center gap-3 border-b border-border p-4">
                  <RuntimeIcon :family="group.family" />
                  <div class="flex-1">
                    <div class="flex items-center gap-2">
                      <span class="font-medium">{{ group.family }}</span>
                      <AppBadge variant="secondary">{{ group.items.length }}</AppBadge>
                    </div>
                    <p class="mt-0.5 text-xs text-muted-foreground">{{ familyIssues(group.family).length ? `${familyIssues(group.family).length} 个问题` : '未发现明显冲突' }}</p>
                  </div>
                </div>
                <div class="divide-y divide-border">
                  <div v-for="item in group.items" :key="item.executable" class="grid gap-2 p-4 text-sm lg:grid-cols-[160px_1fr_90px]">
                    <div class="font-medium">{{ item.version || '版本未知' }}</div>
                    <div class="min-w-0 truncate font-mono text-xs text-muted-foreground" :title="item.executable">{{ item.executable }}</div>
                    <div class="text-right text-xs text-muted-foreground">{{ item.source }}</div>
                  </div>
                </div>
              </AppCard>
            </div>
          </template>

          <template v-else-if="page === 'install'">
            <div class="mb-5 flex items-end justify-between gap-4">
              <div>
                <h2 class="text-lg font-semibold">安装新环境</h2>
                <p class="mt-1 text-sm text-muted-foreground">Provider 与界面已预留；真正下载安装将在 v0.2 接入官方源与回滚机制。</p>
              </div>
              <AppBadge variant="outline">Preview</AppBadge>
            </div>

            <div class="grid gap-3 md:grid-cols-2 xl:grid-cols-3">
              <AppCard v-for="item in catalog" :key="item.family" class="flex min-h-48 flex-col p-5">
                <div class="flex items-center justify-between">
                  <RuntimeIcon :family="item.family" />
                  <AppBadge variant="secondary">{{ item.status }}</AppBadge>
                </div>
                <h3 class="mt-4 font-medium">{{ item.family }}</h3>
                <p class="mt-2 flex-1 text-xs leading-5 text-muted-foreground">{{ item.description }}</p>
                <AppButton class="mt-4 w-full" variant="outline" disabled>
                  <Download class="h-4 w-4" />
                  v0.2 开放安装
                </AppButton>
              </AppCard>
            </div>
          </template>

          <template v-else>
            <div class="mb-5">
              <h2 class="text-lg font-semibold">设置</h2>
              <p class="mt-1 text-sm text-muted-foreground">当前版本只保存界面状态，不写入系统配置。</p>
            </div>

            <div class="grid gap-4 lg:grid-cols-2">
              <AppCard class="p-5">
                <div class="flex items-start gap-3">
                  <FolderCog class="mt-0.5 h-5 w-5 text-muted-foreground" />
                  <div class="flex-1">
                    <p class="font-medium">环境安装目录</p>
                    <p class="mt-1 text-xs leading-5 text-muted-foreground">v0.2 默认计划使用 %LOCALAPPDATA%\\JiuliuDevEnv，也允许改到 D 盘。</p>
                  </div>
                </div>
                <div class="mt-4 rounded-md border border-border bg-muted/40 px-3 py-2 font-mono text-xs text-muted-foreground">%LOCALAPPDATA%\\JiuliuDevEnv</div>
              </AppCard>

              <AppCard class="p-5">
                <div class="flex items-start gap-3">
                  <Wrench class="mt-0.5 h-5 w-5 text-muted-foreground" />
                  <div class="flex-1">
                    <p class="font-medium">安全策略</p>
                    <p class="mt-1 text-xs leading-5 text-muted-foreground">所有修改功能必须先展示变更清单并创建可回滚记录。</p>
                  </div>
                </div>
                <AppBadge class="mt-4" variant="success">v0.1 完全只读</AppBadge>
              </AppCard>

              <AppCard class="p-5 lg:col-span-2">
                <p class="font-medium">外观</p>
                <p class="mt-1 text-xs text-muted-foreground">切换浅色或深色界面。</p>
                <div class="mt-4 flex gap-2">
                  <AppButton :variant="!dark ? 'default' : 'outline'" size="sm" @click="setDark(false)"><Sun class="h-4 w-4" />浅色</AppButton>
                  <AppButton :variant="dark ? 'default' : 'outline'" size="sm" @click="setDark(true)"><Moon class="h-4 w-4" />深色</AppButton>
                </div>
              </AppCard>
            </div>
          </template>
        </div>
      </main>
    </div>
  </div>
</template>
