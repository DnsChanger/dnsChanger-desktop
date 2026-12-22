import { useState, useEffect, type JSX } from 'react'

import { Toaster } from 'react-hot-toast'
import type { IconType } from 'react-icons'
import { TbCompass, TbSettings, TbSmartHome, TbTool } from 'react-icons/tb'
import { ToolsPage } from './pages/tools/tools.page'
import TypesafeI18n, { useI18nContext } from '../i18n/i18n-react'
import { loadLocaleAsync } from '../i18n/i18n-util.async'
import type { SettingInStore, Settings } from '../shared/interfaces/settings.interface'
import { PageWrapper } from './Wrappers/pages.wrapper'
import { ExplorePage } from './pages/explore.page'
import { HomePage } from './pages/home.page'
import { SettingPage } from './pages/setting.page'

import { cn } from './utils/cn'
import { getThemeSystem, themeChanger } from './utils/theme.util'
import { defaultSetting } from '../shared/constants/default-setting.contant'
export let settingStore: SettingInStore =
	(window.storePreload && typeof window.storePreload.get === 'function'
		? window.storePreload.get('settings')
		: null) || defaultSetting
import ReactGA from 'react-ga4'
import { NavbarComponent } from './component/head/navbar.component'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'

interface Page {
	key: string
	element: JSX.Element
	icon: IconType
	name: 'home' | 'explore' | 'tools' | 'settings'
}

const pages: Page[] = [
	{ key: '/', element: <HomePage />, icon: TbSmartHome, name: 'home' },
	{
		key: '/explore',
		element: <ExplorePage />,
		icon: TbCompass,
		name: 'explore',
	},
	{ key: '/tools', element: <ToolsPage />, icon: TbTool, name: 'tools' },
	{ key: '/setting', element: <SettingPage />, icon: TbSettings, name: 'settings' },
]
const queryClient = new QueryClient()
export function App() {
	const [wasLoaded, setWasLoaded] = useState(false)

	const [currentPage, setCurrentPage] = useState<Page>(pages[0])
	const [currentPath, setCurrentPath] = useState<string>('/')

	useEffect(() => {
		let page = pages.find((p) => p.key === currentPath)
		if (!page) page = pages[0]

		setCurrentPage(page)
	}, [currentPath])

	useEffect(() => {
		try {
			ReactGA.initialize('G-XJBQXCR24P')
		} catch (e) {
			console.error('Failed to initialize GA', e)
		}

		async function getSetting() {
			try {
				if (window.ipc && typeof window.ipc.getSettings === 'function') {
					const res = (await window.ipc.getSettings()) as Settings
					if (res) settingStore = res
				}
			} catch (e) {
				console.error('Failed to get settings:', e)
			}
		}

		getSetting()
			.then(() => {
				const lng = settingStore?.lng || 'eng'
				return loadLocaleAsync(lng)
			})
			.catch((e) => {
				console.error('Failed to load locale:', e)
			})
			.finally(() => {
				setWasLoaded(true)
			})

		let theme = localStorage.getItem('theme') || 'dark'
		if (theme === 'system') theme = getThemeSystem()

		const colorScheme = window.matchMedia('(prefers-color-scheme: dark)')
		const onColorSchemeChange = ({ matches }: MediaQueryListEvent) => {
			if (theme === 'system') {
				if (matches) {
					themeChanger('dark')
				} else {
					themeChanger('light')
				}
			}
		}
		try {
			colorScheme.addEventListener('change', onColorSchemeChange)
		} catch (e) {}

		themeChanger(theme as any)
		return () => {
			try {
				colorScheme.removeEventListener('change', onColorSchemeChange)
			} catch (e) {}
		}
	}, [])

	if (!wasLoaded) return null

	return (
		<div className="flex h-screen flex-col bg-base-300 text-base-content">
			<TypesafeI18n locale={settingStore.lng}>
				<NavbarComponent />
				<QueryClientProvider client={queryClient}>
					<PageWrapper>{currentPage.element}</PageWrapper>
				</QueryClientProvider>
				<BottomNavigation currentPath={currentPath} onNavigate={setCurrentPath} />
				<Toaster
					toastOptions={{
						className:
							'card-surface! bg-base-100! text-base-content! text-sm! shadow-none!',
						success: {
							iconTheme: {
								primary: 'var(--color-success)',
								secondary: 'var(--color-success-content)',
							},
						},
						error: {
							iconTheme: {
								primary: 'var(--color-error)',
								secondary: 'var(--color-error-content)',
							},
						},
					}}
				/>
			</TypesafeI18n>
		</div>
	)
}

interface BottomNavigationProps {
	currentPath: string
	onNavigate: (path: string) => void
}

function BottomNavigation({ currentPath, onNavigate }: BottomNavigationProps) {
	const { LL, locale } = useI18nContext()

	return (
		<nav
			className="grid h-16 shrink-0 grid-cols-4 items-center bg-base-100 px-4"
			dir={locale === 'fa' ? 'rtl' : 'ltr'}
		>
			{pages.map((page) => {
				const isActive = currentPath === page.key
				const Icon = page.icon

				return (
					<button
						key={page.key}
						type="button"
						aria-current={isActive ? 'page' : undefined}
						onClick={() => onNavigate(page.key)}
						className={cn(
							'mx-auto flex h-10 items-center gap-2 rounded-field px-4 text-sm font-medium transition-colors duration-150',
							isActive
								? 'bg-primary/12 text-primary-text'
								: 'text-muted hover:bg-base-200 hover:text-base-content'
						)}
					>
						<Icon size={20} />
						{LL.nav[page.name]()}
					</button>
				)
			})}
		</nav>
	)
}
