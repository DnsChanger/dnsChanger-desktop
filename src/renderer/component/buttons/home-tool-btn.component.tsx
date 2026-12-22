import type { ReactNode } from 'react'

import { useI18nContext } from '../../../i18n/i18n-react'
import Tooltip from '../tooltip/toolTip'

interface Props {
	label: string
	disabled?: boolean
	onClick: () => void
	children: ReactNode
}

/** One of the round-cornered tools beside the server card. */
export function HomeToolButton({ label, disabled, onClick, children }: Props) {
	const { locale } = useI18nContext()

	return (
		<Tooltip content={label} position={locale === 'fa' ? 'right' : 'left'}>
			<button
				type="button"
				aria-label={label}
				disabled={disabled}
				onClick={onClick}
				className="flex h-8 w-9 items-center justify-center rounded-field border border-line bg-base-100 text-muted transition-colors duration-150 hover:border-primary/50 hover:text-primary disabled:opacity-60"
			>
				{children}
			</button>
		</Tooltip>
	)
}
