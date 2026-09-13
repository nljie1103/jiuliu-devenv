export interface ToolInstallation {
  tool: string
  family: string
  executable: string
  version: string
  source: string
}

export interface EnvironmentIssue {
  level: 'info' | 'warning' | 'error'
  title: string
  description: string
  family?: string | null
}

export interface EnvironmentVariable {
  name: string
  value: string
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
}
