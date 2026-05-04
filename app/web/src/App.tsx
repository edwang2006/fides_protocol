import { AlertCircle, ShieldCheck } from 'lucide-react'
import { useEffect, useState } from 'react'

type Operation = {
  operation_id: string
  tool_name: string
  timestamp: number
  success: boolean
  blocked?: boolean
  reason?: string
}

type Stats = {
  total: number
  blocked: number
  success: number
  last_updated: number | null
}

const emptyStats: Stats = {
  total: 0,
  blocked: 0,
  success: 0,
  last_updated: null,
}

function formatDate(timestamp: number | null) {
  if (!timestamp) {
    return 'No activity'
  }

  return new Date(timestamp).toLocaleString([], {
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
  })
}

function formatRate(success: number, total: number) {
  if (total === 0) {
    return '0%'
  }

  return `${Math.round((success / total) * 100)}%`
}

function getStatus(operation: Operation) {
  if (operation.blocked) {
    return 'Blocked / 已拦截'
  }

  if (operation.success) {
    return 'Passed / 通过'
  }

  return 'Error / 错误'
}

function App() {
  const [operations, setOperations] = useState<Operation[]>([])
  const [stats, setStats] = useState<Stats>(emptyStats)
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    let cancelled = false

    const refresh = async () => {
      try {
        const [operationsResponse, statsResponse] = await Promise.all([
          fetch('http://localhost:3001/api/operations'),
          fetch('http://localhost:3001/api/stats'),
        ])

        if (!operationsResponse.ok || !statsResponse.ok) {
          throw new Error('Failed to load dashboard data')
        }

        const [operationsData, statsData] = await Promise.all([
          operationsResponse.json() as Promise<Operation[]>,
          statsResponse.json() as Promise<Stats>,
        ])

        if (cancelled) {
          return
        }

        setOperations(operationsData)
        setStats(statsData)
        setError(null)
      } catch (requestError) {
        if (cancelled) {
          return
        }

        setError(requestError instanceof Error ? requestError.message : 'Unknown error')
      } finally {
        if (!cancelled) {
          setLoading(false)
        }
      }
    }

    void refresh()
    const intervalId = window.setInterval(() => {
      void refresh()
    }, 5000)

    return () => {
      cancelled = true
      window.clearInterval(intervalId)
    }
  }, [])

  const violationDetected = stats.blocked > 0
  const statCards = [
    {
      label: 'Total Operations / 总操作数',
      value: String(stats.total),
      emphasize: false,
    },
    {
      label: 'Blocked / 已拦截',
      value: String(stats.blocked),
      emphasize: stats.blocked > 0,
    },
    {
      label: 'Success Rate / 成功率',
      value: formatRate(stats.success, stats.total),
      emphasize: false,
    },
    {
      label: 'Last Activity / 最后活动',
      value: formatDate(stats.last_updated),
      emphasize: false,
    },
  ]

  return (
    <main className="min-h-screen bg-white text-neutral-950">
      <div className="mx-auto flex min-h-screen w-full max-w-7xl flex-col px-6 py-10 sm:px-10 lg:px-16">
        <header className="flex flex-col gap-6 border-b border-neutral-300 pb-8 sm:flex-row sm:items-start sm:justify-between">
          <div className="space-y-2">
            <div className="text-3xl font-semibold tracking-tight">Fides</div>
            <p className="text-sm tracking-[0.18em] text-neutral-600 uppercase">
              Agent Trust Layer / Agent 信任层
            </p>
          </div>

          <div
            className={[
              'inline-flex items-center gap-2 self-start rounded-full border px-4 py-2 text-sm',
              violationDetected
                ? 'border-black bg-black text-white'
                : 'border-black bg-white text-black',
            ].join(' ')}
          >
            {violationDetected ? <AlertCircle className="h-4 w-4" /> : <ShieldCheck className="h-4 w-4" />}
            <span>
              {violationDetected
                ? 'Violation Detected · 检测到违规'
                : 'Protected · 保护中'}
            </span>
          </div>
        </header>

        <section className="grid gap-px border-y border-neutral-300 py-8 sm:grid-cols-2 xl:grid-cols-4">
          {statCards.map(({ label, value, emphasize }) => (
            <article key={label} className="border border-neutral-300 p-5 sm:-ml-px sm:first:ml-0">
              <div className="mb-6 text-xs uppercase tracking-[0.16em] text-neutral-500">{label}</div>
              <div className={emphasize ? 'text-3xl font-bold tracking-tight' : 'text-3xl tracking-tight'}>
                {value}
              </div>
            </article>
          ))}
        </section>

        <section className="flex-1 py-8">
          <div className="mb-5 flex items-center justify-between gap-4">
            <h1 className="text-lg font-semibold tracking-tight">Operations / 操作记录</h1>
            <div className="text-xs uppercase tracking-[0.16em] text-neutral-500">
              Refreshes every 5 seconds
            </div>
          </div>

          {error ? (
            <div className="border-y border-neutral-300 py-6 text-sm">
              Unable to load data. {error}
            </div>
          ) : loading ? (
            <div className="border-y border-neutral-300 py-6 text-sm">Loading operations…</div>
          ) : (
            <div className="overflow-x-auto border-y border-neutral-300">
              <table className="min-w-full border-collapse text-left">
                <thead>
                  <tr className="border-b border-neutral-300 text-xs uppercase tracking-[0.16em] text-neutral-500">
                    <th className="px-0 py-3 pr-6 font-medium">Time / 时间</th>
                    <th className="px-0 py-3 pr-6 font-medium">Tool / 工具</th>
                    <th className="px-0 py-3 pr-6 font-medium">Status / 状态</th>
                    <th className="px-0 py-3 font-medium">Reason / 原因</th>
                  </tr>
                </thead>
                <tbody>
                  {operations.length === 0 ? (
                    <tr>
                      <td colSpan={4} className="px-0 py-8 text-sm text-neutral-500">
                        No operations recorded yet.
                      </td>
                    </tr>
                  ) : (
                    operations.map((operation) => (
                      <tr
                        key={operation.operation_id}
                        className="border-b border-neutral-200 last:border-b-0"
                      >
                        <td className="px-0 py-4 pr-6 text-sm whitespace-nowrap">
                          {formatDate(operation.timestamp)}
                        </td>
                        <td className={operation.blocked ? 'px-0 py-4 pr-6 text-sm font-semibold' : 'px-0 py-4 pr-6 text-sm'}>
                          {operation.tool_name}
                        </td>
                        <td className={operation.blocked ? 'px-0 py-4 pr-6 text-sm font-semibold' : 'px-0 py-4 pr-6 text-sm'}>
                          {getStatus(operation)}
                        </td>
                        <td className={operation.blocked ? 'px-0 py-4 text-sm font-semibold' : 'px-0 py-4 text-sm text-neutral-600'}>
                          {operation.reason ?? '—'}
                        </td>
                      </tr>
                    ))
                  )}
                </tbody>
              </table>
            </div>
          )}
        </section>
      </div>
    </main>
  )
}

export default App
