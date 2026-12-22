import { useI18nContext } from '../../../i18n/i18n-react'

export interface ExploreEmptyStateProps {
	search: string
	isAddedTab: boolean
	onClearSearch: () => void
	onShowAll: () => void
}

export function ExploreEmptyStateComponent({
	search,
	isAddedTab,
	onClearSearch,
	onShowAll,
}: ExploreEmptyStateProps) {
	const { LL } = useI18nContext()

	const message = search
		? LL.explore.emptySearch()
		: isAddedTab
			? LL.explore.emptyAdded()
			: LL.explore.emptyList()

	return (
		<div className="card-surface py-12 text-center">
			<h2 className="text-sm font-semibold">{LL.explore.emptyTitle()}</h2>
			<p className="mt-1 text-xs text-muted">{message}</p>

			{search ? (
				<button onClick={onClearSearch} className="btn btn-sm mt-4">
					{LL.explore.clearSearch()}
				</button>
			) : (
				isAddedTab && (
					<button onClick={onShowAll} className="btn btn-sm mt-4">
						{LL.explore.showAll()}
					</button>
				)
			)}
		</div>
	)
}
