import { useContext, useEffect, useState } from 'react'
import { TbCheck, TbCopy, TbRefresh } from 'react-icons/tb'

const icon = '/icons/icon.png'

import { useI18nContext } from '../../../../i18n/i18n-react'
import { serversContext } from '../../../context/servers.context'
import { getPingIcon } from '../../../utils/icons.util'
import { cn } from '../../../utils/cn'
import { connectionState } from '../../../utils/connection'

import { DeleteButtonComponent } from '../../buttons/delete-btn.component'
import { ToggleButtonComponent } from '../../buttons/togglePin-btn.component'

interface Prop {
	loadingCurrentActive: boolean
}

function ServerCardWrapper({ children }: { children: React.ReactNode }) {
	return <div className="card-surface h-52 w-full overflow-hidden">{children}</div>
}

interface InfoTileProps {
	title: string
	children: React.ReactNode
	action?: React.ReactNode
}

function InfoTile({ title, children, action }: InfoTileProps) {
	return (
		<div className="h-17 min-w-0 rounded-xl bg-well px-3 pt-1.5">
			<div className="flex h-7 items-center justify-between text-[11px] text-muted">
				{title}
				{action}
			</div>

			<div className="flex h-5 items-center gap-1.5 text-[13px] font-medium">
				{children}
			</div>
		</div>
	)
}

export function ServerInfoCardComponent({ loadingCurrentActive }: Prop) {
	const servers = useContext(serversContext)

	const { LL } = useI18nContext()

	const [ping, setPing] = useState<number>()

	const [copied, setCopied] = useState(false)

	useEffect(() => {
		if (!copied) return

		const timer = setTimeout(() => {
			setCopied(false)
		}, 1000)

		return () => clearTimeout(timer)
	}, [copied])

	useEffect(() => {
		if (servers.selected) {
			refreshPing()
		}
	}, [servers.selected, servers.currentActive])

	function refreshPing() {
		if (!servers.selected) return

		setPing(undefined)

		window.ipc.ping(servers.selected).then((res) => {
			if (res.success) {
				setPing(res.data.time || -1)
			}
		})
	}

	if (!servers.selected) {
		return (
			<ServerCardWrapper>
				<div className="flex h-full flex-col items-center justify-center gap-4">
					<div className="flex items-center gap-3">
						<img src={icon} alt="" className="h-14 w-14" />

						<div>
							<h2 className="text-lg font-semibold">
								{LL.pages.home.homeTitle()}
							</h2>

							<p className="text-xs text-muted">
								{LL.version()} {import.meta.env.PACKAGE_VERSION}
							</p>
						</div>
					</div>

					{loadingCurrentActive && (
						<div className="flex items-center gap-2 text-xs text-muted">
							<span className="loading loading-spinner loading-xs" />
							{LL.home.findingActive()}
						</div>
					)}
				</div>
			</ServerCardWrapper>
		)
	}

	const state = connectionState(servers.currentActive?.key, servers.selected.key)
	const isConnected = state === 'on'
	const secondAddress = servers.selected.servers?.[1]
	const isWindows = window.os.os === 'win32'
	const network = servers.network === 'Auto' ? LL.common.auto() : servers.network
	const addresses = servers.selected.servers?.join(', ') || ''

	return (
		<ServerCardWrapper>
			<div className="flex h-full flex-col p-4">
				<div className="flex items-center justify-between gap-3">
					<div className="flex min-w-0 items-center gap-3">
						<div className="shrink-0 rounded-xl bg-well p-2">
							<img
								src={`./servers-icon/${servers.selected.avatar}`}
								alt=""
								className="h-8 w-8 rounded-full"
								onError={({ currentTarget }) => {
									currentTarget.onerror = null
									currentTarget.src = './servers-icon/def.png'
								}}
							/>
						</div>

						<div className="min-w-0">
							<p className="truncate text-base font-semibold">
								{servers.selected.name || LL.home.unknownName()}
							</p>

							<p className="text-xs text-muted">{LL.home.publicServer()}</p>
						</div>
					</div>

					<div
						className={cn(
							'flex shrink-0 items-center gap-2 text-xs font-medium',
							isConnected ? 'text-success' : 'text-muted'
						)}
					>
						<span className="h-2 w-2 rounded-full bg-current" />
						{state === 'on' && LL.common.connected()}
						{state === 'off' && LL.common.disconnected()}
						{state === 'other' && LL.home.notActive()}
					</div>
				</div>

				<div className="mt-3 grid grid-cols-[90px_90px_minmax(0,1fr)] gap-2">
					<InfoTile title={isWindows ? LL.home.network() : LL.home.status()}>
						<span className="truncate" title={servers.network}>
							{isWindows ? network : LL.home.ready()}
						</span>
					</InfoTile>

					<InfoTile
						title={LL.home.ping()}
						action={
							<button
								type="button"
								aria-label={LL.common.refresh()}
								title={LL.common.refresh()}
								onClick={refreshPing}
								className="icon-btn -me-1.5"
							>
								<TbRefresh size={14} />
							</button>
						}
					>
						{ping ? (
							<>
								<span dir="ltr">
									{ping === -1
										? LL.common.notAvailable()
										: `${ping} ms`}
								</span>
								{getPingIcon(ping)}
							</>
						) : (
							<span className="truncate text-muted">
								{LL.home.testing()}
							</span>
						)}
					</InfoTile>

					<InfoTile title="DNS">
						<span dir="ltr" className="truncate" title={addresses}>
							{servers.selected.servers[0]}
						</span>

						{copied ? (
							<TbCheck
								size={14}
								className="shrink-0 text-success"
								aria-label={LL.common.copied()}
							/>
						) : (
							<button
								type="button"
								aria-label={LL.home.copyAddresses()}
								title={LL.home.copyAddresses()}
								onClick={() => {
									navigator.clipboard.writeText(addresses)
									setCopied(true)
								}}
								className="icon-btn h-5! w-5!"
							>
								<TbCopy size={14} />
							</button>
						)}
					</InfoTile>
				</div>

				<div className="mt-auto flex items-center justify-between text-xs text-muted">
					<span className="min-w-0 truncate">
						{secondAddress && (
							<>
								{LL.home.secondAddress()}{' '}
								<span dir="ltr">{secondAddress}</span>
							</>
						)}
					</span>
					<div className="-me-1.5 flex items-center gap-1">
						<DeleteButtonComponent />
						<ToggleButtonComponent />
					</div>
				</div>
			</div>
		</ServerCardWrapper>
	)
}
