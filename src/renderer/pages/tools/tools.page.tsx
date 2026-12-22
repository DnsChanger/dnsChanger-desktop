import { useEffect, useMemo, useState } from 'react'
import ReactGA from 'react-ga4'
import { TbArrowLeft, TbChevronRight } from 'react-icons/tb'

import { useI18nContext } from '../../../i18n/i18n-react'
import { tools, type ToolDefinition } from './tools.registry'

export function ToolsPage() {
	const { LL } = useI18nContext()
	const [activeTool, setActiveTool] = useState<ToolDefinition | null>(null)

	const currentPlatform = useMemo(() => {
		return window.os?.os || 'win32'
	}, [])

	const availableTools = useMemo(() => {
		return tools.filter((tool) => tool.platforms.includes(currentPlatform as any))
	}, [currentPlatform])

	useEffect(() => {
		if (activeTool) {
			ReactGA.send({
				hitType: 'pageview',
				page: `/tools/${activeTool.key}`,
				title: `Tool - ${activeTool.name}`,
			})
		} else {
			ReactGA.send({
				hitType: 'pageview',
				page: '/tools',
				title: 'Tools',
			})
		}
	}, [activeTool])

	const handleSelectTool = (tool: ToolDefinition) => {
		ReactGA.event({
			category: 'Tools',
			action: 'OPEN_TOOL',
			label: tool.name,
		})
		setActiveTool(tool)
	}

	if (activeTool) {
		const ActiveTool = activeTool.component

		return (
			<div className="flex h-full flex-col gap-3 px-8 pt-1 pb-4">
				<div className="flex h-8 shrink-0 items-center gap-2">
					<button
						type="button"
						onClick={() => setActiveTool(null)}
						className="icon-btn -ms-1"
						aria-label={LL.common.back()}
						title={LL.common.back()}
					>
						<TbArrowLeft size={18} className="rtl:-scale-x-100" />
					</button>
					<h2 className="text-base font-semibold">
						{LL.toolbox[activeTool.titleKey]()}
					</h2>
				</div>

				<div className="min-h-0 flex-1 overflow-y-auto">
					<ActiveTool />
				</div>
			</div>
		)
	}

	return (
		<div className="h-full overflow-y-auto px-8 pt-1 pb-4">
			<h1 className="text-base font-semibold">{LL.nav.tools()}</h1>
			<p className="mt-0.5 mb-4 text-xs text-muted">{LL.toolbox.subtitle()}</p>

			<div className="card-surface divide-y divide-line overflow-hidden">
				{availableTools.map((tool) => (
					<button
						key={tool.key}
						type="button"
						onClick={() => handleSelectTool(tool)}
						className="flex w-full items-center gap-4 px-4 py-3.5 text-start transition-colors duration-150 hover:bg-base-200"
					>
						<tool.icon size={22} className="shrink-0 text-primary-text" />

						<span className="min-w-0 flex-1">
							<span className="block text-sm font-medium">
								{LL.toolbox[tool.titleKey]()}
							</span>
							<span className="mt-0.5 block text-xs text-muted">
								{LL.toolbox[`${tool.titleKey}Hint`]()}
							</span>
						</span>

						<TbChevronRight
							size={18}
							className="shrink-0 text-muted rtl:-scale-x-100"
						/>
					</button>
				))}
			</div>
		</div>
	)
}
