import React, { Component, type ReactNode } from 'react'
import {
	TbAlertTriangle,
	TbRefresh,
	TbFileText,
	TbBrandGithub,
	TbTerminal2,
} from 'react-icons/tb'
import { IoClose } from 'react-icons/io5'
import { VscChromeMinimize } from 'react-icons/vsc'

interface ErrorBoundaryProps {
	children: ReactNode
}

interface ErrorBoundaryState {
	hasError: boolean
}

export class ErrorBoundary extends Component<ErrorBoundaryProps, ErrorBoundaryState> {
	constructor(props: ErrorBoundaryProps) {
		super(props)
		this.state = { hasError: false }
	}

	static getDerivedStateFromError() {
		return { hasError: true }
	}

	componentDidCatch(error: Error, errorInfo: React.ErrorInfo) {
		console.error('Uncaught error in React render:', error, errorInfo)
	}

	render() {
		if (!this.state.hasError) return this.props.children

		return (
			<div className="flex h-screen flex-col bg-base-300 text-base-content">
				<div className="navbar min-h-16 shrink-0 ps-8 pe-3">
					<span className="mt-1 flex-1 font-brand text-2xl text-muted">
						DNS Changer
					</span>
					<button
						className="icon-btn h-8! w-8!"
						aria-label="Minimize"
						onClick={() => window.ipc?.minimize?.()}
					>
						<VscChromeMinimize size={16} />
					</button>
					<button
						className="icon-btn h-8! w-8! hover:bg-error! hover:text-error-content!"
						aria-label="Close"
						onClick={() => window.ipc?.close?.()}
					>
						<IoClose size={18} />
					</button>
				</div>

				<div className="flex flex-1 items-center justify-center px-6 pb-16">
					<div className="card-surface flex w-full max-w-sm flex-col items-center p-6 text-center">
						<TbAlertTriangle size={32} className="mb-3 text-error" />

						<h2 className="mb-1 text-base font-semibold">
							Something went wrong
						</h2>
						<p className="mb-5 text-xs leading-relaxed text-muted">
							An unexpected error occurred. You can reload the app or open
							the log file to see details.
						</p>

						<div className="grid w-full grid-cols-2 gap-2">
							<button
								className="btn btn-primary btn-sm col-span-2"
								onClick={() => window.location.reload()}
							>
								<TbRefresh size={16} />
								Reload App
							</button>
							<button
								className="btn btn-sm"
								onClick={() => window.ipc?.openLogFile?.()}
							>
								<TbFileText size={16} />
								Open Log
							</button>
							<button
								className="btn btn-sm"
								onClick={() => window.ipc?.openDevTools?.()}
							>
								<TbTerminal2 size={16} />
								Dev Tools
							</button>
							<button
								className="btn btn-sm col-span-2"
								onClick={() =>
									window.ipc?.openBrowser?.(
										'https://github.com/DnsChanger/dnsChanger-desktop'
									)
								}
							>
								<TbBrandGithub size={16} />
								GitHub
							</button>
						</div>
					</div>
				</div>
			</div>
		)
	}
}
