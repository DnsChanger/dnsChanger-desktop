import { cn } from '../../utils/cn'

interface ToggleSwitchProps {
	enabled: boolean
	disabled?: boolean
	loading?: boolean
	label?: string
	onToggle: () => void
}

export const ToggleSwitch = ({
	enabled,
	disabled = false,
	loading = false,
	label,
	onToggle,
}: ToggleSwitchProps) => {
	return (
		<button
			type="button"
			role="switch"
			aria-checked={enabled}
			aria-label={label}
			disabled={disabled || loading}
			onClick={onToggle}
			className={cn(
				'relative h-6 w-10 shrink-0 rounded-full transition-colors duration-200 disabled:cursor-not-allowed disabled:opacity-60',
				enabled ? 'bg-primary' : 'bg-base-content/25'
			)}
		>
			<span
				className={cn(
					'absolute top-1 start-1 h-4 w-4 rounded-full bg-white transition-transform duration-200 ease-out',
					enabled && 'translate-x-4 rtl:-translate-x-4',
					loading && 'animate-pulse'
				)}
			/>
		</button>
	)
}
