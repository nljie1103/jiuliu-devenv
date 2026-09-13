export type CategoryId = 'runtime' | 'toolchain' | 'ide' | 'ai' | 'devtools' | 'sdk'

export interface ToolInstallation {
  tool: string
  family: string
  category: CategoryId | string
  entryType: string
  executable: string
  version: string
  source: string
  active: boolean
  note?: string | null
}

export interface EnvironmentIssue {
  level: 'info' | 'warning' | 'error'
  title: string
  description: string
  family?: string | null
  penalty: number
}

export interface EnvironmentVariable {
  name: string
  value: string
}

export interface StoragePathInfo {
  id: string
  label: string
  path: string
  purpose: string
  owner: string
  lifecycle: string
  exists: boolean
  planned: boolean
}

export interface ScanReport {
  generatedAt: string
  hostname: string
  username: string
  os: string
  healthScore: number
  installations: ToolInstallation[]
  issues: EnvironmentIssue[]
  environmentVariables: EnvironmentVariable[]
  pathEntries: string[]
  storagePaths: StoragePathInfo[]
}
