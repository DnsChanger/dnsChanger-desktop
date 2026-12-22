import { IoClose } from 'react-icons/io5'
import { VscChromeMinimize } from 'react-icons/vsc'
import { BsDiscord, BsGiftFill, BsGithub } from 'react-icons/bs'
import Tooltip from '../tooltip/toolTip'
import { type ReactNode, useEffect, useState } from 'react'
import axios from 'axios'
import { useI18nContext } from '../../../i18n/i18n-react'
import { cn } from '../../utils/cn'
import { UrlsConstant } from '../../../shared/constants/urls.constant'

export function NavbarComponent() {
	const { LL } = useI18nContext()
	const [ad, setAd] = useState<string | null>(null)

	useEffect(() => {
		async function fetchAd() {
			try {
				const response = await axios.get(
					`${UrlsConstant.DONATE_STORE}?t=${Date.now()}`
				)
				if (!response.data) {
					setAd(null)
				} else {
					setAd(response.data.url)
				}
			} finally {
			}
		}

		fetchAd()
	}, [])

	return (
		<header className="navbar min-h-16 shrink-0 bg-base-300 ps-8 pe-3" dir="ltr">
			<h1 className="mt-1 flex-1 font-brand text-2xl text-muted">DNS Changer</h1>

			<div className="flex flex-none items-center gap-1">
				{ad && (
					<Tooltip content={LL.home.donate()}>
						<NavbarButton
							label={LL.home.donate()}
							onClick={() => window.ipc.openBrowser(ad)}
						>
							<BsGiftFill size={14} />
						</NavbarButton>
					</Tooltip>
				)}

				<NavbarButton
					label="GitHub"
					onClick={() =>
						window.ipc.openBrowser(
							'https://github.com/DnsChanger/dnsChanger-desktop'
						)
					}
				>
					<BsGithub size={14} />
				</NavbarButton>

				<NavbarButton
					label="Discord"
					onClick={() =>
						window.ipc.openBrowser('https://discord.gg/p9TZzEV39e')
					}
				>
					<BsDiscord size={15} />
				</NavbarButton>

				<span className="mx-1 h-4 w-px bg-line" />

				<NavbarButton label="Minimize" onClick={() => window.ipc.minimize()}>
					<VscChromeMinimize size={16} />
				</NavbarButton>

				<NavbarButton
					label="Close"
					className="hover:bg-error! hover:text-error-content!"
					onClick={() => window.ipc.close()}
				>
					<IoClose size={18} />
				</NavbarButton>
			</div>
		</header>
	)
}

interface NavbarButtonProps {
	label: string
	className?: string
	onClick: () => void
	children: ReactNode
}

function NavbarButton({ label, className, onClick, children }: NavbarButtonProps) {
	return (
		<button
			type="button"
			aria-label={label}
			onClick={onClick}
			className={cn('icon-btn h-8! w-8!', className)}
		>
			{children}
		</button>
	)
}
