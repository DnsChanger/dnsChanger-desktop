/**
 * Fake Tauri for looking at the screens in a plain browser (`npm run app:web:dev`).
 * Only the dev server loads it, and it steps aside inside a real Tauri window.
 *
 * Query: `?lng=fa|eng|ru`, `?active=<server key>`.
 */
import { serversConstant } from '../../src/shared/constants/servers.cosntant'
import type { ServerStore } from '../../src/shared/interfaces/server.interface'

const query = new URLSearchParams(location.search)

const adapters = [
	{
		name: 'Ethernet',
		type: 'Wired',
		ip_address: '192.168.1.20',
		admin_state: 'Enabled',
		connection_state: 'Connected',
	},
	{
		name: 'Wi-Fi',
		type: 'Wireless',
		ip_address: null,
		admin_state: 'Enabled',
		connection_state: 'Disconnected',
	},
	{
		name: 'vEthernet (Default Switch)',
		type: 'Virtual',
		ip_address: '172.28.0.1',
		admin_state: 'Disabled',
		connection_state: 'Disconnected',
	},
]

const fakeIp = {
	ip: '203.0.113.24',
	location: {
		source: 'Preview',
		continent_name: 'Europe',
		country: 'NL',
		country_name: 'Netherlands',
		region_name: 'North Holland',
		city: 'Amsterdam',
		latitude: 52.37,
		longitude: 4.89,
		timezone: { name: 'Europe/Amsterdam' },
	},
	as: { number: 64500, name: 'Example Networks B.V.' },
}

let settings = {
	lng: query.get('lng') ?? 'eng',
	startUp: false,
	autoUpdate: true,
	minimize_tray: false,
	network_interface: 'Auto',
	use_analytic: false,
}

let servers: ServerStore[] = structuredClone(serversConstant)
let active = servers.find((server) => server.key === query.get('active')) ?? null

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms))

type Handler = (args: any) => unknown

const commands: Record<string, Handler> = {
	get_state: () => ({ settings, defaultServer: null, servers, mock: false }),
	fetch_dns_list: () => servers,
	fetch_store: () => servers,
	current_active: () => ({ success: true, server: active }),
	interfaces: () => adapters,
	set_start_with_windows: ({ enabled }) => enabled,

	async set_dns({ key }) {
		await wait(900)
		active = servers.find((server) => server.key === key) ?? null
	},

	async clear_dns() {
		await wait(900)
		active = null
	},

	async ping({ address }) {
		await wait(200)

		return { time: 20 + (Number(address.split('.').at(-1)) % 230) }
	},

	async run_benchmark({ servers: list }) {
		await wait(900)

		return list.map((server: ServerStore, index: number) => ({
			key: server.key,
			name: server.name,
			ping: index === 3 ? -1 : 38 + index * 64,
			status: ['ok', 'ok', 'blocked', 'failed'][index % 4],
			statusCode: 200,
			message: '',
		}))
	},

	add_dns({ data }) {
		const server = {
			key: crypto.randomUUID(),
			rate: 0,
			tags: [],
			isPin: false,
			...data,
		}

		if (data.name !== 'default') servers = [...servers, server]

		return { server, servers }
	},

	delete_dns({ key }) {
		servers = servers.filter((server) => server.key !== key)

		return servers
	},

	toggle_pin({ key }) {
		servers = servers.map((server) =>
			server.key === key ? { ...server, isPin: !server.isPin } : server
		)

		return servers
	},

	save_settings(args) {
		settings = args.settings
	},
}

if (!('__TAURI_INTERNALS__' in window)) {
	Object.assign(window, {
		__TAURI_INTERNALS__: {
			metadata: {
				currentWindow: { label: 'main' },
				currentWebview: { label: 'main' },
			},
			invoke: async (command: string, args: unknown) =>
				commands[command]?.(args) ?? null,
		},
	})

	const realFetch = window.fetch

	window.fetch = (input, init) =>
		String(input).startsWith('https://ip.wtf')
			? Promise.resolve(Response.json(fakeIp))
			: realFetch(input, init)
}
