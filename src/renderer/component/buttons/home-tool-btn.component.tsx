import type { ReactNode } from 'react'

import Tooltip from '../tooltip/toolTip'

interface Props {
	label: string
	disabled?: boolean
	onClick: () => void
	children: ReactNode
}

/** One of the round-cornered tools beside the server card. */
export function HomeToolButton({ label, disabled, onClick, children }: Props) {
	return (
		<Tooltip content={label} position="left">
			<button
				type="button"
				aria-label={label}
				disabled={disabled}
				onClick={onClick}
				className="flex h-9 w-9 items-center justify-center rounded-field border border-line-control bg-base-100 text-base-content transition-colors duration-150 hover:bg-hover disabled:opacity-60"
			>
				{children}
			</button>
		</Tooltip>
	)
}
