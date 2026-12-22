import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { TbAlertCircle } from 'react-icons/tb'

import { useI18nContext } from '../../i18n/i18n-react'
import type { Server } from '../../shared/interfaces/server.interface'
import { useGetDnsList } from '../hook/fetch-dns'
import { ExploreHeaderComponent } from '../component/explore/explore-header.component'
import { ExploreEmptyStateComponent } from '../component/explore/explore-empty-state.component'
import { ServerDetailComponent } from '../component/explore/server-detail.component'
import { ServerListComponent } from '../component/explore/server-list.component'
import { type ExploreTab, filterServers, topTags } from '../utils/explore'
import { tagLabel } from '../utils/tag-label'

const PING_CACHE_TTL = 60 * 1000

type PingCacheEntry = { ping: number; timestamp: number }

export function ExplorePage() {
	const { LL } = useI18nContext()
	const [servers, setServers] = useState<Server[]>([])
	const [installedServers, setInstalledServers] = useState<Server[]>([])
	const [search, setSearch] = useState('')
	const [tab, setTab] = useState<ExploreTab>({ kind: 'all' })
	const [selectedKey, setSelectedKey] = useState<string>()
	const [removedKey, setRemovedKey] = useState<string>()
	const [isPinging, setIsPinging] = useState(false)
	const [loadError, setLoadError] = useState<string | null>(null)

	const {
		data: fetchedDnsList,
		refetch,
		isLoading: isListLoading,
		isFetching: isListFetching,
		isError: isListError,
	} = useGetDnsList()

	const pingCache = useRef<Map<string, PingCacheEntry>>(new Map())
	const requestIdRef = useRef(0)

	const pingServer = useCallback(
		async (server: Server, force = false): Promise<Server> => {
			const cached = pingCache.current.get(server.key)
			const now = Date.now()

			if (!force && cached && now - cached.timestamp < PING_CACHE_TTL) {
				return { ...server, ping: cached.ping }
			}

			try {
				const response = await window.ipc.ping(server)
				const ping = Number(response?.data?.time) || -1
				pingCache.current.set(server.key, { ping, timestamp: now })
				return { ...server, ping }
			} catch {
				pingCache.current.set(server.key, { ping: -1, timestamp: now })
				return { ...server, ping: -1 }
			}
		},
		[]
	)

	const updateServers = useCallback(
		async (list: Server[], requestId: number, force = false) => {
			setIsPinging(true)
			try {
				const result = await Promise.all(
					list.map((server) => pingServer(server, force))
				)
				if (requestId !== requestIdRef.current) return

				result.sort((a, b) =>
					a.ping === -1 ? 1 : b.ping === -1 ? -1 : a.ping - b.ping
				)

				setServers(result)
			} finally {
				if (requestId === requestIdRef.current) setIsPinging(false)
			}
		},
		[pingServer]
	)

	const fetchCurrentDnsList = useCallback(
		async (list: Server[], force = false) => {
			const requestId = ++requestIdRef.current
			setLoadError(null)

			try {
				const response = await window.ipc.fetchDnsList()
				if (requestId !== requestIdRef.current) return

				const installed: Server[] = response.servers || []
				const listed = new Set(list.map((server) => server.key))

				const custom = installed
					.filter((server) => !listed.has(server.key))
					.map((server) => ({
						...server,
						tags: server.tags ?? [],
						avatar: server.avatar ?? 'def.png',
						rate: server.rate ?? 0,
						custom: true,
					}))

				setInstalledServers(installed)
				await updateServers([...list, ...custom], requestId, force)
			} catch {
				if (requestId === requestIdRef.current) {
					setLoadError(LL.explore.installedFailed())
				}
			}
		},
		[updateServers]
	)

	useEffect(() => {
		if (!fetchedDnsList) return

		if (fetchedDnsList.length > 0) {
			fetchCurrentDnsList(fetchedDnsList)
		} else {
			setServers([])
		}
	}, [fetchedDnsList, fetchCurrentDnsList])

	const handleReload = async () => {
		pingCache.current.clear()
		const result = await refetch()
		const targetList = result.data || fetchedDnsList
		if (targetList && targetList.length > 0) {
			await fetchCurrentDnsList(targetList, true)
		}
	}

	const isInitialLoading =
		servers.length === 0 &&
		!loadError &&
		!isListError &&
		(isListLoading ||
			isPinging ||
			isListFetching ||
			!fetchedDnsList ||
			(fetchedDnsList && fetchedDnsList.length > 0))

	const isBackgroundRefreshing = (isListFetching || isPinging) && !isInitialLoading

	const addedKeys = useMemo(
		() => new Set(installedServers.map((server) => server.key)),
		[installedServers]
	)

	const publicServers = useMemo(
		() => servers.filter((server) => !server.custom),
		[servers]
	)

	const tags = useMemo(() => topTags(publicServers, 4), [publicServers])

	const filteredServers = useMemo(
		() => filterServers(servers, search, tab, addedKeys, (tag) => tagLabel(LL, tag)),
		[servers, search, tab, addedKeys, LL]
	)

	// A server that was just removed stays in the panel, so it can be added back.
	const selected =
		filteredServers.find((server) => server.key === selectedKey) ??
		servers.find((server) => server.key === removedKey) ??
		filteredServers[0]

	function select(key: string) {
		setSelectedKey(key)
		setRemovedKey(undefined)
	}

	function changeSearch(value: string) {
		setSearch(value)
		setRemovedKey(undefined)
	}

	function changeTab(next: ExploreTab) {
		setTab(next)
		setSelectedKey(undefined)
		setRemovedKey(undefined)
	}

	function installedChanged(installed: Server[], server: Server) {
		const removed = !installed.some((item) => item.key === server.key)

		setInstalledServers(installed)
		setSelectedKey(server.key)
		setRemovedKey(removed ? server.key : undefined)
	}

	return (
		<div className="explore flex h-full w-full flex-col gap-2 overflow-hidden px-6 pt-1 pb-3">
			<ExploreHeaderComponent
				search={search}
				onSearchChange={changeSearch}
				tab={tab}
				onTabChange={changeTab}
				tags={tags}
				isInitialLoading={isInitialLoading}
				isBackgroundRefreshing={isBackgroundRefreshing}
				onReload={handleReload}
				filteredServers={filteredServers}
				totalCount={publicServers.length}
				hideCount={isInitialLoading || isListError}
			/>

			{loadError && !isInitialLoading && (
				<LoadError
					message={loadError}
					onRetry={() =>
						fetchedDnsList && fetchCurrentDnsList(fetchedDnsList, true)
					}
				/>
			)}

			{isListError && (
				<LoadError message={LL.explore.listFailed()} onRetry={handleReload} />
			)}

			{isInitialLoading && (
				<div className="grid min-h-0 flex-1 grid-cols-[minmax(0,1fr)_280px] gap-2">
					<div className="skeleton bg-base-100" />
					<div className="skeleton bg-base-100" />
				</div>
			)}

			{!isInitialLoading && !isListError && !selected && (
				<ExploreEmptyStateComponent
					search={search}
					isAddedTab={tab.kind === 'mine'}
					onClearSearch={() => changeSearch('')}
					onShowAll={() => changeTab({ kind: 'all' })}
				/>
			)}

			{!isInitialLoading && selected && (
				<div className="grid min-h-0 flex-1 grid-cols-[minmax(0,1fr)_280px] grid-rows-[minmax(0,1fr)] gap-2">
					<ServerListComponent
						servers={filteredServers}
						selectedKey={selected.key}
						addedKeys={addedKeys}
						onSelect={select}
					/>

					<ServerDetailComponent
						key={selected.key}
						server={selected}
						isAdded={addedKeys.has(selected.key)}
						onChange={(installed) => installedChanged(installed, selected)}
					/>
				</div>
			)}
		</div>
	)
}

function LoadError({ message, onRetry }: { message: string; onRetry: () => void }) {
	const { LL } = useI18nContext()

	return (
		<div className="card-surface flex items-center justify-between gap-3 px-4 py-3 text-sm">
			<div className="flex items-center gap-2">
				<TbAlertCircle size={18} className="shrink-0 text-error" />
				{message}
			</div>
			<button onClick={onRetry} className="btn btn-sm">
				{LL.common.retry()}
			</button>
		</div>
	)
}
