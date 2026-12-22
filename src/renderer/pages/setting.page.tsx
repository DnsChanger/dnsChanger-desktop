import type React from 'react'
import { useEffect, useState } from 'react'
import { useI18nContext } from '../../i18n/i18n-react'
import { getThemeSystem, themeChanger } from '../utils/theme.util'
import type { SettingInStore } from '../../shared/interfaces/settings.interface'
import { ToggleSwitch } from '../component/toggle/toggle-switch.component'
import { TabNavigation } from '../component/tab/tab-navigation'
import { Button } from '../component/button/button'
import {
	TbCode,
	TbDeviceDesktop,
	TbFileText,
	TbMoon,
	TbNetwork,
	TbPalette,
	TbSettings,
	TbSun,
	TbTerminal2,
} from 'react-icons/tb'

interface NetworkInterfaceItem {
	name: string
	type: string
	ip_address?: string
}

export function SettingPage() {
	const { LL } = useI18nContext()
	const [settingState, setSettingState] = useState<SettingInStore>(
		window.storePreload.get('settings')
	)
	const [interfaces, setInterfaces] = useState<NetworkInterfaceItem[]>([])

	useEffect(() => {
		window.os
			.getInterfaces()
			.then((list: NetworkInterfaceItem[]) => {
				if (Array.isArray(list)) {
					setInterfaces(list)
				}
			})
			.catch(() => {})
	}, [])

	function toggleStartUp() {
		window.ipc.toggleStartUP().then((res: boolean) => {
			setSettingState((prevState: SettingInStore) => ({
				...prevState,
				startUp: res !== undefined ? res : !prevState.startUp,
			}))
		})
	}

	function toggleAutoUpdate() {
		setSettingState((prevState: SettingInStore) => ({
			...prevState,
			autoUpdate: !prevState.autoUpdate,
		}))
	}

	function toggleMinimize_tray() {
		setSettingState((prevState: SettingInStore) => ({
			...prevState,
			minimize_tray: !prevState.minimize_tray,
		}))
	}

	function toggleUseAnalytic() {
		setSettingState((prevState: SettingInStore) => ({
			...prevState,
			use_analytic: !prevState.use_analytic,
		}))
	}

	function handleNetworkInterfaceChange(e: React.ChangeEvent<HTMLSelectElement>) {
		const val = e.target.value
		setSettingState((prevState: SettingInStore) => ({
			...prevState,
			network_interface: val,
		}))
	}

	useEffect(() => {
		window.ipc.saveSettings(settingState).catch(() => {})
	}, [settingState])

	return (
		<div className="h-full overflow-y-auto px-8 pt-1 pb-4">
			<div className="grid min-h-full grid-cols-[1.15fr_1fr] gap-3">
				<Section title={LL.preferences.general()} icon={<TbSettings size={16} />}>
					<div className="flex flex-1 flex-col divide-y divide-line">
						<SettingsSwitch
							checked={settingState.startUp}
							onChange={toggleStartUp}
							title={LL.preferences.startUp()}
							description={LL.pages.settings.autoRunningTitle()}
						/>
						<SettingsSwitch
							checked={settingState.autoUpdate}
							onChange={toggleAutoUpdate}
							title={LL.preferences.autoUpdate()}
							description={LL.preferences.autoUpdateHint()}
						/>
						<SettingsSwitch
							checked={settingState.minimize_tray}
							onChange={toggleMinimize_tray}
							title={LL.preferences.tray()}
							description={LL.preferences.trayHint()}
						/>
						<SettingsSwitch
							checked={settingState.use_analytic ?? true}
							onChange={toggleUseAnalytic}
							title={LL.preferences.analytics()}
							description={LL.preferences.analyticsHint()}
						/>
					</div>
				</Section>

				<div className="flex min-w-0 flex-col gap-3">
					<Section
						title={LL.preferences.appearance()}
						icon={<TbPalette size={16} />}
					>
						<ThemeChanger />
					</Section>

					<Section
						title={LL.preferences.network()}
						icon={<TbNetwork size={16} />}
					>
						<label className="flex flex-col gap-2 text-xs text-muted">
							{LL.preferences.adapter()}
							<select
								value={settingState.network_interface || 'Auto'}
								onChange={handleNetworkInterfaceChange}
								className="select field h-9 w-full cursor-pointer text-[13px] text-base-content"
							>
								<option value="Auto">
									{LL.preferences.autoAdapter()}
								</option>
								{interfaces.map((inter) => (
									<option key={inter.name} value={inter.name}>
										{inter.name} {inter.type ? `(${inter.type})` : ''}
									</option>
								))}
							</select>
						</label>
					</Section>

					<Section
						title={LL.preferences.diagnostics()}
						icon={<TbTerminal2 size={16} />}
					>
						<div className="grid grid-cols-2 gap-2">
							<Button size="sm" onClick={() => window.ipc.openLogFile()}>
								<TbFileText size={16} />
								{LL.preferences.openLog()}
							</Button>
							<Button size="sm" onClick={() => window.ipc.openDevTools()}>
								<TbCode size={16} />
								{LL.preferences.devTools()}
							</Button>
						</div>
					</Section>

					<p className="mt-auto px-1 text-xs text-muted">
						DNS Changer · {LL.version()} {import.meta.env.PACKAGE_VERSION}
					</p>
				</div>
			</div>
		</div>
	)
}

interface SectionProps {
	title: string
	icon: React.ReactNode
	children: React.ReactNode
}

function Section({ title, icon, children }: SectionProps) {
	return (
		<section className="card-surface flex min-w-0 flex-col px-4 py-3">
			<h2 className="mb-2 flex items-center gap-2 text-sm font-semibold">
				<span className="text-primary">{icon}</span>
				{title}
			</h2>
			{children}
		</section>
	)
}

interface SettingsSwitchProps {
	checked: boolean
	onChange: () => void
	title: string
	description: string
}

/** The whole row switches it; the switch itself is what the keyboard reaches. */
function SettingsSwitch({ checked, onChange, title, description }: SettingsSwitchProps) {
	return (
		<div
			className="flex flex-1 cursor-pointer items-center justify-between gap-4 py-2 last:pb-0"
			onClick={onChange}
		>
			<div className="min-w-0">
				<p className="text-[13px] font-medium">{title}</p>
				<p className="mt-0.5 text-xs text-muted">{description}</p>
			</div>
			<div onClick={(e) => e.stopPropagation()} className="flex">
				<ToggleSwitch enabled={checked} label={title} onToggle={onChange} />
			</div>
		</div>
	)
}

type Theme = 'system' | 'dark' | 'light'

function ThemeChanger() {
	const [currentTheme, setCurrentTheme] = useState<Theme>(
		(localStorage.getItem('theme') as Theme) || getThemeSystem()
	)
	const { LL } = useI18nContext()

	useEffect(() => {
		themeChanger(currentTheme)
		localStorage.setItem('theme', currentTheme)
	}, [currentTheme])

	return (
		<TabNavigation<Theme>
			tabs={[
				{
					id: 'system',
					label: LL.common.system(),
					icon: <TbDeviceDesktop size={16} />,
				},
				{ id: 'dark', label: LL.themeChanger.dark(), icon: <TbMoon size={16} /> },
				{
					id: 'light',
					label: LL.themeChanger.light(),
					icon: <TbSun size={16} />,
				},
			]}
			activeTab={currentTheme}
			onTabClick={setCurrentTheme}
		/>
	)
}
