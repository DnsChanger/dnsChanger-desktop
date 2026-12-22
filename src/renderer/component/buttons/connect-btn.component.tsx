import { useContext, useMemo, useState } from 'react'
import ReactGA from 'react-ga4'
import { TbLoader2, TbPower } from 'react-icons/tb'

import { useI18nContext } from '../../../i18n/i18n-react'
import { cn } from '../../utils/cn'
import { serversContext } from '../../context/servers.context'
import { appNotif } from '../../notifications/appNotif'

export function ConnectButtonComponent() {
	const { LL } = useI18nContext()
	const servers = useContext(serversContext)

	const [loading, setLoading] = useState(false)

	const isConnected = useMemo(
		() =>
			!!servers.currentActive &&
			servers.currentActive.key === servers.selected?.key,
		[servers.currentActive, servers.selected]
	)

	const statusText = loading
		? isConnected
			? LL.disconnecting()
			: LL.connecting()
		: isConnected
			? LL.common.connected()
			: LL.common.disconnected()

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
				data-on={isConnected && !loading}
				className="power flex h-32 w-32 items-center justify-center rounded-full transition-colors duration-200 active:scale-97 disabled:pointer-events-none"
			>
				{loading ? (
					<TbLoader2
						size={56}
						strokeWidth={1.5}
						className="animate-spin-slow"
					/>
				) : (
					<TbPower size={56} strokeWidth={1.5} />
				)}
			</button>

			<p
				className={cn(
					'mt-6 w-42 min-w-42 truncate text-lg font-semibold',
					isConnected && !loading ? 'text-success' : 'text-muted'
				)}
			>
				{statusText}
			</p>
		</div>
	)
}
