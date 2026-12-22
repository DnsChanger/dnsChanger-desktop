import tailwindcss from '@tailwindcss/vite'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

import pkg from './package.json'

/** The screens for the Tauri app. vite.config.ts stays the Electron build. */
export default defineConfig({
	plugins: [react(), tailwindcss()],
	clearScreen: false,
	server: { port: 1420, strictPort: true },
	build: {
		outDir: 'dist-tauri',
		rollupOptions: { input: 'app.html' },
	},
	define: {
		'import.meta.env.PACKAGE_VERSION': JSON.stringify(pkg.version),
	},
})
