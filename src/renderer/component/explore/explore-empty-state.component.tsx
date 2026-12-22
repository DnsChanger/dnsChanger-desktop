import { useI18nContext } from '../../../i18n/i18n-react'

export interface ExploreEmptyStateProps {
	search: string
	onClearSearch: () => void
}

export function ExploreEmptyStateComponent({
	search,
	onClearSearch,
}: ExploreEmptyStateProps) {
	const { LL } = useI18nContext()

	return (
		<div className="card-surface py-12 text-center">
			<h2 className="text-sm font-semibold">{LL.explore.emptyTitle()}</h2>
			<p className="mt-1 text-xs text-muted">
				{search ? LL.explore.emptySearch() : LL.explore.emptyList()}
			</p>

			{search && (
				<button onClick={onClearSearch} className="btn btn-sm mt-4">
					{LL.explore.clearSearch()}
				</button>
			)}
		</div>
	)
}
