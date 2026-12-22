import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'

import { createBridge } from './bridge'

const settings = {
	lng: 'eng',
	startUp: false,
	autoUpdate: true,
	minimize_tray: false,
	network_interface: 'Auto',
	use_analytic: true,
}

const server = {
	key: 'a',
	name: 'Alpha',
	servers: ['1.1.1.1'],
	avatar: '',
	rate: 0,
	tags: [],
}

async function setup(
	replies: Record<string, unknown> = {},
	failures: Record<string, string> = {},
	extra: Record<string, unknown> = {}
) {
	const calls: [string, unknown][] = []
	const host: Record<string, unknown> = {}
	const state = {
		settings: { ...settings },
		defaultServer: null,
		servers: [server],
		...extra,
	}

	const invoke = async (command: string, args?: unknown): Promise<any> => {
		calls.push([command, args])

		if (failures[command]) throw failures[command]

		return command === 'get_state' ? state : replies[command]
	}

	const bridge = await createBridge(invoke, {
		host,
		setTheme: async () => {},
		prefersDark: () => true,
	})

	return { bridge, calls, host }
}

describe('bridge', () => {
	it('offers every method of the Electron preload', async () => {
		const preload = readFileSync('src/preload/index.ts', 'utf8')
		const block = preload.slice(
			preload.indexOf('ipcPreload'),
			preload.indexOf('uiPreload')
		)
		const names = [...block.matchAll(/^\t([a-zA-Z]+):/gm)].map((match) => match[1])
		const { bridge } = await setup()

		expect(names.length).toBeGreaterThan(25)
		expect(names.filter((name) => !(name in bridge.ipc))).toEqual([])
	})

	it('tells the screens which system this is', async () => {
		const { bridge } = await setup({}, {}, { os: 'linux' })

		expect(bridge.os.os).toBe('linux')
		expect((await setup()).bridge.os.os).toBe('win32')
	})

	it('connects by key and answers in the chosen language', async () => {
		const { bridge, calls } = await setup()

		const reply = await bridge.ipc.setDns(server as any)

		expect(calls.at(-1)).toEqual(['set_dns', { key: 'a' }])
		expect(reply).toMatchObject({ success: true, message: 'Connected to Alpha' })
	})

	it('reports why connecting failed', async () => {
		const { bridge } = await setup(
			{},
			{ set_dns: 'administrator rights are required' }
		)

		const reply = await bridge.ipc.setDns(server as any)

		expect(reply.success).toBe(false)
		expect(reply.message).toContain('administrator rights are required')
	})

	it('turns a validation code into the translated text', async () => {
		const { bridge } = await setup({}, { add_dns: 'duplicates' })

		const reply = await bridge.ipc.addDns({
			name: 'x',
			servers: ['1.1.1.1', '1.1.1.1'],
		})

		expect(reply.message).toBe('DNS 1 and DNS 2 values must not be duplicates.')
	})

	it('keeps saved settings readable at once and turns analytics off', async () => {
		const { bridge, host } = await setup()
		expect(host['ga-disable-G-XJBQXCR24P']).toBe(false)

		await bridge.ipc.saveSettings({ ...settings, use_analytic: false } as any)

		expect(bridge.storePreload.get('settings').use_analytic).toBe(false)
		expect(host['ga-disable-G-XJBQXCR24P']).toBe(true)
	})

	it('sends the fallback store request through Rust', async () => {
		const { bridge } = await setup({ fetch_store: [server] })

		const response = await bridge.storeAdapter({
			url: 'https://dnschanger-store.liara.run/',
		} as any)

		expect(response.data).toEqual([server])
	})

	it('switches start with Windows and remembers the answer', async () => {
		const { bridge, calls } = await setup({ set_start_with_windows: true })

		expect(await bridge.ipc.toggleStartUP()).toBe(true)
		expect(calls.at(-1)).toEqual(['set_start_with_windows', { enabled: true }])
		expect(bridge.storePreload.get('settings').startUp).toBe(true)
	})

	it('follows the system theme', async () => {
		const { bridge } = await setup()

		expect(await bridge.ui.toggleTheme('system')).toBe(true)
		expect(await bridge.ui.toggleTheme('light')).toBe(false)
	})
})
