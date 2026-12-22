import { invoke } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import axios from 'axios'

import { createBridge } from './bridge'

async function start() {
	const dark = window.matchMedia('(prefers-color-scheme: dark)')

	const bridge = await createBridge(invoke, {
		host: window as unknown as Record<string, unknown>,
		setTheme: (theme) => getCurrentWindow().setTheme(theme),
		prefersDark: () => dark.matches,
	})

	Object.assign(window, {
		ipc: bridge.ipc,
		os: bridge.os,
		storePreload: bridge.storePreload,
		ui: bridge.ui,
	})

	axios.interceptors.request.use((config) => {
		if (bridge.isStoreRequest(config.url)) config.adapter = bridge.storeAdapter

		return config
	})

	// The webview ignores Electron's drag regions, so the title bar is dragged here.
	document.addEventListener('mousedown', (event) => {
		const target = event.target as HTMLElement

		if (event.button !== 0 || target.closest('button')) return

		if (target.closest('.navbar')) void getCurrentWindow().startDragging()
	})

	// Imported last: the screens read the bridge as soon as their modules load.
	await import('../src/renderer/index')
}

start().catch((error) => {
	document.body.textContent = `DNS Changer could not start: ${error}`
})
