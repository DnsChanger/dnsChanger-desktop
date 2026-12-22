import type { ReactNode } from 'react'

import { cn } from '../../utils/cn'

interface TooltipProps {
	children: ReactNode
	content: string | null
	position?: 'left' | 'right' | 'bottom'
}

const positions = {
	left: 'tooltip-left',
	right: 'tooltip-right',
	bottom: 'tooltip-bottom',
}

const Tooltip = ({ children, content, position = 'left' }: TooltipProps) => {
	return (
		<div className={cn('tooltip', positions[position])} data-tip={content}>
			{children}
		</div>
	)
}

export default Tooltip
