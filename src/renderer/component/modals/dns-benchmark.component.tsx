import { useContext, useMemo, useState } from 'react'
import { TbPlayerPlay, TbStarFilled } from 'react-icons/tb'

import { useI18nContext } from '../../../i18n/i18n-react'

import type { setState } from '../../interfaces/react.interface'
import type { Server } from '../../../shared/interfaces/server.interface'
import type { DnsBenchmarkResult } from '../../../shared/interfaces/dns-benchmark.interface'
import {
	CUSTOM_BENCHMARK_TARGET_KEY,
	benchmarkTargets,
} from '../../../shared/constants/benchmark-targets.constant'

import { cn } from '../../utils/cn'
import { getPingIcon } from '../../utils/icons.util'
import { appNotif } from '../../notifications/appNotif'
import { serversContext } from '../../context/servers.context'

import Modal from './modal'
import { Button } from '../button/button'
import { TextInput } from '../input/text-input'

interface Props {
	isOpen: boolean
	setIsOpen: setState<boolean>
	servers: Server[]
}

export function DnsBenchmarkModalComponent(props: Props) {
	const { LL } = useI18nContext()

	const statusLabels: Record<DnsBenchmarkResult['status'], string> = {
		ok: LL.modals.reachable(),
		blocked: LL.modals.blocked(),
		error: LL.modals.error(),
		failed: LL.modals.failed(),
	}

	const { setSelected } = useContext(serversContext)
	const [targetKey, setTargetKey] = useState<string>(benchmarkTargets[0].key)
	const [customUrl, setCustomUrl] = useState<string>('')
	const [isTesting, setIsTesting] = useState<boolean>(false)
	const [results, setResults] = useState<DnsBenchmarkResult[] | null>(null)

	const selectedTarget = useMemo(
		() => benchmarkTargets.find((target) => target.key === targetKey),
		[targetKey]
	)

	const isCustomTarget = targetKey === CUSTOM_BENCHMARK_TARGET_KEY
	const targetUrl = isCustomTarget ? customUrl.trim() : selectedTarget?.url || ''

	const sortedResults = useMemo(() => {
		if (!results) return null
		return [...results].sort((a, b) => {
			if (a.status === 'ok' && b.status !== 'ok') return -1
			if (a.status !== 'ok' && b.status === 'ok') return 1
			if (a.ping === -1) return 1
			if (b.ping === -1) return -1
			return a.ping - b.ping
		})
	}, [results])

	const bestServerResult = useMemo(() => {
		if (!sortedResults || sortedResults.length === 0) return null
		const top = sortedResults[0]
		return top.status === 'ok' && top.ping > 0 ? top : null
	}, [sortedResults])

	function handleClose() {
		if (isTesting) return
		props.setIsOpen(false)
	}

	async function startTest() {
		if (!props.servers.length) {
			appNotif('Error', 'No DNS servers to test', 'ERROR')
			return
		}

		if (!targetUrl) {
			appNotif('Error', 'Please enter a target website', 'ERROR')
			return
		}

		setIsTesting(true)
		setResults(null)

		try {
			const response = await window.ipc.benchmarkDns(targetUrl, props.servers)

			if (response.success) {
				setResults(response.results)
			} else {
				appNotif('Error', response.message || 'Test failed', 'ERROR')
			}
		} catch {
			appNotif('Error', 'Unknown error while testing DNS servers', 'ERROR')
		} finally {
			setIsTesting(false)
		}
	}

	function selectServer(result: DnsBenchmarkResult) {
		const server = props.servers.find((item) => item.key === result.key)
		if (!server) return

		if (setSelected) {
			setSelected(server as any)
		}

		appNotif('Selected', `${server.name} selected`, 'SUCCESS')
		props.setIsOpen(false)
	}

	if (!props.isOpen) return null

	return (
		<Modal
			isOpen={props.isOpen}
			onClose={handleClose}
			title={LL.home.findBest()}
			size="lg"
		>
			<div className="flex flex-col gap-3">
				<p className="text-xs text-muted">
					{LL.modals.benchmarkIntro({ count: props.servers.length })}
				</p>

				<div className="flex items-end gap-2">
					<label className="flex min-w-0 flex-1 flex-col gap-1.5 text-xs font-medium text-muted">
						{LL.modals.benchmarkTarget()}
						<select
							value={targetKey}
							disabled={isTesting}
							onChange={(e) => setTargetKey(e.target.value)}
							className="select field w-full cursor-pointer text-sm text-base-content"
						>
							<option value={CUSTOM_BENCHMARK_TARGET_KEY}>
								{LL.modals.customUrl()}
							</option>
							{benchmarkTargets.map((target) => (
								<option key={target.key} value={target.key}>
									{target.label}
								</option>
							))}
						</select>
					</label>

					<Button
						size="md"
						isPrimary
						loading={isTesting}
						disabled={isTesting}
						onClick={startTest}
						className="min-w-32"
					>
						<TbPlayerPlay size={16} />
						{LL.modals.runTest()}
					</Button>
				</div>

				{isCustomTarget && (
					<TextInput
						value={customUrl}
						onChange={setCustomUrl}
						placeholder="https://example.com"
						direction="ltr"
						disabled={isTesting}
					/>
				)}

				{isTesting && (
					<div className="flex flex-col gap-2">
						{[0, 1, 2, 3].map((index) => (
							<div key={index} className="skeleton h-12 bg-base-200" />
						))}
					</div>
				)}

				{!isTesting && sortedResults?.length === 0 && (
					<div className="rounded-field bg-base-200 py-8 text-center text-xs text-muted">
						{LL.modals.noResults()}
					</div>
				)}

				{!isTesting && !!sortedResults?.length && (
					<ul className="divide-y divide-line rounded-field border border-line">
						{sortedResults.map((result) => {
							const isBest = bestServerResult?.key === result.key

							return (
								<li
									key={result.key}
									className="flex h-13 items-center gap-3 px-3"
								>
									<div className="min-w-0 flex-1">
										<div className="flex items-center gap-2 text-sm font-medium">
											<span className="truncate">
												{result.name}
											</span>
											{isBest && (
												<span className="flex shrink-0 items-center gap-1 text-xs text-primary-text">
													<TbStarFilled size={12} />
													{LL.modals.best()}
												</span>
											)}
										</div>
										<span
											className={cn(
												'text-xs',
												statusColors[result.status]
											)}
										>
											{statusLabels[result.status]}
										</span>
									</div>

									<div className="flex items-center gap-1.5 text-xs text-muted">
										{getPingIcon(result.ping)}
										<span dir="ltr" className="tabular-nums">
											{result.ping === -1
												? LL.common.notAvailable()
												: `${result.ping} ms`}
										</span>
									</div>

									<div className="flex w-18 justify-end">
										{result.status === 'ok' && (
											<Button
												size="xs"
												className="h-7 px-3"
												isPrimary={isBest}
												onClick={() => selectServer(result)}
											>
												{LL.common.select()}
											</Button>
										)}
									</div>
								</li>
							)
						})}
					</ul>
				)}
			</div>
		</Modal>
	)
}

const statusColors: Record<DnsBenchmarkResult['status'], string> = {
	ok: 'text-success',
	blocked: 'text-error',
	error: 'text-error',
	failed: 'text-muted',
}
