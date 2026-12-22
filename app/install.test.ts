import { describe, expect, it } from 'vitest'

import { renameIpc } from './rename-ipc'
import { install, IPC_GLOBAL } from './install'

describe('install', () => {
	const bridge = { ipc: {}, os: {}, storePreload: {}, ui: {} }

	it('leaves the read-only window.ipc that Tauri owns alone', () => {
		const tauri = { postMessage() {} }
		const host = Object.defineProperty({}, 'ipc', { value: tauri }) as Record<
			string,
			unknown
		>

		install(host, bridge)

		expect(host.ipc).toBe(tauri)
		expect(host[IPC_GLOBAL]).toBe(bridge.ipc)
		expect(host.os).toBe(bridge.os)
	})

	it('points the screens at the same name', () => {
		const source = 'window.ipc.close(); window.ipc?.minimize?.(); window.ipcX'

		expect(renameIpc(source)).toBe(
			`window.${IPC_GLOBAL}.close(); window.${IPC_GLOBAL}?.minimize?.(); window.ipcX`
		)
	})
})
