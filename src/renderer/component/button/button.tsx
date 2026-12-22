import type React from 'react'

import { cn } from '../../utils/cn'

interface ButtonProps {
	onClick?: () => void
	disabled?: boolean
	className?: string
	loading?: boolean
	type?: 'button' | 'submit' | 'reset'
	children?: React.ReactNode
	isPrimary?: boolean
	size: 'xs' | 'sm' | 'md' | 'lg' | 'xl'
	label?: string
}

const sizes: Record<ButtonProps['size'], string> = {
	xs: 'btn-xs',
	sm: 'btn-sm',
	md: 'btn-md',
	lg: 'btn-lg',
	xl: 'btn-xl',
}

export function Button(prop: ButtonProps) {
	return (
		<button
			type={prop.type || 'button'}
			onClick={prop.onClick}
			disabled={prop.disabled}
			aria-label={prop.label}
			className={cn(
				'btn font-medium active:translate-y-0!',
				sizes[prop.size],
				prop.isPrimary && 'btn-primary',
				prop.className
			)}
		>
			{prop.loading ? (
				<span className="loading loading-spinner loading-xs" />
			) : (
				prop.children
			)}
		</button>
	)
}
