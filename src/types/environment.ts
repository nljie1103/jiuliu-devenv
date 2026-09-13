export type CategoryId = 'runtime' | 'toolchain' | 'ide' | 'ai' | 'devtools' | 'sdk'

export interface ManagementCapabilities {
  ownership: 'managed' | 'external' | 'system' | 'unknown'
  installRoot: string
  uninstallStrategy: 'managed' | 'msi' | 'quiet-uninstall' | 'uninstall-string' | 'appx' | 'portable' | 'none'
  uninstallCommand?: string | null
  quietUninstallCommand?: string | null
  uninstallKey?: string | null
  packageFullName?: string | null
  canAddUserPath: boolean
  canRemoveUserPath: boolean
  canAddSystemPath: boolean
  canRemoveSystemPath: boolean
  canMigrate: boolean
  canReinstall: boolean
  canUninstall: boolean
  canCleanUninstall: boolean
  migrateMode: 'move' | 'reinstall' | 'none'
  note?: string | null
}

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
  scanDurationMs: number
  hostname: string
  username: string
  os: string
  healthScore: number
  installations: ToolInstallation[]
  issues: EnvironmentIssue[]
  environmentVariables: EnvironmentVariable[]
  pathEntries: string[]
  userPathEntries: string[]
  systemPathEntries: string[]
  storagePaths: StoragePathInfo[]
}

export type ManagementAction =
  | 'add-user-path'
  | 'remove-user-path'
  | 'add-system-path'
  | 'remove-system-path'
  | 'migrate'
  | 'reinstall'
  | 'uninstall'
  | 'clean-uninstall'

export interface ManagementRequest {
  action: ManagementAction
  installation: ToolInstallation
  targetPath?: string | null
  interactiveFallback?: boolean
}

export interface ManagementStep {
  title: string
  detail: string
  risk: 'safe' | 'warning' | 'danger'
}

export interface ManagementPlan {
  supported: boolean
  requiresAdmin: boolean
  requiresConfirmation: boolean
  title: string
  summary: string
  steps: ManagementStep[]
  warnings: string[]
}

export interface OperationResult {
  success: boolean
  message: string
  details: string[]
  transactionPath?: string | null
  needsRescan: boolean
}
