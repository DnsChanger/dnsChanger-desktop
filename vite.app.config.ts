import tailwindcss from '@tailwindcss/vite'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

import { renameIpc } from './app/rename-ipc'
import app from './rust/crates/app/tauri.conf.json'

/** The screens for the Tauri app. vite.config.ts stays the Electron build. */
export default defineConfig({
	plugins: [
		{
			name: 'rename-window-ipc',
			enforce: 'pre',
			transform: (code, id) =>
				id.includes('/src/renderer/')
					? { code: renameIpc(code), map: null }
					: null,
		},
		{
			// `serve` only: the fake Tauri must never reach a build.
			name: 'browser-preview',
			apply: 'serve',
			transformIndexHtml: () => [
				{
					tag: 'script',
					attrs: { type: 'module', src: '/app/preview/stub.ts' },
					injectTo: 'head-prepend',
				},
			],
		},
		react(),
		tailwindcss(),
	],
	clearScreen: false,
	server: { port: 1420, strictPort: true },
	build: {
		outDir: 'dist-tauri',
		rollupOptions: { input: 'app.html' },
	},
	define: {
		'import.meta.env.PACKAGE_VERSION': JSON.stringify(app.version),
	},
})
