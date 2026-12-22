const pad = (value: number) => String(value).padStart(2, '0')

/** For a date input. `toISOString` would give the day in UTC, which may be yesterday. */
export function dateValue(date: Date): string {
	return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`
}

export function timeValue(date: Date): string {
	return `${pad(date.getHours())}:${pad(date.getMinutes())}`
}

export function targetDate(date: string, time: string): Date | null {
	if (!date || !time) return null

	const target = new Date(`${date}T${time}`)

	return Number.isNaN(target.getTime()) ? null : target
}

export function formatCountdown(ms: number): string {
	const seconds = Math.max(0, Math.round(ms / 1000))

	return [Math.floor(seconds / 3600), Math.floor(seconds / 60) % 60, seconds % 60]
		.map(pad)
		.join(':')
}

/** The time remembered from the last schedule, unless it has already passed. */
export function pendingShutdown(stored: string | null, now: Date): Date | null {
	if (!stored) return null

	const target = new Date(stored)

	return target.getTime() > now.getTime() ? target : null
}
