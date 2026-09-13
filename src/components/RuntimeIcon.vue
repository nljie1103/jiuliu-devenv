<script setup lang="ts">
import { computed } from 'vue'

const props = defineProps<{ family: string }>()
const label = computed(() => {
  const map: Record<string, string> = {
    Python: 'Py',
    'Node.js': 'JS',
    Java: 'Jv',
    PHP: 'PHP',
    Git: 'Git',
    'GitHub CLI': 'GH',
    'C/C++': 'C+',
    MSVC: 'VC',
    'Windows SDK': 'SDK',
    MSBuild: 'MB',
    'LLVM/Clang': 'Cl',
    MinGW: 'GW',
    GCC: 'GCC',
    Nmap: 'Nm',
    CMake: 'CM',
    Ninja: 'Nj',
    Maven: 'Mv',
    Gradle: 'Gr',
    Go: 'Go',
    Rust: 'Rs',
    '.NET': '.N',
    Ruby: 'Rb',
    Deno: 'Dn',
    Bun: 'Bun',
    'VS Code': 'VS',
    'VS Code Insiders': 'VS',
    Cursor: 'Cu',
    'Visual Studio': 'VS',
    JetBrains: 'JB',
    Zed: 'Zed',
    'Android Studio': 'AS',
    'IntelliJ IDEA': 'IJ',
    PyCharm: 'Py',
    CLion: 'CL',
    WebStorm: 'WS',
    Rider: 'Rd',
    GoLand: 'Go',
    PhpStorm: 'PS',
    DataGrip: 'DG',
    'Sublime Text': 'Su',
    'Notepad++': 'N+',
    '010 Editor': '010',
    Codex: 'Cx',
    'Claude Code': 'CC',
    Claude: 'Cl',
    ChatGPT: 'GPT',
    WorkBuddy: 'WB',
    'Gemini CLI': 'Gm',
    Gemini: 'Gm',
    Aider: 'Ai',
    OpenCode: 'OC',
    SSH: 'SSH',
    PowerShell: 'PS',
    WSL: 'WSL',
    Docker: 'Dk',
    Podman: 'Pd',
    'Android SDK': 'An',
    ADB: 'ADB',
    CUDA: 'Cu',
    cuDNN: 'NN',
    MySQL: 'SQL',
    PostgreSQL: 'Pg',
    Redis: 'Rd',
    'AWS CLI': 'AWS',
    'Azure CLI': 'Az',
    'Google Cloud CLI': 'GC',
  }
  return map[props.family] ?? props.family.slice(0, 3)
})
</script>

<template>
  <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-lg border border-border bg-muted text-[11px] font-semibold text-foreground">
    {{ label }}
  </div>
</template>
