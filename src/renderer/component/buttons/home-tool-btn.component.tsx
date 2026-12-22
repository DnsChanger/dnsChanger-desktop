import type { ReactNode } from 'react'

import Tooltip from '../tooltip/toolTip'

interface Props {
	label: string
	disabled?: boolean
	onClick: () => void
	tooltip?: 'left' | 'bottom'
	children: ReactNode
}

/** One of the round-cornered tools beside the server card. */
export function HomeToolButton({
	label,
	disabled,
	onClick,
	tooltip = 'left',
	children,
}: Props) {
	return (
		<Tooltip content={label} position={tooltip}>
			<button
				type="button"
				aria-label={label}
				disabled={disabled}
				onClick={onClick}
				className="flex h-9 w-9 items-center justify-center rounded-xl bg-base-100 text-muted transition-colors duration-150 hover:text-primary disabled:opacity-60"
			>
				{children}
			</button>
		</Tooltip>
	)
}
