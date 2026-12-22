import { useState } from 'react'
import { TbCheck, TbCopy, TbPlus, TbTrash } from 'react-icons/tb'
import { FaRegStar, FaStar, FaStarHalfAlt } from 'react-icons/fa'

import { useI18nContext } from '../../../i18n/i18n-react'
import type { Server } from '../../../shared/interfaces/server.interface'
import { cn } from '../../utils/cn'
import { pingColor } from '../../utils/icons.util'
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

	async function toggle() {
		setLoading(true)
		setFailed(false)

		try {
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
		<section className="card-surface flex min-h-0 flex-col gap-2.5 overflow-y-auto p-4">
			<div className="flex items-center gap-3">
				<ServerAvatar avatar={server.avatar} className="h-12 w-12 rounded-xl" />

				<div className="min-w-0">
					<h2 className="truncate text-base font-semibold">
						<bdi>{server.name}</bdi>
					</h2>

					<p className="truncate text-xs text-muted">
						{server.tags.join(' · ')}
					</p>
				</div>
			</div>

			{server.servers.map((address) => (
				<div
					key={address}
					dir="ltr"
					className="flex h-9 shrink-0 items-center justify-between gap-2 rounded-[10px] bg-well ps-3 pe-1.5 text-[13px] font-medium"
				>
					<span className="truncate" title={address}>
						{address}
					</span>

					<button
						type="button"
						className="icon-btn"
						aria-label={LL.explore.copyAddresses()}
						title={LL.explore.copyAddresses()}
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

			<div className="flex justify-between text-xs text-muted">
				{LL.home.ping()}
				<span
					dir="ltr"
					className={cn('font-medium tabular-nums', pingColor(server.ping))}
				>
					{server.ping === -1 ? LL.common.notAvailable() : `${server.ping} ms`}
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

			{failed && <p className="text-xs text-error">{LL.explore.actionFailed()}</p>}

			<button
				type="button"
				onClick={toggle}
				disabled={loading}
				className={cn(
					'mt-auto flex h-9 shrink-0 items-center justify-center gap-1.5 rounded-[10px] text-[13px] font-semibold',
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
