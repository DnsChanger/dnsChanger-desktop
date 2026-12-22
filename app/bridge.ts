/**
 * The objects the Electron preload exposed, rebuilt on Tauri commands, so the screens
 * in src/renderer run unchanged.
 */
import type { AxiosAdapter } from 'axios'

import LN from '../src/i18n/i18n-node'
import { UrlsConstant } from '../src/shared/constants/urls.constant'
import type { Server, ServerStore } from '../src/shared/interfaces/server.interface'
import type { SettingInStore } from '../src/shared/interfaces/settings.interface'

export type Invoke = (command: string, args?: Record<string, unknown>) => Promise<any>

export interface Environment {
	host: Record<string, unknown>
	setTheme: (theme: 'dark' | 'light' | null) => Promise<void>
	prefersDark: () => boolean
}

const ANALYTICS_OFF = 'ga-disable-G-XJBQXCR24P'

export async function createBridge(invoke: Invoke, environment: Environment) {
	const state = await invoke('get_state')

	let settings: SettingInStore = state.settings
	let defaultServer: ServerStore | null = state.defaultServer
	let servers: ServerStore[] = state.servers

	const applyAnalytics = () => {
		environment.host[ANALYTICS_OFF] = !settings.use_analytic
	}

	applyAnalytics()

	const text = () => LN[settings.lng] ?? LN.eng

	/** Runs a command and answers in the `{ success }` shape the screens expect. */
	async function attempt(command: string, args?: Record<string, unknown>) {
		try {
			await invoke(command, args)

			return { success: true as const, message: '' }
		} catch (error) {
			return { success: false as const, message: String(error) }
		}
	}

	function remember(list: ServerStore[]) {
		servers = list

		return { success: true, servers: list }
	}

	function validationMessage(code: string): string {
		const validator = text().validator

		const messages: Record<string, () => string> = {
			missing_primary: () => 'DNS1 is required',
			invalid_dns1: () => validator.invalid_dns1(),
			invalid_dns2: () => validator.invalid_dns2(),
			duplicates: () => validator.dns1_dns2_duplicates(),
		}

		return messages[code]?.() ?? code
	}

	const ipc = {
		async setDns(server: Server) {
			const reply = await attempt('set_dns', { key: server.key })

			const message = reply.success
				? text().pages.home.connected({ currentActive: server.name })
				: `Unknown error while connecting: ${reply.message}`

			return { server, success: reply.success, message }
		},

		async clearDns() {
			const reply = await attempt('clear_dns')

			const message = reply.success
				? text().pages.home.disconnected()
				: `Unknown error while clear DNS: ${reply.message}`

			return { success: reply.success, message }
		},

		async addDns(data: Partial<Server>) {
			try {
				const reply = await invoke('add_dns', { data })

				if (data.name === 'default') defaultServer = reply.server
				else servers = reply.servers

				return { success: true, ...reply }
			} catch (error) {
				return { success: false, message: validationMessage(String(error)) }
			}
		},

		async deleteDns(server: Server) {
			return remember(await invoke('delete_dns', { key: server.key }))
		},

		async togglePinServer(server: ServerStore) {
			return remember(await invoke('toggle_pin', { key: server.key }))
		},

		async reloadServerList(list: Server[]) {
			await invoke('replace_servers', { servers: list })
			servers = list as ServerStore[]

			return { success: true }
		},

		async fetchDnsList() {
			return remember(await invoke('fetch_dns_list'))
		},

		getCurrentActive: () => invoke('current_active'),

		async getSettings() {
			return { ...settings }
		},

		async saveSettings(next: SettingInStore) {
			settings = { ...next }
			applyAnalytics()
			await invoke('save_settings', { settings })

			return { success: true, data: settings }
		},

		async toggleStartUP() {
			const enabled = await invoke('set_start_with_windows', {
				enabled: !settings.startUp,
			})
			settings = { ...settings, startUp: enabled }

			return enabled
		},

		flushDns: () => attempt('flush_dns'),

		async ping(server: Server) {
			const data = await invoke('ping', { address: server.servers[0] })

			return { success: true, data }
		},

		async benchmarkDns(targetUrl: string, list: Server[]) {
			try {
				const results = await invoke('run_benchmark', {
					targetUrl,
					servers: list,
				})

				return { success: true, results }
			} catch (error) {
				return { success: false, results: [], message: String(error) }
			}
		},

		// The Rust side updates by itself; no screen asks for it.
		async checkUpdate() {
			return { updateInfo: null }
		},
		async startUpdate() {},
		on: (_channel: string, _callback: unknown) => {},
		off: (_channel: string, _callback: unknown) => {},

		notif: (message: string) => void invoke('notify', { message }),
		dialogError: (title: string, message: string) =>
			void invoke('dialog_error', { title, message }),
		openBrowser: (url: string) => void invoke('open_browser', { url }),
		openLogFile: () => void invoke('open_log'),
		openDevTools: () => void invoke('open_devtools'),
		close: () => void invoke('close_window'),
		minimize: () => void invoke('minimize_window'),

		scheduleShutdown: (data: { delay: number }) =>
			invoke('schedule_shutdown', { delayMs: Math.round(data.delay) }),
		cancelScheduledShutdown: (_id: string) => attempt('clear_shutdowns'),
		clearAllShutdowns: () => attempt('clear_shutdowns'),

		setInterfaceStatus: (name: string, enable: boolean) =>
			attempt('set_interface_status', { name, enable }),
		switchNetworkType: (target: 'lan' | 'wifi' | 'both') =>
			attempt('switch_network_type', { target }),
	}

	const os = {
		os: state.os ?? 'win32',
		getInterfaces: () => invoke('interfaces'),
	}

	const storePreload = {
		get(key: 'settings' | 'defaultServer' | 'dnsList'): any {
			if (key === 'settings') return { ...settings }

			return key === 'defaultServer' ? defaultServer : servers
		},
	}

	const ui = {
		async toggleTheme(theme: string) {
			const fixed = theme === 'dark' || theme === 'light' ? theme : null
			await environment.setTheme(fixed)

			return fixed ? fixed === 'dark' : environment.prefersDark()
		},
	}

	/** The fallback server list is fetched by Rust: the webview's origin fails its CORS. */
	const storeAdapter: AxiosAdapter = async (config) => ({
		data: await invoke('fetch_store'),
		status: 200,
		statusText: 'OK',
		headers: {},
		config,
	})

	const isStoreRequest = (url = '') => url.startsWith(UrlsConstant.STORE_SERVER)

	const mock: boolean = Boolean(state.mock)

	return { ipc, os, storePreload, ui, storeAdapter, isStoreRequest, mock }
}
