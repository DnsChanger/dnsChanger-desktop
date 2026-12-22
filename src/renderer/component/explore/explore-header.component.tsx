import { TbRefresh, TbSearch, TbX } from 'react-icons/tb'

import { useI18nContext } from '../../../i18n/i18n-react'
import type { Server } from '../../../shared/interfaces/server.interface'
import { TextInput } from '../input/text-input'
import { BenchmarkDnsButtonComponent } from '../buttons/benchmark-dns-btn.component'
import { HomeToolButton } from '../buttons/home-tool-btn.component'

export interface ExploreHeaderProps {
	search: string
	onSearchChange: (value: string) => void
	onClearSearch: () => void
	isInitialLoading: boolean
	isBackgroundRefreshing: boolean
	onReload: () => void
	filteredServers: Server[]
	totalServersCount: number
}

export function ExploreHeaderComponent({
	search,
	onSearchChange,
	onClearSearch,
	isInitialLoading,
	isBackgroundRefreshing,
	onReload,
	filteredServers,
	totalServersCount,
}: ExploreHeaderProps) {
	const { LL } = useI18nContext()

	return (
		<div className="shrink-0 border-y border-line bg-base-100 px-4 py-3">
			<div className="flex items-center gap-2">
				<div className="relative flex-1">
					<TbSearch
						size={16}
						className="pointer-events-none absolute start-3 top-1/2 z-1 -translate-y-1/2 text-muted"
					/>
					<TextInput
						type="text"
						className="ps-9 pe-9"
						placeholder={LL.explore.search()}
						value={search}
						onChange={(value) => onSearchChange(value)}
						disabled={isInitialLoading}
					/>
					{search && (
						<button
							onClick={onClearSearch}
							className="icon-btn absolute end-1.5 top-1/2 z-1 -translate-y-1/2"
							aria-label={LL.explore.clearSearch()}
						>
							<TbX size={16} />
						</button>
					)}
				</div>

				<HomeToolButton label={LL.common.refresh()} onClick={onReload}>
					<TbRefresh
						size={17}
						className={
							isInitialLoading || isBackgroundRefreshing
								? 'animate-spin-slow'
								: ''
						}
					/>
				</HomeToolButton>

				<BenchmarkDnsButtonComponent servers={filteredServers} />
			</div>

			<div className="mt-2 flex h-4 items-center justify-between px-1 text-xs text-muted">
				{isInitialLoading ? (
					<span className="skeleton h-3 w-36 bg-base-200" />
				) : (
					<span className="flex items-center gap-1">
						<span className="font-semibold text-base-content">
							{filteredServers.length}
						</span>
						{search && LL.explore.filteredFrom({ total: totalServersCount })}{' '}
						{LL.explore.available()}
					</span>
				)}

				{isBackgroundRefreshing && (
					<span className="text-primary-text">{LL.explore.updating()}</span>
				)}
			</div>
		</div>
	)
}
