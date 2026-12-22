import { describe, expect, it } from 'vitest'
import { connectionState } from './connection'

describe('connectionState', () => {
	it('is off when no server is active', () => {
		expect(connectionState(undefined, 'shecan')).toBe('off')
	})

	it('is on when the selected server is the active one', () => {
		expect(connectionState('shecan', 'shecan')).toBe('on')
	})

	it('does not say off while another server is still active', () => {
		expect(connectionState('shecan', 'electro')).toBe('other')
	})
})
