import { useEffect, useState } from 'react'
import { toast } from 'react-hot-toast'
import ReactGA from 'react-ga4'
import { TbClock, TbInfoCircle, TbX } from 'react-icons/tb'

import { useI18nContext } from '../../../i18n/i18n-react'
import { Button } from '../../component/button/button'

export function ShutdownTool() {
	const { LL } = useI18nContext()
	const [scheduledTime, setScheduledTime] = useState('')
	const [scheduledDate, setScheduledDate] = useState('')
	const [loading, setLoading] = useState(false)
	const [clearingAll, setClearingAll] = useState(false)

	useEffect(() => {
		const now = new Date()
		const currentDate = now.toISOString().split('T')[0]
		const currentTime = now.toTimeString().slice(0, 5)
		setScheduledDate(currentDate)
		setScheduledTime(currentTime)
	}, [])

	const applyQuickPreset = (minutes: number) => {
		const target = new Date(Date.now() + minutes * 60 * 1000)
		setScheduledDate(target.toISOString().split('T')[0])
		setScheduledTime(target.toTimeString().slice(0, 5))
		ReactGA.event({
			category: 'ShutdownTool',
			action: 'QUICK_PRESET',
			label: `${minutes}m`,
		})
	}

	const handleScheduleShutdown = async () => {
		if (!scheduledDate || !scheduledTime) {
			toast.error('Please select date and time')
			return
		}

		const scheduleDateTime = new Date(`${scheduledDate}T${scheduledTime}`)
		const now = new Date()

		if (scheduleDateTime <= now) {
			toast.error('Please select a future time')
			return
		}

		setLoading(true)
		try {
			const delay = scheduleDateTime.getTime() - now.getTime()
			await window.ipc.scheduleShutdown({
				delay,
				scheduledTime: scheduleDateTime,
				description: `Shutdown at ${scheduleDateTime.toLocaleString()}`,
			})

			ReactGA.event({
				category: 'ShutdownTool',
				action: 'SCHEDULE_SHUTDOWN',
				value: Math.floor(delay / 1000),
			})

			toast.success('Shutdown scheduled successfully!')
		} catch (error) {
			toast.error('Failed to schedule shutdown')
			console.error(error)
		} finally {
			setLoading(false)
		}
	}

	const handleClearAllShutdowns = async () => {
		setClearingAll(true)
		try {
			await window.ipc.clearAllShutdowns()
			ReactGA.event({
				category: 'ShutdownTool',
				action: 'CLEAR_SHUTDOWNS',
			})
			toast.success('All scheduled shutdowns cleared')
		} catch (error) {
			toast.error('Failed to clear all shutdowns')
			console.error(error)
		} finally {
			setClearingAll(false)
		}
	}

	return (
		<div className="card-surface flex flex-col gap-4 p-4">
			<div>
				<p className="mb-1.5 text-xs font-medium text-muted">
					{LL.toolbox.presets()}
				</p>
				<div className="grid grid-cols-5 gap-2">
					{[15, 30, 60, 120, 180].map((minutes) => (
						<Button
							key={minutes}
							size="sm"
							onClick={() => applyQuickPreset(minutes)}
						>
							{minutes < 60
								? LL.toolbox.minutes({ count: minutes })
								: LL.toolbox.hours({ count: minutes / 60 })}
						</Button>
					))}
				</div>
			</div>

			<div className="grid grid-cols-2 gap-3">
				<label className="flex flex-col gap-1.5 text-xs font-medium text-muted">
					{LL.toolbox.date()}
					<input
						type="date"
						value={scheduledDate}
						onChange={(e) => setScheduledDate(e.target.value)}
						className="input field w-full text-sm text-base-content outline-none! focus:border-primary"
						min={new Date().toISOString().split('T')[0]}
					/>
				</label>

				<label className="flex flex-col gap-1.5 text-xs font-medium text-muted">
					{LL.toolbox.time()}
					<input
						type="time"
						value={scheduledTime}
						onChange={(e) => setScheduledTime(e.target.value)}
						className="input field w-full text-sm text-base-content outline-none! focus:border-primary"
					/>
				</label>
			</div>

			<p className="flex items-center gap-2 text-xs text-muted">
				<TbInfoCircle size={16} className="shrink-0" />
				{LL.toolbox.saveWork()}
			</p>

			<div className="grid grid-cols-2 gap-3">
				<Button
					size="md"
					onClick={handleClearAllShutdowns}
					disabled={clearingAll}
					loading={clearingAll}
				>
					<TbX size={16} />
					{LL.toolbox.clearAll()}
				</Button>

				<Button
					size="md"
					isPrimary
					onClick={handleScheduleShutdown}
					disabled={loading}
					loading={loading}
				>
					<TbClock size={16} />
					{LL.toolbox.schedule()}
				</Button>
			</div>
		</div>
	)
}
