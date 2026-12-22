import { type ReactNode, useEffect, useState } from 'react'
import { toast } from 'react-hot-toast'
import ReactGA from 'react-ga4'
import { TbAlertCircle, TbCopy, TbMapPin, TbRefresh, TbServer } from 'react-icons/tb'

import { useI18nContext } from '../../../i18n/i18n-react'
import { Button } from '../../component/button/button'

interface IpInfo {
	ip: string
	location?: {
		source?: string
		continent?: string
		continent_name?: string
		country?: string
		country_name?: string
		region?: string
		region_name?: string
		city?: string
		latitude?: number
		longitude?: number
		accuracy_radius?: number
		timezone?: {
			name?: string
		}
	}
	as?: {
		number?: number
		name?: string
	}
}

export function MyIpTool() {
	const { LL } = useI18nContext()
	const [data, setData] = useState<IpInfo | null>(null)
	const [loading, setLoading] = useState(true)
	const [error, setError] = useState<string | null>(null)

	const fetchIpInfo = async () => {
		setLoading(true)
		setError(null)
		try {
			const res = await fetch('https://ip.wtf/', {
				headers: {
					Accept: 'application/json',
				},
			})
			if (!res.ok) throw new Error(`HTTP ${res.status}`)
			const json: IpInfo = await res.json()
			setData(json)
			ReactGA.event({
				category: 'MyIpTool',
				action: 'FETCH_IP_SUCCESS',
			})
		} catch (err) {
			console.error(err)
			setError(LL.toolbox.ipFailed())
			toast.error(LL.toolbox.ipFailed())
			ReactGA.event({
				category: 'MyIpTool',
				action: 'FETCH_IP_ERROR',
			})
		} finally {
			setLoading(false)
		}
	}

	useEffect(() => {
		fetchIpInfo()
	}, [])

	const handleCopyIp = () => {
		if (data?.ip) {
			navigator.clipboard.writeText(data.ip)
			toast.success(LL.common.copied())
			ReactGA.event({
				category: 'MyIpTool',
				action: 'COPY_IP',
			})
		}
	}

	if (loading) {
		return (
			<div className="card-surface flex h-full flex-col items-center justify-center gap-2 text-xs text-muted">
				<span className="loading loading-spinner loading-sm" />
				{LL.toolbox.detectingIp()}
			</div>
		)
	}

	if (error || !data) {
		return (
			<div className="card-surface flex h-full flex-col items-center justify-center gap-3 text-sm">
				<TbAlertCircle size={24} className="text-error" />
				{error}
				<Button size="sm" onClick={fetchIpInfo}>
					{LL.common.retry()}
				</Button>
			</div>
		)
	}

	const { location } = data
	const none = LL.common.notAvailable()
	const city = [location?.city, location?.region_name].filter(Boolean).join(', ')

	const coordinates =
		location?.latitude && location?.longitude
			? `${location.latitude}, ${location.longitude}`
			: none

	return (
		<div className="flex flex-col gap-3">
			<div className="card-surface flex items-center gap-1 px-4 py-3">
				<div className="min-w-0 flex-1">
					<p className="text-xs text-muted">{LL.toolbox.publicIp()}</p>
					<p className="mt-0.5 truncate text-lg font-semibold tabular-nums">
						<bdi dir="ltr">{data.ip}</bdi>
					</p>
				</div>
				<button
					type="button"
					onClick={handleCopyIp}
					className="icon-btn"
					aria-label={LL.toolbox.copyIp()}
					title={LL.toolbox.copyIp()}
				>
					<TbCopy size={16} />
				</button>
				<button
					type="button"
					onClick={fetchIpInfo}
					className="icon-btn"
					aria-label={LL.common.refresh()}
					title={LL.common.refresh()}
				>
					<TbRefresh size={16} />
				</button>
			</div>

			<div className="grid grid-cols-2 gap-3">
				<Details
					title={LL.toolbox.location()}
					icon={<TbMapPin size={16} />}
					rows={[
						[
							LL.toolbox.country(),
							location?.country_name
								? `${location.country_name} (${location.country ?? '-'})`
								: none,
						],
						[LL.toolbox.city(), city || none],
						[LL.toolbox.continent(), location?.continent_name || none],
						[LL.toolbox.timezone(), location?.timezone?.name || none],
					]}
				/>
				<Details
					title={LL.toolbox.provider()}
					icon={<TbServer size={16} />}
					rows={[
						[
							LL.toolbox.asn(),
							data.as?.number ? `AS${data.as.number}` : none,
						],
						[LL.toolbox.isp(), data.as?.name || none],
						[LL.toolbox.coordinates(), coordinates],
						[LL.toolbox.source(), location?.source || none],
					]}
				/>
			</div>
		</div>
	)
}

interface DetailsProps {
	title: string
	icon: ReactNode
	rows: [label: string, value: string][]
}

function Details({ title, icon, rows }: DetailsProps) {
	return (
		<section className="card-surface min-w-0 p-4">
			<h3 className="mb-2 flex items-center gap-2 text-sm font-semibold">
				<span className="text-primary-text">{icon}</span>
				{title}
			</h3>
			<dl className="text-xs">
				{rows.map(([label, value]) => (
					<div key={label} className="flex justify-between gap-3 py-1.5">
						<dt className="shrink-0 text-muted">{label}</dt>
						<dd className="truncate font-medium" title={value}>
							<bdi>{value}</bdi>
						</dd>
					</div>
				))}
			</dl>
		</section>
	)
}
