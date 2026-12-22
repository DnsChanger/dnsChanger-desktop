import { useEffect, useState } from 'react'
import { toast } from 'react-hot-toast'
import ReactGA from 'react-ga4'
import { TbClock, TbX } from 'react-icons/tb'

import { useI18nContext } from '../../../i18n/i18n-react'
import { cn } from '../../utils/cn'
import {
	dateValue,
	formatCountdown,
	pendingShutdown,
	targetDate,
	timeValue,
} from '../../utils/shutdown'

const PRESETS = [15, 30, 60, 120, 180]
const DEFAULT_PRESET = 30

/** The system cannot be asked what is scheduled, so the app remembers its own. */
const STORAGE_KEY = 'shutdown_at'

export function ShutdownTool() {
	const { LL } = useI18nContext()
	const [now, setNow] = useState(() => new Date())
	const [date, setDate] = useState(() => dateValue(after(DEFAULT_PRESET)))
	const [time, setTime] = useState(() => timeValue(after(DEFAULT_PRESET)))
	const [preset, setPreset] = useState<number | null>(DEFAULT_PRESET)
	const [busy, setBusy] = useState(false)

	const [pending, setPending] = useState(() =>
		pendingShutdown(localStorage.getItem(STORAGE_KEY), new Date())
	)

	useEffect(() => {
		const timer = setInterval(() => setNow(new Date()), 1000)

		return () => clearInterval(timer)
	}, [])

	const target = targetDate(date, time)
	const isFuture = !!target && target > now
	const running = pending && pending > now ? pending : null

	function applyPreset(minutes: number) {
		setDate(dateValue(after(minutes)))
		setTime(timeValue(after(minutes)))
		setPreset(minutes)
		ReactGA.event({
			category: 'ShutdownTool',
			action: 'QUICK_PRESET',
			label: `${minutes}m`,
		})
	}

	function duration(ms: number) {
		const total = Math.max(1, Math.ceil(ms / 60_000))
		const hours = Math.floor(total / 60)
		const minutes = total % 60

		return [
			hours > 0 && LL.toolbox.hours({ count: hours }),
			minutes > 0 && LL.toolbox.minutes({ count: minutes }),
		]
			.filter(Boolean)
			.join(' ')
	}

	async function schedule() {
		if (!target || target <= new Date()) {
			toast.error(LL.toolbox.pickFuture())

			return
		}

		setBusy(true)

		try {
			const delay = target.getTime() - Date.now()

			await window.ipc.scheduleShutdown({
				delay,
				scheduledTime: target,
				description: `Shutdown at ${target.toLocaleString()}`,
			})

			localStorage.setItem(STORAGE_KEY, target.toISOString())
			setPending(target)
			ReactGA.event({
				category: 'ShutdownTool',
				action: 'SCHEDULE_SHUTDOWN',
				value: Math.floor(delay / 1000),
			})
		} catch (error) {
			toast.error(LL.toolbox.scheduleFailed())
			console.error(error)
		} finally {
			setBusy(false)
		}
	}

	async function cancel() {
		setBusy(true)

		try {
			const result = await window.ipc.clearAllShutdowns()

			if (result?.success === false) throw new Error(result.message)

			localStorage.removeItem(STORAGE_KEY)
			setPending(null)
			ReactGA.event({ category: 'ShutdownTool', action: 'CLEAR_SHUTDOWNS' })
			toast.success(LL.toolbox.cancelled())
		} catch (error) {
			toast.error(LL.toolbox.scheduleFailed())
			console.error(error)
		} finally {
			setBusy(false)
		}
	}

	if (running) {
		return (
			<div className="flex min-h-0 flex-1 flex-col gap-2">
				<div className="card-surface flex flex-1 flex-col items-center justify-center gap-1 p-4 text-center">
					<p className="text-xs text-muted">
						{LL.toolbox.offAt({ time: timeValue(running) })}
					</p>
					<p className="text-4xl font-bold tabular-nums" dir="ltr">
						{formatCountdown(running.getTime() - now.getTime())}
					</p>
					<p className="text-xs text-muted">{LL.toolbox.saveWork()}</p>
				</div>

				<button
					type="button"
					onClick={cancel}
					disabled={busy}
					className="card-surface flex h-10 shrink-0 items-center justify-center gap-1.5 text-[13px] font-semibold text-error disabled:opacity-60"
				>
					<TbX size={16} />
					{LL.toolbox.cancelShutdown()}
				</button>
			</div>
		)
	}

	return (
		<div className="flex min-h-0 flex-1 flex-col gap-2">
			<div className="card-surface flex shrink-0 flex-col gap-2 p-3">
				<p className="text-xs text-muted">{LL.toolbox.turnOffIn()}</p>

				<div className="grid grid-cols-5 gap-1.5">
					{PRESETS.map((minutes) => (
						<button
							key={minutes}
							type="button"
							aria-pressed={preset === minutes}
							onClick={() => applyPreset(minutes)}
							className={cn(
								'h-9 rounded-[10px] text-[13px] font-medium transition-colors',
								preset === minutes
									? 'bg-primary/12 text-primary-text'
									: 'bg-well hover:bg-base-200'
							)}
						>
							{minutes < 60
								? LL.toolbox.minutes({ count: minutes })
								: LL.toolbox.hours({ count: minutes / 60 })}
						</button>
					))}
				</div>

				<div className="grid grid-cols-2 gap-1.5">
					<input
						type="date"
						aria-label={LL.toolbox.date()}
						value={date}
						min={dateValue(now)}
						onChange={(e) => {
							setDate(e.target.value)
							setPreset(null)
						}}
						className="input field w-full text-[13px] outline-none! focus:border-primary"
					/>
					<input
						type="time"
						aria-label={LL.toolbox.time()}
						value={time}
						onChange={(e) => {
							setTime(e.target.value)
							setPreset(null)
						}}
						className="input field w-full text-[13px] outline-none! focus:border-primary"
					/>
				</div>
			</div>

			<div className="card-surface flex min-h-28 flex-1 flex-col items-center justify-center gap-1 p-3 text-center">
				{target && isFuture ? (
					<>
						<p className="text-xs text-muted">
							{date === dateValue(now)
								? LL.toolbox.offToday()
								: LL.toolbox.offOn({ date })}
						</p>
						<p className="text-4xl font-bold tabular-nums" dir="ltr">
							{time}
						</p>
						<p className="text-xs text-muted">
							{LL.toolbox.inDuration({
								time: duration(target.getTime() - now.getTime()),
							})}
						</p>
					</>
				) : (
					<p className="text-xs text-error">{LL.toolbox.pickFuture()}</p>
				)}
			</div>

			<button
				type="button"
				onClick={schedule}
				disabled={busy || !isFuture}
				className="flex h-10 shrink-0 items-center justify-center gap-1.5 rounded-xl bg-primary text-[13px] font-semibold text-primary-content disabled:opacity-60"
			>
				<TbClock size={16} />
				{LL.toolbox.schedule()}
			</button>

			{/* A timer set before, by the old app or before a reinstall, is not remembered. */}
			<button
				type="button"
				onClick={cancel}
				disabled={busy}
				className="shrink-0 self-center text-xs text-muted hover:text-base-content"
			>
				{LL.toolbox.cancelEarlier()}
			</button>
		</div>
	)
}

function after(minutes: number): Date {
	return new Date(Date.now() + minutes * 60_000)
}
