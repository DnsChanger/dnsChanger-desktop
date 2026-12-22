import axios from 'axios'
import { useEffect, useState } from 'react'
import { useI18nContext } from '../../../i18n/i18n-react'
import { UrlsConstant } from '../../../shared/constants/urls.constant'
import { Advertisement } from '../../../shared/interfaces/advertisement.interface'

export function AdvertisementCardComponent() {
	const { LL } = useI18nContext()
	const [ad, setAd] = useState<Advertisement | null>(null)
	const [loading, setLoading] = useState<boolean>(true)
	const [error, setError] = useState<boolean>(false)

	useEffect(() => {
		async function fetchAd() {
			try {
				setLoading(true)
				setError(false)
				const response = await axios.get<Advertisement>(
					`${UrlsConstant.ADS_STORE}?t=${Date.now()}`
				)
				if (!response.data || response.data.disabled) {
					setAd(null)
					setError(true)
				} else {
					setAd(response.data)
				}
			} catch (err) {
				console.error('Failed to load advertisement:', err)
				setError(true)
			} finally {
				setLoading(false)
			}
		}

		fetchAd()
	}, [])

	function handleAdClick() {
		if (ad?.url) {
			window.ipc.openBrowser(ad.url)
		} else {
			window.ipc.openBrowser('https://discord.gg/p9TZzEV39e')
		}
	}

	if (loading) {
		return (
			<div className="card-surface flex h-17.5 items-center justify-center text-xs text-muted">
				{LL.home.loadingAd()}
			</div>
		)
	}

	if (error || !ad) {
		return (
			<button
				type="button"
				className="card-surface h-17.5 w-full text-xs font-medium text-muted transition-colors hover:text-base-content"
				onClick={handleAdClick}
			>
				{LL.home.ad()}
			</button>
		)
	}

	return (
		<button
			type="button"
			className="card-surface relative h-17.5 w-full overflow-hidden"
			onClick={handleAdClick}
		>
			<img
				src={ad.banner}
				alt={ad.name}
				className="h-full w-full object-cover"
				onError={({ currentTarget }) => {
					currentTarget.onerror = null
					currentTarget.style.display = 'none'
					setError(true)
				}}
			/>
			<span className="absolute end-0 top-0 rounded-es-selector bg-base-100 px-2 py-0.5 text-[11px] font-medium text-muted">
				{LL.home.ad()}
			</span>
		</button>
	)
}
