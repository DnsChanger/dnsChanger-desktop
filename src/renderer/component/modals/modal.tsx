import React, { type ReactNode, useEffect, useRef } from 'react'
import { createPortal } from 'react-dom'
import { TbX } from 'react-icons/tb'

import { useI18nContext } from '../../../i18n/i18n-react'
import { cn } from '../../utils/cn'

type ModalProps = {
	isOpen: boolean
	onClose: () => void
	title?: React.ReactNode
	size?: 'sm' | 'md' | 'lg' | 'xl' | 'full'
	children: ReactNode
	direction?: 'rtl' | 'ltr'
	closeOnBackdropClick?: boolean
	showCloseButton?: boolean
	className?: string
}

const sizeClasses = {
	sm: 'max-w-sm max-h-[86vh]',
	md: 'max-w-md max-h-[86vh]',
	lg: 'max-w-lg max-h-[86vh]',
	xl: 'max-w-4xl max-h-[86vh]',
	full: 'max-w-[95vw] max-h-[95vh]',
} as const

export default function Modal({
	isOpen,
	onClose,
	title,
	size = 'md',
	children,
	closeOnBackdropClick = true,
	direction,
	showCloseButton = true,
	className = '',
}: ModalProps) {
	const { LL, locale } = useI18nContext()
	const dialogRef = useRef<HTMLDialogElement>(null)

	useEffect(() => {
		if (isOpen) {
			dialogRef.current?.showModal()
		} else {
			dialogRef.current?.close()
		}
	}, [isOpen])

	const handleBackdropClick = (e: React.MouseEvent<HTMLDialogElement>) => {
		if (!closeOnBackdropClick) return
		const rect = dialogRef.current?.getBoundingClientRect()
		if (!rect) return
		const isClickOutside =
			e.clientX < rect.left ||
			e.clientX > rect.right ||
			e.clientY < rect.top ||
			e.clientY > rect.bottom
		if (isClickOutside) {
			onClose()
		}
	}

	const handleCancel = (e: React.SyntheticEvent<HTMLDialogElement>) => {
		e.preventDefault()
		onClose()
	}

	return createPortal(
		<dialog
			ref={dialogRef}
			dir={direction ?? (locale === 'fa' ? 'rtl' : 'ltr')}
			onCancel={handleCancel}
			onClick={handleBackdropClick}
			className="modal text-base-content"
		>
			<div
				className={cn(
					'modal-box flex flex-col overflow-hidden border border-line p-0 shadow-none',
					sizeClasses[size],
					className
				)}
			>
				{(title || showCloseButton) && (
					<div className="flex shrink-0 items-center justify-between gap-3 px-4 pt-3 pb-2">
						<h3 className="text-base font-semibold">{title}</h3>
						{showCloseButton && (
							<button
								type="button"
								onClick={onClose}
								className="icon-btn -me-1"
								aria-label={LL.common.close()}
							>
								<TbX size={18} />
							</button>
						)}
					</div>
				)}
				<div className="min-h-0 overflow-x-hidden overflow-y-auto px-4 pb-4">
					{children}
				</div>
			</div>
		</dialog>,
		document.body
	)
}
