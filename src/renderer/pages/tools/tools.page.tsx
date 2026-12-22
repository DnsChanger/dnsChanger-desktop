import { useEffect, useMemo, useState } from 'react'
import ReactGA from 'react-ga4'

import { useI18nContext } from '../../../i18n/i18n-react'
import { cn } from '../../utils/cn'
import { tools, type ToolDefinition } from './tools.registry'

export function ToolsPage() {
	const { LL } = useI18nContext()
	const [selectedKey, setSelectedKey] = useState<string>()

	const availableTools = useMemo(() => {
		const platform = window.os?.os || 'win32'

		return tools.filter((tool) => tool.platforms.includes(platform as any))
	}, [])

	const activeTool =
		availableTools.find((tool) => tool.key === selectedKey) ?? availableTools[0]

	const ActiveTool = activeTool.component

	useEffect(() => {
		ReactGA.send({
			hitType: 'pageview',
			page: `/tools/${activeTool.key}`,
			title: `Tool - ${activeTool.name}`,
		})
	}, [activeTool])

	const handleSelectTool = (tool: ToolDefinition) => {
		ReactGA.event({
			category: 'Tools',
			action: 'OPEN_TOOL',
			label: tool.name,
		})
		setSelectedKey(tool.key)
	}

	return (
		<div className="tools flex h-full gap-2 px-6 pt-1 pb-3">
			<nav className="flex w-[196px] shrink-0 flex-col gap-1">
				{availableTools.map((tool) => (
					<button
						key={tool.key}
						type="button"
						aria-current={tool.key === activeTool.key ? 'page' : undefined}
						title={LL.toolbox[`${tool.titleKey}Hint`]()}
						onClick={() => handleSelectTool(tool)}
						className={cn(
							'flex min-h-10 items-center gap-2.5 rounded-xl px-3 py-1.5 text-start text-[13px] font-medium transition-colors duration-150',
							tool.key === activeTool.key
								? 'bg-primary/12 text-primary-text'
								: 'text-muted hover:bg-base-100 hover:text-base-content'
						)}
					>
						<tool.icon size={18} className="shrink-0" />
						{LL.toolbox[tool.titleKey]()}
					</button>
				))}
			</nav>

			<section
				className="flex min-h-0 min-w-0 flex-1 flex-col overflow-y-auto"
				aria-label={LL.toolbox[activeTool.titleKey]()}
			>
				<ActiveTool />
			</section>
		</div>
	)
}
