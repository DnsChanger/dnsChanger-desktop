import { useState } from 'react'
import { TbCheck, TbCopy, TbPlus, TbTrash } from 'react-icons/tb'
import { FaRegStar, FaStar, FaStarHalfAlt } from 'react-icons/fa'

import { useI18nContext } from '../../../i18n/i18n-react'
import type { Server } from '../../../shared/interfaces/server.interface'
import { cn } from '../../utils/cn'
import { pingColor } from '../../utils/icons.util'
import { tagLabel } from '../../utils/tag-label'
import { ConfirmationModal } from '../modals/confirmation-modal'
import { ServerAvatar } from './server-avatar.component'

interface Props {
	server: Server
	isAdded: boolean
	onChange: (installed: Server[]) => void
}

export function ServerDetailComponent({ server, isAdded, onChange }: Props) {
	const { LL } = useI18nContext()
	const [loading, setLoading] = useState(false)
	const [failed, setFailed] = useState(false)
	const [copied, setCopied] = useState<string>()
	const [confirming, setConfirming] = useState(false)
	const [isActive, setIsActive] = useState(false)
	const tags = server.tags.map((tag) => tagLabel(LL, tag)).join(' · ')

	/** A custom server cannot be found here again once it is gone, so that one asks. */
	function handleClick() {
		if (isAdded && server.custom) {
			setConfirming(true)

			return
		}

		toggle()
	}

	async function toggle() {
		setConfirming(false)
		setLoading(true)
		setFailed(false)
		setIsActive(false)

		try {
			if (isAdded) {
				const active = await window.ipc.getCurrentActive()

				if (active.server?.key === server.key) {
					setIsActive(true)

					return
				}
			}

			const response = isAdded
				? await window.ipc.deleteDns(server)
				: await window.ipc.addDns(server)

			if (response.success) {
				onChange(response.servers || [])
			} else {
				setFailed(true)
			}
		} catch {
			setFailed(true)
		} finally {
			setLoading(false)
		}
	}

	function copy(address: string) {
		navigator.clipboard.writeText(address)
		setCopied(address)
		setTimeout(() => setCopied(undefined), 1500)
	}

	return (
		<section className="card-surface flex min-h-0 flex-col gap-2 p-3">
			{/* Only this part scrolls: the button below is always in reach. */}
			<div className="flex min-h-0 flex-1 flex-col gap-2 overflow-y-auto">
				<div className="flex shrink-0 items-center gap-3">
					<ServerAvatar
						avatar={server.avatar}
						className="h-10 w-10 rounded-xl"
					/>

					<div className="min-w-0">
						<h2
							dir="auto"
							title={server.name}
							className="truncate text-base font-semibold [[dir=rtl]_&]:text-right"
						>
							{server.name}
						</h2>

						<p className="truncate text-xs text-muted" title={tags}>
							{tags}
						</p>
					</div>
				</div>

				{server.servers.map((address) => (
					<div
						key={address}
						dir="ltr"
						className="flex h-8 shrink-0 items-center justify-between gap-2 rounded-[10px] bg-well ps-3 pe-1.5 text-[13px] font-medium"
					>
						<span className="truncate" title={address}>
							{address}
						</span>

						<button
							type="button"
							className="icon-btn"
							aria-label={LL.explore.copyAddress()}
							title={LL.explore.copyAddress()}
							onClick={() => copy(address)}
						>
							{copied === address ? (
								<TbCheck size={15} className="text-success" />
							) : (
								<TbCopy size={15} />
							)}
						</button>
					</div>
				))}

				{server.servers.length > 1 && (
					<button
						type="button"
						onClick={() => copy(server.servers.join(', '))}
						className="flex shrink-0 items-center gap-1.5 self-end text-xs text-muted hover:text-base-content"
					>
						{copied === server.servers.join(', ') ? (
							<TbCheck size={14} className="text-success" />
						) : (
							<TbCopy size={14} />
						)}
						{LL.explore.copyAddresses()}
					</button>
				)}

				<div className="flex justify-between text-xs text-muted">
					{LL.home.ping()}
					<span
						dir="ltr"
						className={cn('font-medium tabular-nums', pingColor(server.ping))}
					>
						{server.ping === -1
							? LL.common.notAvailable()
							: `${server.ping} ms`}
					</span>
				</div>

				<div className="flex justify-between text-xs text-muted">
					{LL.explore.rating()}
					{server.rate ? (
						<Rating value={server.rate} />
					) : (
						<span>{LL.explore.notRated()}</span>
					)}
				</div>
			</div>

			{failed && <p className="text-xs text-error">{LL.explore.actionFailed()}</p>}

			{isActive && (
				<p className="text-xs text-error">{LL.explore.removeActive()}</p>
			)}

			<button
				type="button"
				onClick={handleClick}
				disabled={loading}
				className={cn(
					'flex h-9 shrink-0 items-center justify-center gap-1.5 rounded-[10px] text-[13px] font-semibold',
					isAdded ? 'bg-well text-error' : 'bg-primary text-primary-content'
				)}
			>
				{loading ? (
					<span className="loading loading-spinner loading-xs" />
				) : isAdded ? (
					<TbTrash size={15} />
				) : (
					<TbPlus size={15} />
				)}
				{isAdded ? LL.explore.removeFromList() : LL.explore.addToList()}
			</button>

			<ConfirmationModal
				isOpen={confirming}
				onClose={() => setConfirming(false)}
				onConfirm={toggle}
				title={LL.modals.deleteTitle({ name: server.name })}
				message={LL.modals.deleteMessage()}
				confirmText={LL.common.remove()}
			/>
		</section>
	)
}

/** `value` is out of ten and shown on five stars. */
function Rating({ value }: { value: number }) {
	const stars = value / 2

	return (
		<span className="flex items-center gap-0.5">
			{[0, 1, 2, 3, 4].map((index) => {
				if (stars >= index + 1) {
					return <FaStar key={index} className="text-warning" size={11} />
				}

				if (stars >= index + 0.5) {
					return (
						<FaStarHalfAlt
							key={index}
							className="text-warning rtl:-scale-x-100"
							size={11}
						/>
					)
				}

				return (
					<FaRegStar key={index} className="text-base-content/25" size={11} />
				)
			})}
		</span>
	)
}
