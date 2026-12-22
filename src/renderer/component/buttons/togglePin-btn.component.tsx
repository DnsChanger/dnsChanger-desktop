import { useContext, useEffect, useState } from 'react'

import { serversContext } from '../../context/servers.context'
import type { ServersContext } from '../../interfaces/servers-context.interface'
import { TbPin, TbPinFilled } from 'react-icons/tb'

import { useI18nContext } from '../../../i18n/i18n-react'
import { cn } from '../../utils/cn'

export function ToggleButtonComponent() {
	const { LL } = useI18nContext()
	const serversStateContext = useContext<ServersContext>(serversContext)
	const server = serversStateContext.selected
	const [isPin, setIsPin] = useState<boolean>()

	useEffect(() => {
		if (serversStateContext.selected) setIsPin(serversStateContext.selected.isPin)
	}, [serversStateContext.selected])

	if (!server) return null

	async function handleClick() {
		if (!server) return
		const res = await window.ipc.togglePinServer(server)
		if (res.success) {
			server.isPin = !server.isPin
			setIsPin(server.isPin)
			serversStateContext.setServers(res.servers)
		}
	}

	const label = isPin ? LL.home.unpinServer() : LL.home.pinServer()

	return (
		<button
			type="button"
			aria-label={label}
			title={label}
			className={cn('icon-btn', isPin && 'text-primary-text')}
			onClick={handleClick}
		>
			{isPin ? <TbPinFilled size={16} /> : <TbPin size={16} />}
		</button>
	)
}
