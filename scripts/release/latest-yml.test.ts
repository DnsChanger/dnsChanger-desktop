import { describe, expect, it } from 'vitest'

import { latestYml } from './latest-yml.mjs'

const installer = {
	name: 'DNS-Changer-win-x64-3.0.0.exe',
	bytes: Buffer.from('abc'),
	version: '3.0.0',
	date: new Date('2026-12-22T00:00:00Z'),
}

const sha =
	'3a81oZNherrMQXNJriBBMRLm+k6JqX6iCp7u5ktV05ohkpkqJ0/BqDa6PCOj/uu9RU1EI2Q86A4qmslPpUyknw=='

describe('latest.yml', () => {
	it('is what the 2.3.x updater reads', () => {
		expect(latestYml(installer)).toBe(
			[
				'version: 3.0.0',
				'files:',
				'  - url: DNS-Changer-win-x64-3.0.0.exe',
				`    sha512: ${sha}`,
				'    size: 3',
				'path: DNS-Changer-win-x64-3.0.0.exe',
				`sha512: ${sha}`,
				"releaseDate: '2026-12-22T00:00:00.000Z'",
				'',
			].join('\n')
		)
	})

	it('can offer the update to a share of users first', () => {
		expect(latestYml({ ...installer, staging: 10 })).toContain(
			'\nstagingPercentage: 10\n'
		)
	})

	it('refuses a name GitHub would rewrite and a bad share', () => {
		expect(() => latestYml({ ...installer, name: 'DNS Changer.exe' })).toThrow()
		expect(() => latestYml({ ...installer, staging: 0 })).toThrow()
		expect(() => latestYml({ ...installer, staging: 101 })).toThrow()
	})
})
