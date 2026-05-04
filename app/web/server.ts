import cors from 'cors'
import express from 'express'
import { access, readFile } from 'node:fs/promises'
import { homedir } from 'node:os'
import { join } from 'node:path'

type Operation = {
  operation_id: string
  tool_name: string
  timestamp: number
  success: boolean
  blocked?: boolean
  reason?: string
}

const app = express()
const port = 3001
const operationsLogPath = join(homedir(), '.fides', 'logs', 'operations.jsonl')

async function readOperations(): Promise<Operation[]> {
  try {
    await access(operationsLogPath)
  } catch {
    return []
  }

  const rawLog = await readFile(operationsLogPath, 'utf8')

  return rawLog
    .split('\n')
    .map((line) => line.trim())
    .filter(Boolean)
    .map((line) => JSON.parse(line) as Operation)
    .sort((left, right) => right.timestamp - left.timestamp)
}

app.use(cors())

app.get('/api/operations', async (_request, response) => {
  const operations = await readOperations()
  response.json(operations)
})

app.get('/api/stats', async (_request, response) => {
  const operations = await readOperations()
  const total = operations.length
  const blocked = operations.filter((operation) => operation.blocked).length
  const success = operations.filter((operation) => operation.success).length
  const lastUpdated = operations[0]?.timestamp ?? null

  response.json({
    total,
    blocked,
    success,
    last_updated: lastUpdated,
  })
})

app.listen(port, () => {
  console.log(`Fides web API listening on http://localhost:${port}`)
})
