/** Tauri's webview already has a read-only `window.ipc`, so the screens' one is renamed. */
export const IPC_GLOBAL = 'dnsChangerIpc'

interface Globals {
	ipc: unknown
	os: unknown
	storePreload: unknown
	ui: unknown
}

export function install(host: Record<string, unknown>, bridge: Globals) {
	const { ipc, os, storePreload, ui } = bridge

	Object.assign(host, { [IPC_GLOBAL]: ipc, os, storePreload, ui })
}
