import { useEffect, useState } from 'react'
import { TbCheck, TbCopy, TbDots, TbPlus, TbTrash } from 'react-icons/tb'
import { FaRegStar, FaStar, FaStarHalfAlt } from 'react-icons/fa'

import { useI18nContext } from '../../../i18n/i18n-react'
import type { Server } from '../../../shared/interfaces/server.interface'
import { cn } from '../../utils/cn'
import { getPingIcon } from '../../utils/icons.util'

export interface ServerCardProps {
	server: Server
	storeServers: Server[]
	setStoreServers: React.Dispatch<React.SetStateAction<Server[]>>
}

export function ServerCardComponent({
	server,
	storeServers,
	setStoreServers,
}: ServerCardProps) {
	const { LL } = useI18nContext()
	const { avatar, name, key, tags, servers, rate, ping } = server

	const [menuOpen, setMenuOpen] = useState(false)
	const [actionLoading, setActionLoading] = useState(false)
	const [actionError, setActionError] = useState(false)
	const [copied, setCopied] = useState(false)

	const isInstalled = storeServers.some((item) => item.key === key)

	useEffect(() => {
		if (!menuOpen) return

		function handleKey(e: KeyboardEvent) {
			if (e.key === 'Escape') setMenuOpen(false)
		}

		window.addEventListener('keydown', handleKey)
		return () => window.removeEventListener('keydown', handleKey)
	}, [menuOpen])

	async function addHandler() {
		setActionLoading(true)
		setActionError(false)

		try {
			const response = await window.ipc.addDns(server)
			if (response.success) {
				setStoreServers(response.servers || [])
			} else {
				setActionError(true)
			}
		} catch {
			setActionError(true)
		} finally {
			setActionLoading(false)
		}
	}

	async function deleteHandler() {
		setActionLoading(true)
		setActionError(false)

		try {
			const response = await window.ipc.deleteDns(server)
			if (response.success) {
				setStoreServers(response.servers || [])
			} else {
				setActionError(true)
			}
		} catch {
			setActionError(true)
		} finally {
			setActionLoading(false)
		}
	}

	function copyHandler() {
		navigator.clipboard.writeText(servers.join(', '))
		setCopied(true)
		setTimeout(() => setCopied(false), 1500)
	}

	const rating = <Rating value={rate} />

	return (
		<div className="card-surface relative transition-colors duration-150 hover:border-primary/50">
			<div className="flex items-center gap-3 p-3.5">
				<div className="flex h-11 w-11 shrink-0 items-center justify-center overflow-hidden rounded-field bg-base-200">
					<img
						src={`./servers-icon/${avatar}`}
						alt=""
						className="h-full w-full object-cover"
						onError={({ currentTarget }) => {
							currentTarget.onerror = null
							currentTarget.src = './servers-icon/def.png'
						}}
					/>
				</div>

				<div className="min-w-0 flex-1">
					<div className="flex h-7 items-center gap-2">
						<h3 className="truncate text-sm font-semibold">{name}</h3>

						<div className="flex shrink-0 gap-1">
							{tags.slice(0, 3).map((tag: string) => (
								<span key={tag} className={tagStyle}>
									{tag}
								</span>
							))}
							{tags.length > 3 && (
								<span className={tagStyle} dir="ltr">
									+{tags.length - 3}
								</span>
							)}
						</div>

						<div className="ms-auto flex shrink-0 items-center gap-1.5 text-xs text-muted">
							{getPingIcon(ping)}
							<span dir="ltr" className="tabular-nums">
								{ping === -1 ? LL.common.notAvailable() : `${ping} ms`}
							</span>
						</div>

						<button
							onClick={() => setMenuOpen(!menuOpen)}
							className="icon-btn -me-1.5"
							aria-label={LL.common.more()}
							aria-expanded={menuOpen}
							data-more
						>
							<TbDots size={18} />
						</button>
					</div>

					<div className="mt-2 flex items-center justify-between border-t border-line pt-2">
						<div className="flex items-center gap-2">
							{rating}
							{actionError && (
								<span className="text-xs text-error">
									{LL.explore.actionFailed()}
								</span>
							)}
						</div>

						<button
							onClick={isInstalled ? deleteHandler : addHandler}
							disabled={actionLoading}
							className={cn(
								'btn btn-xs h-7 min-w-20 gap-1 px-3 font-medium',
								isInstalled
									? 'btn-ghost text-error hover:border-transparent hover:bg-error/12'
									: 'btn-primary'
							)}
						>
							{actionLoading ? (
								<span className="loading loading-spinner loading-xs" />
							) : isInstalled ? (
								<TbTrash size={14} />
							) : (
								<TbPlus size={14} />
							)}
							{isInstalled ? LL.common.remove() : LL.buttons.add()}
						</button>
					</div>
				</div>
			</div>

			{menuOpen && (
				<>
					<div
						className="fixed inset-0 z-10"
						onClick={() => setMenuOpen(false)}
					/>
					<div className="card-surface absolute end-3 top-12 z-20 w-60 p-2 text-xs shadow-lg shadow-black/10">
						<button
							onClick={copyHandler}
							className="flex h-8 w-full items-center gap-2 rounded-selector px-2 font-medium transition-colors hover:bg-base-200"
						>
							{copied ? (
								<TbCheck size={16} className="text-success" />
							) : (
								<TbCopy size={16} className="text-muted" />
							)}
							{copied ? LL.common.copied() : LL.explore.copyAddresses()}
						</button>

						<div className="mt-1 rounded-field bg-base-200 px-3 py-2">
							<div className="text-muted">{LL.explore.addresses()}</div>
							{servers.map((address: string) => (
								<div key={address} className="mt-1 truncate font-medium">
									<bdi dir="ltr">{address}</bdi>
								</div>
							))}
						</div>

						<div className="flex items-center justify-between px-2 pt-2 pb-1 text-muted">
							{LL.explore.rating()}
							<div className="flex items-center gap-1.5">
								{rating}
								<span className="tabular-nums">
									{(rate / 2).toFixed(1)}
								</span>
							</div>
						</div>
					</div>
				</>
			)}
		</div>
	)
}

const tagStyle =
	'whitespace-nowrap rounded-selector bg-base-200 px-1.5 py-0.5 text-[11px] font-medium text-muted'

/** `value` is out of ten and shown on five stars. */
function Rating({ value }: { value: number }) {
	const stars = value / 2

	return (
		<div className="flex items-center gap-0.5">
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
		</div>
	)
}

export { ServerCardComponent as ServerCard }
