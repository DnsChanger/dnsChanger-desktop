import type React from 'react'
import { useEffect, useState } from 'react'
import type { Locales } from '../../i18n/i18n-types'
import { useI18nContext } from '../../i18n/i18n-react'
import { loadLocaleAsync } from '../../i18n/i18n-util.async'
import { getThemeSystem, themeChanger } from '../utils/theme.util'
import type { SettingInStore } from '../../shared/interfaces/settings.interface'
import { ToggleSwitch } from '../component/toggle/toggle-switch.component'
import { TabNavigation } from '../component/tab/tab-navigation'
import { Button } from '../component/button/button'
import { cn } from '../utils/cn'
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

/** Each language names itself, so it can be found from any of them. */
const LANGUAGES: { id: Locales; name: string }[] = [
	{ id: 'eng', name: 'English' },
	{ id: 'fa', name: 'فارسی' },
	{ id: 'ru', name: 'Русский' },
]

type Category = 'general' | 'appearance' | 'network' | 'diagnostics'

interface NetworkInterfaceItem {
	name: string
	type: string
	ip_address?: string
}

export function SettingPage() {
	const { LL, setLocale } = useI18nContext()
	const [category, setCategory] = useState<Category>('general')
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

	async function handleLanguageChange(e: React.ChangeEvent<HTMLSelectElement>) {
		const lng = e.target.value as Locales

		await loadLocaleAsync(lng)
		setLocale(lng)
		setSettingState((prevState: SettingInStore) => ({ ...prevState, lng }))
	}

	useEffect(() => {
		window.ipc.saveSettings(settingState).catch(() => {})
	}, [settingState])

	// A new setting goes into one of these; a new group is one more line here.
	const categories: { id: Category; title: string; icon: React.ReactNode }[] = [
		{
			id: 'general',
			title: LL.preferences.general(),
			icon: <TbSettings size={18} />,
		},
		{
			id: 'appearance',
			title: LL.preferences.appearance(),
			icon: <TbPalette size={18} />,
		},
		{ id: 'network', title: LL.preferences.network(), icon: <TbNetwork size={18} /> },
		{
			id: 'diagnostics',
			title: LL.preferences.diagnostics(),
			icon: <TbTerminal2 size={18} />,
		},
	]

	const current = categories.find((item) => item.id === category) ?? categories[0]

	return (
		<div className="flex h-full gap-3 px-8 pt-1 pb-4">
			<aside className="flex w-44 shrink-0 flex-col gap-1">
				{categories.map((item) => (
					<button
						key={item.id}
						type="button"
						aria-current={item.id === category ? 'page' : undefined}
						onClick={() => setCategory(item.id)}
						className={cn(
							'flex h-10 items-center gap-2.5 rounded-field px-3 text-start text-[13px] font-medium transition-colors duration-150',
							item.id === category
								? 'bg-primary/12 text-primary-text'
								: 'text-muted hover:bg-base-100 hover:text-base-content'
						)}
					>
						{item.icon}
						{item.title}
					</button>
				))}

				<p className="mt-auto px-3 text-xs text-muted">
					{LL.version()} {import.meta.env.PACKAGE_VERSION}
				</p>
			</aside>

			<Section key={current.id} title={current.title}>
				{category === 'general' && (
					<div className="flex flex-col divide-y divide-line">
						<SettingsRow title={LL.preferences.language()}>
							<select
								aria-label={LL.preferences.language()}
								value={settingState.lng}
								onChange={handleLanguageChange}
								className="select field h-9 w-40 shrink-0 cursor-pointer text-[13px]"
							>
								{LANGUAGES.map((language) => (
									<option key={language.id} value={language.id}>
										{language.name}
									</option>
								))}
							</select>
						</SettingsRow>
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
				)}

				{category === 'appearance' && <ThemeChanger />}

				{category === 'network' && (
					<label className="flex flex-col gap-2 text-xs text-muted">
						{LL.preferences.adapter()}
						<select
							value={settingState.network_interface || 'Auto'}
							onChange={handleNetworkInterfaceChange}
							className="select field h-9 w-full cursor-pointer text-[13px] text-base-content"
						>
							<option value="Auto">{LL.preferences.autoAdapter()}</option>
							{interfaces.map((inter) => (
								<option key={inter.name} value={inter.name}>
									{inter.name} {inter.type ? `(${inter.type})` : ''}
								</option>
							))}
						</select>
					</label>
				)}

				{category === 'diagnostics' && (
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
				)}
			</Section>
		</div>
	)
}

interface SectionProps {
	title: string
	children: React.ReactNode
}

/** Scrolls on its own, so a group can hold any number of settings. */
function Section({ title, children }: SectionProps) {
	return (
		<section className="card-surface flex min-w-0 flex-1 flex-col overflow-y-auto px-4 py-3">
			<h2 className="mb-2 text-sm font-semibold">{title}</h2>
			{children}
		</section>
	)
}

interface SettingsRowProps {
	title: string
	description?: string
	onClick?: () => void
	children: React.ReactNode
}

function SettingsRow({ title, description, onClick, children }: SettingsRowProps) {
	return (
		<div
			className={cn(
				'flex shrink-0 items-center justify-between gap-4 py-2.5',
				onClick && 'cursor-pointer'
			)}
			onClick={onClick}
		>
			<div className="min-w-0">
				<p className="text-[13px] font-medium">{title}</p>
				{description && (
					<p className="mt-0.5 text-xs text-muted">{description}</p>
				)}
			</div>
			{children}
		</div>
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
		<SettingsRow title={title} description={description} onClick={onChange}>
			<div onClick={(e) => e.stopPropagation()} className="flex">
				<ToggleSwitch enabled={checked} label={title} onToggle={onChange} />
			</div>
		</SettingsRow>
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
