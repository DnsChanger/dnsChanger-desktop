import { defineConfig } from 'vitest/config'

/** Separate from vite.app.config.ts, whose `window.*` defines cannot run under Node. */
export default defineConfig({
	test: {
		include: [
			'app/**/*.test.ts',
			'src/renderer/**/*.test.ts',
			'scripts/release/*.test.ts',
		],
	},
})
