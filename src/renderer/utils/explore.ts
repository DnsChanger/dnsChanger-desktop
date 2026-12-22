export type ExploreTab = { kind: 'all' } | { kind: 'mine' } | { kind: 'tag'; tag: string }

interface Listed {
	key: string
	name: string
	tags: string[]
}

export function filterServers<T extends Listed>(
	servers: T[],
	search: string,
	tab: ExploreTab,
	addedKeys: Set<string>
): T[] {
	const keyword = search.trim().toLowerCase()

	return servers.filter((server) => {
		if (tab.kind === 'mine' && !addedKeys.has(server.key)) return false
		if (tab.kind === 'tag' && !server.tags.includes(tab.tag)) return false

		return [server.name, ...server.tags].some((text) =>
			text.toLowerCase().includes(keyword)
		)
	})
}

export function topTags(servers: Listed[], limit: number): string[] {
	const counts = new Map<string, number>()

	for (const tag of servers.flatMap((server) => server.tags)) {
		counts.set(tag, (counts.get(tag) ?? 0) + 1)
	}

	return [...counts]
		.sort((a, b) => b[1] - a[1])
		.slice(0, limit)
		.map(([tag]) => tag)
}
