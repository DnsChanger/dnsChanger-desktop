import { useContext, useState } from 'react'
import ReactGA from 'react-ga4'
import { TbLoader2, TbPower } from 'react-icons/tb'

import { useI18nContext } from '../../../i18n/i18n-react'
import { cn } from '../../utils/cn'
import { connectionState } from '../../utils/connection'
import { serversContext } from '../../context/servers.context'
import { appNotif } from '../../notifications/appNotif'

export function ConnectButtonComponent() {
	const { LL } = useI18nContext()
	const servers = useContext(serversContext)

	const [loading, setLoading] = useState(false)

	const state = connectionState(servers.currentActive?.key, servers.selected?.key)
	const isConnected = state === 'on'

	const statusText = loading
		? isConnected
			? LL.disconnecting()
			: LL.connecting()
		: {
				on: LL.common.connected(),
				off: LL.common.disconnected(),
				other: LL.home.switchServer(),
			}[state]

	async function handleClick() {
		if (loading) return

		if (!servers.selected) {
			appNotif('Error', 'Please select a server first.')
			return
		}

		setLoading(true)

		try {
			if (isConnected) {
				const response = await window.ipc.clearDns()

				if (!response.success) {
					window.ipc.dialogError('Error', response.message)
					return
				}

				servers.setCurrentActive(null)
				window.ipc.notif(response.message)
			} else {
				const response = await window.ipc.setDns(servers.selected)

				if (!response.success) {
					window.ipc.dialogError('Error', response.message)
					return
				}

				servers.setCurrentActive(servers.selected)
				window.ipc.notif(response.message)

				ReactGA.event({
					category: 'User',
					action: 'CONNECTED',
					label: servers.selected.name,
					value: 1,
				})
			}
		} finally {
			setLoading(false)
		}
	}

	return (
		<div className="flex flex-col items-center justify-center pt-10 text-center">
			<button
				type="button"
				onClick={handleClick}
				disabled={loading}
				aria-label={statusText}
				data-on={isConnected}
				className="power flex h-32 w-32 items-center justify-center rounded-full transition-colors duration-200 active:scale-97 disabled:pointer-events-none"
			>
				{loading ? (
					<TbLoader2
						size={56}
						strokeWidth={1.5}
						className={cn(
							'animate-spin-slow',
							!isConnected && 'text-primary-text'
						)}
					/>
				) : (
					<TbPower size={56} strokeWidth={1.5} />
				)}
			</button>

			<p
				className={cn(
					'mt-6 w-42 min-w-42 truncate text-lg font-semibold',
					loading
						? isConnected
							? 'text-muted'
							: 'text-primary-text'
						: isConnected
							? 'text-success'
							: 'text-muted'
				)}
			>
				{statusText}
			</p>

			{state === 'other' && !loading && (
				<p className="mt-1 flex w-42 items-center justify-center gap-1.5 text-xs text-muted">
					<span className="h-2 w-2 shrink-0 rounded-full bg-success" />
					<span className="truncate">
						{LL.home.activeServer({
							name: servers.currentActive?.name ?? '',
						})}
					</span>
				</p>
			)}
		</div>
	)
}
