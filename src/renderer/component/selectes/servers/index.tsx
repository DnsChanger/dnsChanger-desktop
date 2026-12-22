import { useContext } from 'react'
import { useI18nContext } from '../../../../i18n/i18n-react'
import type { TranslationFunctions } from '../../../../i18n/i18n-types'
import type { ServerStore } from '../../../../shared/interfaces/server.interface'
import { serversContext } from '../../../context/servers.context'
import type { ServersContext } from '../../../interfaces/servers-context.interface'

export function ServersListSelectComponent() {
	const { LL } = useI18nContext()
	const serversStateContext = useContext(serversContext)
	const selectedDef =
		serversStateContext.selected?.key === 'unknown' || !serversStateContext.selected
	function onChange(key: string) {
		const server = serversStateContext.servers.find((ser) => ser.key === key)
		serversStateContext.setSelected(server)
	}

	return (
		<select
			aria-label={LL.home.pickServer()}
			className="select w-full cursor-pointer rounded-[14px] border-transparent bg-base-100 font-medium shadow-none"
			onChange={(data) => onChange(data.target.value)}
		>
			<option value={'default'} selected={selectedDef} disabled={true}>
				{LL.home.pickServer()}
			</option>
			{servers(serversStateContext, LL)}
		</select>
	)
}

function servers(serversStateContext: ServersContext, LL: TranslationFunctions): any {
	const pinsServers = serversStateContext.servers.filter((ser) => ser.isPin)

	const renderServer = (server: ServerStore) => {
		const isConnect = serversStateContext.currentActive?.key === server.key
		return (
			<option
				key={server.key}
				value={server.key}
				selected={server.key === serversStateContext.selected?.key}
			>
				{server.name}
				{isConnect ? (
					<div className="w-2 h-2 rounded-full bg-success animate-pulse" />
				) : (
					''
				)}
			</option>
		)
	}

	const pins = pinsServers.map(renderServer)

	if (pins.length > 0) {
		pins.unshift(
			<option
				key=""
				value=""
				disabled={true}
				className="bg-base-200 text-center text-muted"
			>
				{LL.home.pinned()}
			</option>
		)
	}

	const allServers = serversStateContext.servers.filter((ser) => !ser.isPin)
	const all = allServers.map(renderServer)
	all.unshift(
		<option
			key=""
			value=""
			disabled={true}
			className="bg-base-200 text-center text-muted"
		>
			{LL.home.all()}
		</option>
	)

	return [...pins, ...all]
}
