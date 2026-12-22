import { useEffect, useState } from 'react'
import { toast } from 'react-hot-toast'
import { TbArrowsExchange, TbCheck, TbRefresh, TbSitemap, TbWifi } from 'react-icons/tb'

import { useI18nContext } from '../../../i18n/i18n-react'
import { settingStore } from '../../app'
import { cn } from '../../utils/cn'
import { ToggleSwitch } from '../../component/toggle/toggle-switch.component'

interface NetworkInterfaceItem {
	name: string
	type: string
	ip_address?: string
	mac_address?: string
	gateway_ip?: string | null
	admin_state?: 'Enabled' | 'Disabled'
	connection_state?: 'Connected' | 'Disconnected'
}

export function NetworkSwitchTool() {
	const { LL } = useI18nContext()
	const [interfaces, setInterfaces] = useState<NetworkInterfaceItem[]>([])
	const [loading, setLoading] = useState<boolean>(true)
	const [switching, setSwitching] = useState<string | null>(null)
	const [activeDnsAdapter, setActiveDnsAdapter] = useState<string>(
		window.storePreload.get('settings')?.network_interface || 'Auto'
	)

	const fetchInterfaces = async () => {
		setLoading(true)
		try {
			const list: NetworkInterfaceItem[] = await window.os.getInterfaces()
			if (Array.isArray(list)) {
				setInterfaces(list)
			}
		} catch (err) {
			toast.error('Failed to retrieve network interfaces')
		} finally {
			setLoading(false)
		}
	}

	useEffect(() => {
		fetchInterfaces()
	}, [])

	const handleToggleInterface = async (name: string, currentEnabled: boolean) => {
		setSwitching(name)
		try {
			const res = await window.ipc.setInterfaceStatus(name, !currentEnabled)
			if (res?.success) {
				toast.success(`${name} ${!currentEnabled ? 'enabled' : 'disabled'}`)
				await fetchInterfaces()
			} else {
				toast.error(res?.message || `Failed to change ${name} state`)
			}
		} catch (err: any) {
			toast.error(err?.message || `Failed to change ${name} state`)
		} finally {
			setSwitching(null)
		}
	}

	const handleSetDnsTarget = (name: string) => {
		settingStore.network_interface = name
		window.ipc.saveSettings(settingStore).catch(() => {})
		setActiveDnsAdapter(name)
		toast.success(`DNS Target: ${name === 'Auto' ? 'Auto' : name}`)
	}

	const targetChip = (name: string, disabled = false) => {
		const isTarget = activeDnsAdapter === name

		return (
			<button
				type="button"
				aria-pressed={isTarget}
				disabled={disabled}
				onClick={() => handleSetDnsTarget(name)}
				className={cn(
					'flex h-7 shrink-0 items-center gap-1 rounded-lg px-2.5 text-xs font-medium transition-colors disabled:opacity-40',
					isTarget
						? 'bg-primary/12 text-primary-text'
						: 'bg-well text-muted enabled:hover:text-base-content'
				)}
			>
				{isTarget && <TbCheck size={14} />}
				{isTarget ? LL.toolbox.dnsTarget() : LL.toolbox.setTarget()}
			</button>
		)
	}

	return (
		<div className="flex min-h-0 flex-1 flex-col gap-2">
			<div className="flex h-8 shrink-0 items-center justify-between">
				<p className="text-xs text-muted">
					{LL.toolbox.adapters()} ({interfaces.length})
				</p>
				<button
					type="button"
					onClick={fetchInterfaces}
					disabled={loading}
					className="icon-btn"
					aria-label={LL.common.refresh()}
					title={LL.common.refresh()}
				>
					<TbRefresh size={16} className={loading ? 'animate-spin-slow' : ''} />
				</button>
			</div>

			<ul className="card-surface min-h-0 flex-1 divide-y divide-line overflow-y-auto px-3">
				<li className="flex h-13 items-center gap-2.5">
					<TbArrowsExchange size={18} className="shrink-0 text-muted" />
					<div className="min-w-0 flex-1">
						<h4 className="truncate text-[13px] font-semibold">
							{LL.toolbox.autoDetect()}
						</h4>
						<p className="truncate text-xs text-muted">
							{LL.toolbox.autoDetectHint()}
						</p>
					</div>
					{targetChip('Auto')}
					<span className="w-10 shrink-0" />
				</li>

				{loading && (
					<li className="flex h-13 items-center justify-center gap-2 text-xs text-muted">
						<span className="loading loading-spinner loading-sm" />
						{LL.toolbox.scanning()}
					</li>
				)}

				{!loading && interfaces.length === 0 && (
					<li className="flex h-13 items-center justify-center text-xs text-muted">
						{LL.toolbox.noAdapters()}
					</li>
				)}

				{!loading &&
					interfaces.map((item) => {
						const Icon = item.type === 'Wireless' ? TbWifi : TbSitemap

						const isEnabled = item.admin_state
							? item.admin_state === 'Enabled'
							: !!item.gateway_ip || !!item.ip_address

						const isConnected =
							item.connection_state === 'Connected' || !!item.gateway_ip

						return (
							<li
								key={item.name}
								className="flex h-13 items-center gap-2.5"
							>
								<Icon size={18} className="shrink-0 text-muted" />

								<div className="min-w-0 flex-1">
									<h4
										className="truncate text-[13px] font-semibold"
										title={item.name}
									>
										<bdi>{item.name}</bdi>
									</h4>
									<p
										className={cn(
											'truncate text-xs',
											isEnabled && isConnected
												? 'text-success'
												: 'text-muted'
										)}
									>
										{!isEnabled
											? LL.common.disabled()
											: isConnected
												? LL.common.connected()
												: LL.common.disconnected()}
										{isEnabled && item.ip_address && (
											<>
												{' · '}
												<bdi dir="ltr">{item.ip_address}</bdi>
											</>
										)}
									</p>
								</div>

								{(isEnabled || activeDnsAdapter === item.name) &&
									targetChip(item.name, !isEnabled)}

								<ToggleSwitch
									enabled={isEnabled}
									loading={switching === item.name}
									label={item.name}
									onToggle={() =>
										handleToggleInterface(item.name, isEnabled)
									}
								/>
							</li>
						)
					})}
			</ul>
		</div>
	)
}
