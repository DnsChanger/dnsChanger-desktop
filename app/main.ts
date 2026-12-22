import { invoke } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import axios from 'axios'

import { createBridge } from './bridge'
import { install } from './install'

async function start() {
	const dark = window.matchMedia('(prefers-color-scheme: dark)')

	const bridge = await createBridge(invoke, {
		host: window as unknown as Record<string, unknown>,
		setTheme: (theme) => getCurrentWindow().setTheme(theme),
		prefersDark: () => dark.matches,
	})

	install(window as unknown as Record<string, unknown>, bridge)

	if (bridge.mock) showMockBadge()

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

/** So a mock window is never mistaken for one that changes this computer. */
function showMockBadge() {
	const badge = document.createElement('div')
	badge.textContent = 'MOCK'
	badge.style.cssText =
		'position:fixed;top:4px;left:50%;transform:translateX(-50%);z-index:9999;padding:2px 10px;background:#f59e0b;color:#111;font:bold 11px sans-serif;border-radius:4px;pointer-events:none'

	document.body.append(badge)
}

start().catch((error) => {
	document.body.textContent = `DNS Changer could not start: ${error}`
})
