import { useContext, useEffect, useState } from 'react'
import toast from 'react-hot-toast'
import {
	TbCircleCheckFilled,
	TbNetwork,
	TbRefresh,
	TbSitemap,
	TbWifi,
} from 'react-icons/tb'

import { useI18nContext } from '../../../i18n/i18n-react'
import { settingStore } from '../../app'
import { serversContext } from '../../context/servers.context'
import type { setState } from '../../interfaces/react.interface'
import type { ServersContext } from '../../interfaces/servers-context.interface'
import { cn } from '../../utils/cn'
import { TabNavigation } from '../tab/tab-navigation'
import Modal from './modal'
import { Button } from '../button/button'

interface NetworkInterfaceItem {
	name: string
	type: string
	ip_address?: string
	mac_address?: string
	gateway_ip?: string | null
}

interface Props {
	isOpen: boolean
	setIsOpen: setState<boolean>
	cb?: (val: any) => void
}

type FilterType = 'all' | 'lan' | 'wifi'

export function NetworkOptionsModalComponent(props: Props) {
	const { LL } = useI18nContext()
	const { setNetwork, network } = useContext<ServersContext>(serversContext)
	const [loading, setLoading] = useState<boolean>(true)
	const [interfaces, setInterfaces] = useState<NetworkInterfaceItem[]>([])
	const [activeFilter, setActiveFilter] = useState<FilterType>('all')

	const fetchNetworkInterfaces = async () => {
		setLoading(true)
		try {
			const list: NetworkInterfaceItem[] = await window.os.getInterfaces()
			if (Array.isArray(list)) {
				setInterfaces(list)
			}
		} catch (err) {
			toast.error('Failed to load network interfaces')
		} finally {
			setLoading(false)
		}
	}

	useEffect(() => {
		if (props.isOpen) {
			const current = window.storePreload.get('settings').network_interface
			setNetwork(current)
			fetchNetworkInterfaces()
		}
	}, [props.isOpen])

	const handleSelectInterface = (name: string) => {
		settingStore.network_interface = name
		window.ipc.saveSettings(settingStore).catch(() => {})
		setNetwork(name)
		toast.success(
			`Network interface set to: ${name === 'Auto' ? 'Auto Detect' : name}`
		)
	}

	if (!props.isOpen) return null

	const currentSelected =
		network || window.storePreload.get('settings').network_interface || 'Auto'

	const filteredInterfaces = interfaces.filter((item) => {
		if (activeFilter === 'lan') return item.type === 'Wired'
		if (activeFilter === 'wifi') return item.type === 'Wireless'
		return true
	})

	const lanCount = interfaces.filter((i) => i.type === 'Wired').length
	const wifiCount = interfaces.filter((i) => i.type === 'Wireless').length

	return (
		<Modal
			isOpen={props.isOpen}
			onClose={() => props.setIsOpen(false)}
			title={LL.home.switchNetwork()}
			size="md"
		>
			<div className="flex flex-col gap-3">
				<div className="flex items-center gap-2">
					<TabNavigation
						className="flex-1"
						tabs={[
							{
								id: 'all',
								label: `${LL.home.all()} (${interfaces.length})`,
							},
							{
								id: 'lan',
								label: `${LL.modals.lan()} (${lanCount})`,
								icon: <TbSitemap size={14} />,
							},
							{
								id: 'wifi',
								label: `${LL.modals.wifi()} (${wifiCount})`,
								icon: <TbWifi size={14} />,
							},
						]}
						activeTab={activeFilter}
						onTabClick={setActiveFilter}
					/>

					<button
						type="button"
						onClick={fetchNetworkInterfaces}
						disabled={loading}
						className="icon-btn"
						aria-label={LL.common.refresh()}
						title={LL.common.refresh()}
					>
						<TbRefresh
							size={16}
							className={loading ? 'animate-spin-slow' : ''}
						/>
					</button>
				</div>

				<div className="-me-2 flex h-60 flex-col gap-2 overflow-y-auto pe-2">
					{activeFilter === 'all' && (
						<AdapterOption
							icon={<TbNetwork size={18} />}
							name={LL.preferences.autoAdapter()}
							detail={LL.modals.autoHint()}
							isSelected={currentSelected === 'Auto'}
							onSelect={() => handleSelectInterface('Auto')}
						/>
					)}

					{loading ? (
						<div className="flex flex-1 flex-col items-center justify-center gap-2 text-xs text-muted">
							<span className="loading loading-spinner loading-sm" />
							{LL.toolbox.scanning()}
						</div>
					) : filteredInterfaces.length === 0 ? (
						<div className="flex flex-1 items-center justify-center text-xs text-muted">
							{LL.toolbox.noAdapters()}
						</div>
					) : (
						filteredInterfaces.map((item) => (
							<AdapterOption
								key={item.name}
								icon={
									item.type === 'Wireless' ? (
										<TbWifi size={18} />
									) : (
										<TbSitemap size={18} />
									)
								}
								name={item.name}
								detail={[item.ip_address, item.gateway_ip]
									.filter(Boolean)
									.join(' · ')}
								isConnected={!!item.gateway_ip}
								isSelected={currentSelected === item.name}
								onSelect={() => handleSelectInterface(item.name)}
							/>
						))
					)}
				</div>

				<Button onClick={() => props.setIsOpen(false)} size="md">
					{LL.common.done()}
				</Button>
			</div>
		</Modal>
	)
}

interface AdapterOptionProps {
	icon: React.ReactNode
	name: string
	detail: string
	isConnected?: boolean
	isSelected: boolean
	onSelect: () => void
}

function AdapterOption({
	icon,
	name,
	detail,
	isConnected,
	isSelected,
	onSelect,
}: AdapterOptionProps) {
	const { LL } = useI18nContext()

	return (
		<button
			type="button"
			aria-pressed={isSelected}
			onClick={onSelect}
			className={cn(
				'flex h-14 w-full shrink-0 items-center gap-3 rounded-field border px-3 text-start transition-colors duration-150',
				isSelected
					? 'border-primary bg-primary/10'
					: 'border-line hover:bg-base-200'
			)}
		>
			<span
				className={cn(
					'shrink-0',
					isSelected ? 'text-primary-text' : 'text-muted'
				)}
			>
				{icon}
			</span>

			<span className="min-w-0 flex-1">
				<span className="block truncate text-sm font-medium">{name}</span>
				<span className="flex gap-2 text-xs text-muted">
					{isConnected && (
						<span className="text-success">{LL.common.connected()}</span>
					)}
					<span className="truncate">{detail || LL.toolbox.noIp()}</span>
				</span>
			</span>

			{isSelected && (
				<TbCircleCheckFilled size={18} className="shrink-0 text-primary-text" />
			)}
		</button>
	)
}
