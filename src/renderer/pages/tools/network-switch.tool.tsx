import { useEffect, useState } from 'react'
import { toast } from 'react-hot-toast'
import { TbCheck, TbRefresh, TbSitemap, TbWifi } from 'react-icons/tb'

import { useI18nContext } from '../../../i18n/i18n-react'
import { settingStore } from '../../app'
import { Button } from '../../component/button/button'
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

	return (
		<div className="flex h-full flex-col gap-2">
			<div className="flex items-center justify-between">
				<p className="text-xs text-muted">
					{LL.toolbox.adapters()} ({interfaces.length})
				</p>
				<div className="flex items-center gap-1">
					<Button
						size="xs"
						isPrimary={activeDnsAdapter === 'Auto'}
						className="h-7 px-3"
						onClick={() => handleSetDnsTarget('Auto')}
					>
						{LL.toolbox.autoDetect()}
					</Button>
					<button
						type="button"
						onClick={fetchInterfaces}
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
			</div>

			{loading ? (
				<div className="card-surface flex flex-1 flex-col items-center justify-center gap-2 text-xs text-muted">
					<span className="loading loading-spinner loading-sm" />
					{LL.toolbox.scanning()}
				</div>
			) : interfaces.length === 0 ? (
				<div className="card-surface flex flex-1 items-center justify-center text-xs text-muted">
					{LL.toolbox.noAdapters()}
				</div>
			) : (
				<div className="grid grid-cols-2 gap-2 overflow-y-auto">
					{interfaces.map((item) => {
						const isWireless = item.type === 'Wireless'
						const isDnsTarget = activeDnsAdapter === item.name
						const isEnabled = item.admin_state
							? item.admin_state === 'Enabled'
							: !!item.gateway_ip || !!item.ip_address
						const isConnected =
							item.connection_state === 'Connected' || !!item.gateway_ip

						return (
							<div
								key={item.name}
								className={cn(
									'card-surface min-w-0 p-3',
									isDnsTarget && 'border-primary'
								)}
							>
								<div className="flex items-center gap-3">
									<span className="shrink-0 text-muted">
										{isWireless ? (
											<TbWifi size={18} />
										) : (
											<TbSitemap size={18} />
										)}
									</span>

									<div className="min-w-0 flex-1">
										<h4
											className="truncate text-[13px] font-medium"
											title={item.name}
										>
											{item.name}
										</h4>
										<p
											className={cn(
												'text-xs',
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
										</p>
									</div>

									<ToggleSwitch
										enabled={isEnabled}
										loading={switching === item.name}
										label={item.name}
										onToggle={() =>
											handleToggleInterface(item.name, isEnabled)
										}
									/>
								</div>

								<div className="mt-2 flex h-9 items-end justify-between gap-2 border-t border-line text-xs text-muted">
									<span className="flex h-7 min-w-0 items-center truncate tabular-nums">
										{item.ip_address || LL.toolbox.noIp()}
									</span>

									{isDnsTarget ? (
										<span className="flex h-7 shrink-0 items-center gap-1 font-medium text-primary-text">
											<TbCheck size={14} />
											{LL.toolbox.dnsTarget()}
										</span>
									) : (
										<button
											type="button"
											disabled={!isEnabled}
											onClick={() => handleSetDnsTarget(item.name)}
											className="btn btn-ghost btn-xs -me-2 h-7 shrink-0 font-medium"
										>
											{LL.toolbox.setTarget()}
										</button>
									)}
								</div>
							</div>
						)
					})}
				</div>
			)}
		</div>
	)
}
