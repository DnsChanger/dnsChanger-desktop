import { describe, expect, it } from 'vitest'
import { filterServers, topTags } from './explore'

const servers = [
	{ key: 'cf', name: 'Cloudflare', tags: ['Web'] },
	{ key: 'el', name: 'Electro', tags: ['Gaming', 'Sanction'] },
	{ key: 'sh', name: 'Shecan', tags: ['Sanction', 'Web'] },
]
const keys = (list: { key: string }[]) => list.map((server) => server.key)
const mine = new Set(['sh'])

describe('filterServers', () => {
	it('keeps every server on the all tab', () => {
		expect(keys(filterServers(servers, '', { kind: 'all' }, mine))).toEqual([
			'cf',
			'el',
			'sh',
		])
	})

	it('keeps only added servers on the mine tab', () => {
		expect(keys(filterServers(servers, '', { kind: 'mine' }, mine))).toEqual(['sh'])
	})

	it('combines a tag tab with the search text', () => {
		const tab = { kind: 'tag', tag: 'Sanction' } as const

		expect(keys(filterServers(servers, ' ELEC ', tab, mine))).toEqual(['el'])
	})

	it('searches tags too', () => {
		expect(keys(filterServers(servers, 'gam', { kind: 'all' }, mine))).toEqual(['el'])
	})
})

describe('topTags', () => {
	it('lists the most used tags first, up to the limit', () => {
		const more = [...servers, { key: 'q', name: 'Quad9', tags: ['Web'] }]

		expect(topTags(more, 2)).toEqual(['Web', 'Sanction'])
	})
})
