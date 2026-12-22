import type { ReactNode } from 'react'

import { useI18nContext } from '../../../i18n/i18n-react'
import { Button } from '../button/button'
import Modal from './modal'

interface ConfirmationModalProps {
	isOpen: boolean
	onClose: () => void
	onConfirm: () => void
	title?: string
	message?: ReactNode
	confirmText?: ReactNode
	cancelText?: string
	variant?: 'danger' | 'warning' | 'info'
	isLoading?: boolean
	direction?: 'rtl' | 'ltr'
}

const confirmStyles = {
	danger: 'btn-error',
	warning: 'btn-warning',
	info: 'btn-primary',
}

export function ConfirmationModal({
	isOpen,
	onClose,
	onConfirm,
	title,
	message,
	confirmText,
	cancelText,
	variant = 'danger',
	isLoading = false,
	direction,
}: ConfirmationModalProps) {
	const { LL } = useI18nContext()

	const handleConfirm = () => {
		if (!isLoading) onConfirm()
	}

	const handleCancel = () => {
		if (!isLoading) onClose()
	}

	return (
		<Modal
			isOpen={isOpen}
			onClose={handleCancel}
			size="sm"
			direction={direction}
			closeOnBackdropClick={!isLoading}
			showCloseButton={!isLoading}
			title={title ?? LL.modals.confirmTitle()}
		>
			<div className="text-sm text-muted">
				{message ?? LL.modals.confirmMessage()}
			</div>

			<div className="mt-5 grid grid-cols-2 gap-2">
				<Button onClick={handleCancel} size="sm" disabled={isLoading}>
					{cancelText ?? LL.common.cancel()}
				</Button>
				<Button
					onClick={handleConfirm}
					size="sm"
					disabled={isLoading}
					loading={isLoading}
					className={confirmStyles[variant]}
				>
					{confirmText ?? LL.common.confirm()}
				</Button>
			</div>
		</Modal>
	)
}
