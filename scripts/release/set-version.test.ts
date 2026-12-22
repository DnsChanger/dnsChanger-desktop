import { describe, expect, it } from 'vitest'

import { releaseVersion, withVersion } from './set-version.mjs'

const conf = '{\n\t"productName": "DNS Changer",\n\t"version": "3.0.0",\n}\n'
const cargo =
	'[workspace.package]\nversion = "3.0.0"\n\n[dependencies]\nx = { version = "1.0" }\n'

describe('release version', () => {
	it('takes three numbers, with or without a leading v', () => {
		expect(releaseVersion('v3.1.0')).toBe('3.1.0')
		expect(releaseVersion('3.0.1')).toBe('3.0.1')
	})

	it('refuses what installed apps could not compare, and the Electron versions', () => {
		for (const bad of ['3.0', '3.0.0-beta.1', 'latest', '', '2.3.15']) {
			expect(() => releaseVersion(bad)).toThrow()
		}
	})

	it('is written to the app and the crates, leaving dependencies alone', () => {
		expect(withVersion(conf, '3.2.0')).toContain('"version": "3.2.0"')

		const written = withVersion(cargo, '3.2.0')

		expect(written).toContain('\nversion = "3.2.0"')
		expect(written).toContain('x = { version = "1.0" }')
	})

	it('fails when there is no version to replace', () => {
		expect(() => withVersion('{}', '3.2.0')).toThrow()
	})
})
