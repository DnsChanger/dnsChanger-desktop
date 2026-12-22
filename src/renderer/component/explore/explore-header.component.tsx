import { TbRefresh, TbSearch, TbX } from 'react-icons/tb'

import { useI18nContext } from '../../../i18n/i18n-react'
import type { Server } from '../../../shared/interfaces/server.interface'
import { cn } from '../../utils/cn'
import { tagLabel } from '../../utils/tag-label'
import type { ExploreTab } from '../../utils/explore'
import { BenchmarkDnsButtonComponent } from '../buttons/benchmark-dns-btn.component'
import { HomeToolButton } from '../buttons/home-tool-btn.component'

export interface ExploreHeaderProps {
	search: string
	onSearchChange: (value: string) => void
	tab: ExploreTab
	onTabChange: (tab: ExploreTab) => void
	tags: string[]
	isInitialLoading: boolean
	isBackgroundRefreshing: boolean
	onReload: () => void
	filteredServers: Server[]
	totalCount: number
	hideCount: boolean
}

export function ExploreHeaderComponent({
	search,
	onSearchChange,
	tab,
	onTabChange,
	tags,
	isInitialLoading,
	isBackgroundRefreshing,
	onReload,
	filteredServers,
	totalCount,
	hideCount,
}: ExploreHeaderProps) {
	const { LL } = useI18nContext()

	const tabs: { id: string; label: string; value: ExploreTab }[] = [
		{ id: 'all', label: LL.explore.tabAll(), value: { kind: 'all' } },
		{ id: 'mine', label: LL.explore.tabMine(), value: { kind: 'mine' } },
		...tags.map((tag) => ({
			id: `tag:${tag}`,
			label: tagLabel(LL, tag),
			value: { kind: 'tag', tag } as const,
		})),
	]

	const activeId = tab.kind === 'tag' ? `tag:${tab.tag}` : tab.kind

	return (
		<>
			<div className="flex shrink-0 items-center gap-2">
				<label className="flex h-9 flex-1 items-center gap-2 rounded-xl bg-base-100 px-3 text-muted focus-within:outline-2 focus-within:outline-primary">
					<TbSearch size={16} className="shrink-0" />

					<input
						type="text"
						className="min-w-0 flex-1 bg-transparent text-[13px] text-base-content outline-none!"
						placeholder={LL.explore.search()}
						value={search}
						onChange={(e) => onSearchChange(e.target.value)}
						disabled={isInitialLoading}
					/>

					{search && (
						<button
							type="button"
							onClick={() => onSearchChange('')}
							className="icon-btn -me-1.5"
							aria-label={LL.explore.clearSearch()}
						>
							<TbX size={16} />
						</button>
					)}
				</label>

				<HomeToolButton
					label={LL.common.refresh()}
					onClick={onReload}
					tooltip="bottom"
				>
					<TbRefresh
						size={17}
						className={
							isInitialLoading || isBackgroundRefreshing
								? 'animate-spin-slow'
								: ''
						}
					/>
				</HomeToolButton>

				<BenchmarkDnsButtonComponent servers={filteredServers} tooltip="bottom" />
			</div>

			<div className="flex h-7 shrink-0 items-center gap-1">
				<div className="flex min-w-0 gap-1 overflow-x-auto [scrollbar-width:none]">
					{tabs.map((item) => (
						<button
							key={item.id}
							type="button"
							aria-pressed={item.id === activeId}
							onClick={() => onTabChange(item.value)}
							className={cn(
								'h-7 shrink-0 rounded-lg px-3 text-xs font-medium transition-colors',
								item.id === activeId
									? 'bg-base-100 text-base-content'
									: 'text-muted hover:text-base-content'
							)}
						>
							{item.label}
						</button>
					))}
				</div>

				<span className="ms-auto shrink-0 ps-2 text-xs text-muted">
					{!hideCount &&
						(isBackgroundRefreshing
							? LL.explore.updating()
							: [
									filteredServers.length,
									search &&
										LL.explore.filteredFrom({ total: totalCount }),
									LL.explore.available(),
								]
									.filter(Boolean)
									.join(' '))}
				</span>
			</div>
		</>
	)
}
