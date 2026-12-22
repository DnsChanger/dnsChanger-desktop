import { IPC_GLOBAL } from './install'

/**
 * Not Vite's `define`: its dev server applies that by assigning `window.ipc` at run time,
 * which is exactly what Tauri forbids.
 */
export function renameIpc(source: string): string {
	return source.replace(/\bwindow\.ipc\b/g, `window.${IPC_GLOBAL}`)
}
