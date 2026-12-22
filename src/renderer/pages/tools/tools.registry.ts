import type { IconType } from 'react-icons'
import { TbArrowsExchange, TbPower, TbWorld } from 'react-icons/tb'
import { MyIpTool } from './my-ip.tool'
import { ShutdownTool } from './shutdown.tool'
import { NetworkSwitchTool } from './network-switch.tool'

export type SupportedPlatform = NodeJS.Platform | 'win32' | 'linux' | 'darwin'

export interface ToolDefinition {
	key: string
	/** For analytics. The screen shows `titleKey`. */
	name: string
	titleKey: 'networkSwitch' | 'myIp' | 'shutdown'
	icon: IconType
	platforms: SupportedPlatform[]
	component: () => React.JSX.Element
}

export const tools: ToolDefinition[] = [
	{
		key: 'network-switch',
		name: 'LAN / Wi-Fi Switcher',
		titleKey: 'networkSwitch',
		icon: TbArrowsExchange,
		platforms: ['win32'],
		component: NetworkSwitchTool,
	},
	{
		key: 'my-ip',
		name: 'My IP',
		titleKey: 'myIp',
		icon: TbWorld,
		platforms: ['win32', 'linux', 'darwin'],
		component: MyIpTool,
	},
	{
		key: 'shutdown',
		name: 'Shutdown',
		titleKey: 'shutdown',
		icon: TbPower,
		platforms: ['win32', 'linux', 'darwin'],
		component: ShutdownTool,
	},
]
