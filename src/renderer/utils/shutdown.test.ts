import { describe, expect, it } from 'vitest'
import {
	dateValue,
	formatCountdown,
	pendingShutdown,
	targetDate,
	timeValue,
} from './shutdown'

describe('date and time fields', () => {
	it('both read the local clock, also right after midnight', () => {
		const date = new Date(2026, 11, 23, 0, 5)

		expect(dateValue(date)).toBe('2026-12-23')
		expect(timeValue(date)).toBe('00:05')
	})

	it('turn back into the same moment', () => {
		expect(targetDate('2026-12-23', '00:05')).toEqual(new Date(2026, 11, 23, 0, 5))
	})

	it('give nothing while a field is empty', () => {
		expect(targetDate('', '10:00')).toBeNull()
		expect(targetDate('2026-12-23', '')).toBeNull()
	})
})

describe('countdown', () => {
	it('shows hours, minutes and seconds', () => {
		expect(formatCountdown(3_723_000)).toBe('01:02:03')
		expect(formatCountdown(-5)).toBe('00:00:00')
	})
})

describe('pendingShutdown', () => {
	const now = new Date(2026, 11, 22, 23, 0)

	it('brings back a time that is still ahead', () => {
		const later = new Date(2026, 11, 22, 23, 30)

		expect(pendingShutdown(later.toISOString(), now)).toEqual(later)
	})

	it('forgets a passed or unreadable one', () => {
		expect(pendingShutdown(now.toISOString(), now)).toBeNull()
		expect(pendingShutdown('soon', now)).toBeNull()
		expect(pendingShutdown(null, now)).toBeNull()
	})
})
