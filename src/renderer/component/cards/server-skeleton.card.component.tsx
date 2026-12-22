export function ServerCardSkeletonComponent() {
	return (
		<div className="card-surface flex items-center gap-3 p-3.5">
			<div className="skeleton h-11 w-11 shrink-0 rounded-field bg-base-200" />

			<div className="min-w-0 flex-1">
				<div className="flex h-7 items-center justify-between">
					<div className="skeleton h-3.5 w-36 bg-base-200" />
					<div className="skeleton h-3.5 w-14 bg-base-200" />
				</div>

				<div className="mt-2 flex h-9 items-center justify-between border-t border-line pt-2">
					<div className="skeleton h-3 w-20 bg-base-200" />
					<div className="skeleton h-7 w-20 bg-base-200" />
				</div>
			</div>
		</div>
	)
}

export { ServerCardSkeletonComponent as ServerCardSkeleton }
