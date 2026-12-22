import { type KeyboardEvent, useEffect, useRef } from 'react'
import { TbCheck } from 'react-icons/tb'

import { useI18nContext } from '../../../i18n/i18n-react'
import type { Server } from '../../../shared/interfaces/server.interface'
import { cn } from '../../utils/cn'
import { pingColor } from '../../utils/icons.util'
import { ServerAvatar } from './server-avatar.component'

interface Props {
	servers: Server[]
	selectedKey?: string
	addedKeys: Set<string>
	onSelect: (key: string) => void
}

export function ServerListComponent({
	servers,
	selectedKey,
	addedKeys,
	onSelect,
}: Props) {
	const { LL } = useI18nContext()
	const list = useRef<HTMLUListElement>(null)

	// One Tab stop for the whole list; the arrows move inside it.
	const focusKey = servers.some((server) => server.key === selectedKey)
		? selectedKey
		: servers[0]?.key

	useEffect(() => {
		list.current
			?.querySelector('[aria-current="true"]')
			?.scrollIntoView({ block: 'nearest' })
	}, [selectedKey, servers])

	function handleKeyDown(e: KeyboardEvent) {
		const current = servers.findIndex((server) => server.key === selectedKey)

		const targets: Record<string, number> = {
			ArrowDown: Math.min(current + 1, servers.length - 1),
			ArrowUp: Math.max(current - 1, 0),
			Home: 0,
			End: servers.length - 1,
		}

		const next = targets[e.key]

		if (next === undefined || !servers[next]) return

		e.preventDefault()
		onSelect(servers[next].key)
		list.current?.querySelectorAll('button')[next]?.focus()
	}

	return (
		<ul
			ref={list}
			onKeyDown={handleKeyDown}
			className="card-surface min-h-0 overflow-y-auto"
		>
			{servers.map((server) => (
				<li key={server.key} className="border-b border-line last:border-b-0">
					<button
						type="button"
						tabIndex={server.key === focusKey ? 0 : -1}
						aria-current={server.key === selectedKey ? 'true' : undefined}
						onClick={() => onSelect(server.key)}
						className={cn(
							'flex h-11 w-full items-center gap-2.5 px-3 text-start transition-colors focus-visible:-outline-offset-2',
							server.key === selectedKey
								? 'bg-primary/12'
								: 'hover:bg-base-200'
						)}
					>
						<ServerAvatar
							avatar={server.avatar}
							className="h-7 w-7 rounded-lg"
						/>

						<span
							dir="auto"
							title={server.name}
							className="min-w-0 flex-1 truncate text-[13px] font-semibold [[dir=rtl]_&]:text-right"
						>
							{server.name}
						</span>

						<span
							dir="ltr"
							className={cn('text-xs tabular-nums', pingColor(server.ping))}
						>
							{server.ping === -1
								? LL.common.notAvailable()
								: `${server.ping} ms`}
						</span>

						<span className="w-4 shrink-0 text-success">
							{addedKeys.has(server.key) && <TbCheck size={16} />}
						</span>
					</button>
				</li>
			))}
		</ul>
	)
}
