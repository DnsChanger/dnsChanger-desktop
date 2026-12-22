import type React from 'react'
import { useId } from 'react'
import { motion } from 'framer-motion'

import { cn } from '../../utils/cn'

interface TabItem<T> {
	id: T
	label: string
	icon?: React.ReactNode
}

interface TabNavigationProps<T> {
	tabs: TabItem<T>[]
	activeTab: T | null
	onTabClick: (tab: T) => void
	className?: string
}

/** A segmented control: equal parts, the chosen one raised. */
export const TabNavigation = <T extends string>({
	tabs,
	activeTab,
	onTabClick,
	className,
}: TabNavigationProps<T>) => {
	const uniqueId = useId()

	return (
		<div className={cn('flex gap-1 rounded-field bg-base-200 p-1', className)}>
			{tabs.map((tab) => {
				const isActive = activeTab === tab.id

				return (
					<button
						key={tab.id}
						type="button"
						aria-pressed={isActive}
						onClick={() => onTabClick(tab.id)}
						className={cn(
							'relative isolate flex h-8 min-w-0 flex-1 items-center justify-center gap-1.5 rounded-selector px-2 text-xs font-medium transition-colors duration-150',
							isActive
								? 'text-primary-content'
								: 'text-muted hover:text-base-content'
						)}
					>
						{isActive && (
							<motion.span
								layoutId={`active-tab-${uniqueId}`}
								className="absolute inset-0 -z-10 rounded-selector bg-primary"
								transition={{ duration: 0.18, ease: 'easeOut' }}
							/>
						)}
						{tab.icon}
						<span className="truncate">{tab.label}</span>
					</button>
				)
			})}
		</div>
	)
}
