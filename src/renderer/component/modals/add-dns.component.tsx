import type React from 'react'
import { Fragment, useEffect, useState } from 'react'
import { TbAlertCircle } from 'react-icons/tb'

import type { setState } from '../../interfaces/react.interface'
import { useI18nContext } from '../../../i18n/i18n-react'

import { appNotif } from '../../notifications/appNotif'
import Modal from './modal'
import { TabNavigation } from '../tab/tab-navigation'
import { TextInput } from '../input/text-input'
import { Button } from '../button/button'

interface Props {
	isOpen: boolean
	setIsOpen: setState<boolean>
	cb: (val: any) => void
}

const ipv4Pattern = /^[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}$/

export function AddDnsModalComponent(props: Props) {
	const [serverName, setServerName] = useState<string>('')
	const [validationMessage, setValidationMessage] = useState<string>('')

	const [type, setType] = useState<'ipv4' | 'default'>('ipv4')
	const { LL } = useI18nContext()

	useEffect(() => {
		if (!props.isOpen) return
		const defServer = window.storePreload.get('defaultServer')
		if (defServer && defServer.servers) {
			setDNSAddressToInput('def-serverInput-1', defServer.servers[0])
			setDNSAddressToInput('def-serverInput-2', defServer.servers[1])
		}

		// fetch from clipboard
		navigator.clipboard.readText().then(clipboardHandler)

		setValidationMessage('')
	}, [props.isOpen])

	const handleOpen = () => props.setIsOpen((cur) => !cur)

	async function addHandler() {
		try {
			let resp: any

			if (type === 'default') {
				const nameServer1Default = getNameServer('def-serverInput-1')
				if (!nameServer1Default || !ipv4Pattern.test(nameServer1Default)) {
					setValidationMessage(`Invalid DNS Address ${nameServer1Default}`)
					return
				}

				const nameServer2Default = getNameServer('def-serverInput-2')
				if (nameServer2Default && !ipv4Pattern.test(nameServer2Default)) {
					setValidationMessage(`Invalid DNS Address ${nameServer2Default}`)
					return
				}

				resp = await window.ipc.addDns({
					name: 'default',
					servers: [nameServer1Default, nameServer2Default],
				})
			} else {
				if (!serverName)
					return setValidationMessage('Server name cannot be empty')
				if (serverName === 'default')
					return appNotif('Error', 'Server name cannot be "default"', 'ERROR')

				const nameServer1 = getNameServer('serverInput-1')
				if (!nameServer1 || !ipv4Pattern.test(nameServer1)) {
					setValidationMessage(`Invalid DNS Address ${nameServer1}`)
					return
				}

				const nameServer2 = getNameServer('serverInput-2')
				console.log('nameServer2', nameServer2, ipv4Pattern.test(nameServer2))
				if (nameServer2 && !ipv4Pattern.test(nameServer2)) {
					setValidationMessage(`Invalid DNS Address ${nameServer2}`)
					return
				}

				resp = await window.ipc.addDns({
					name: serverName,
					servers: [nameServer1, nameServer2],
				})
			}

			props.setIsOpen(false)
			if (resp.success) {
				if (resp.server.name === 'default')
					appNotif(
						'Success',
						'Default DNS server has been set/updated',
						'SUCCESS'
					)
				else {
					appNotif(
						'Success',
						LL.dialogs.added_server({ serverName: serverName }),
						'SUCCESS'
					)
				}

				setServerName('')

				if (resp.server.name !== 'default') props.cb(resp.server)
			} else {
				appNotif('Error', resp.message, 'ERROR')
			}
		} catch (e) {
			console.error(e)
		}
	}

	async function onChange(e: React.ChangeEvent<HTMLInputElement>) {
		const value = e.target.value
		// validate value is a DNS Address
		if (!value) {
			//back to previous input
			const prevInput: any = e.target.previousElementSibling
			if (!prevInput) return
			if (prevInput.tagName === 'SPAN' && prevInput.previousElementSibling) {
				prevInput.previousElementSibling.focus()
				return
			}
			if (prevInput) {
				prevInput.focus()
			}
		}

		const regex = /^[0-9]{1,3}$/

		if (!regex.test(value)) {
			e.target.value = value.slice(0, -1)
			return
		}

		if (value.length === 3) {
			const nextInput: any = e.target.nextElementSibling
			if (!nextInput) return

			// ignore "." element
			if (nextInput.tagName === 'SPAN' && nextInput.nextElementSibling) {
				nextInput.nextElementSibling.focus()
				return
			}
			if (nextInput) {
				nextInput.focus()
			}
		}
	}

	function getNameServer(className: string): string | null {
		const inputs: any = document.querySelectorAll(`.${className}`)
		let server = ''
		inputs.forEach((inp: any) => {
			if (!inp.value) return
			server += inp.value
			if (inp.nextElementSibling && inp.nextElementSibling.tagName === 'SPAN') {
				server += '.'
			}
		})
		return server
	}

	function setDNSAddressToInput(className: string, server: string) {
		const inputs: any = document.querySelectorAll(`.${className}`)
		let index = 0
		const splietedServer = server.split('.')
		inputs.forEach((inp: any) => {
			if (index === 4) return
			if (!splietedServer[index]) return
			inp.value = splietedServer[index]
			index++
		})
	}

	function clipboardHandler(clipText: string | null) {
		if (!clipText) return

		if (!clipText.includes('.')) return

		let servers = clipText.split(',') as string[]
		if (servers.length === 2) {
			if (ipv4Pattern.test(servers[0]))
				setDNSAddressToInput('serverInput-1', servers[0])
			if (ipv4Pattern.test(servers[1]))
				setDNSAddressToInput('serverInput-2', servers[1])
			return
		}

		servers = clipText.split(' ')
		if (servers.length === 2) {
			if (ipv4Pattern.test(servers[0]))
				setDNSAddressToInput('serverInput-1', servers[0])

			if (ipv4Pattern.test(servers[1]))
				setDNSAddressToInput('serverInput-2', servers[1])
			return
		}

		if (ipv4Pattern.test(clipText)) setDNSAddressToInput('serverInput-1', clipText)
	}

	return (
		<Modal
			isOpen={props.isOpen}
			onClose={() => props.setIsOpen(false)}
			size="md"
			title={LL.modals.addServer()}
		>
			<div className="flex flex-col gap-4">
				<TabNavigation
					tabs={[
						{ id: 'ipv4', label: LL.modals.custom() },
						{ id: 'Default', label: LL.modals.default() },
					]}
					activeTab={type as string}
					onTabClick={(val) => setType(val as any)}
				/>

				{type === 'ipv4' ? (
					<div className="flex flex-col gap-3">
						<label className="flex flex-col gap-1.5 text-xs font-medium text-muted">
							{LL.pages.addCustomDns.NameOfServer()}
							<TextInput
								onChange={(v) => setServerName(v)}
								value={serverName}
								placeholder={LL.modals.serverNameHint()}
								className="text-base-content"
							/>
						</label>

						<AddressRow
							label={LL.modals.preferred()}
							name="serverInput-1"
							required
							onChange={onChange}
						/>
						<AddressRow
							label={LL.modals.alternate()}
							name="serverInput-2"
							onChange={onChange}
						/>

						{validationMessage && (
							<p className="flex items-center gap-1.5 text-xs text-error">
								<TbAlertCircle size={16} className="shrink-0" />
								{validationMessage}
							</p>
						)}
					</div>
				) : (
					<div className="flex flex-col gap-3">
						<p className="text-xs text-muted">{LL.modals.defaultHint()}</p>

						<AddressRow
							label={LL.modals.preferred()}
							name="def-serverInput-1"
							required
							onChange={onChange}
						/>
						<AddressRow
							label={LL.modals.alternate()}
							name="def-serverInput-2"
							onChange={onChange}
						/>
					</div>
				)}

				<div className="flex gap-2">
					<Button size="md" onClick={handleOpen}>
						{LL.common.close()}
					</Button>
					<Button size="md" isPrimary className="flex-1" onClick={addHandler}>
						{LL.buttons.add()}
					</Button>
				</div>
			</div>
		</Modal>
	)
}

interface AddressRowProps {
	label: string
	name: string
	required?: boolean
	onChange: (event: React.ChangeEvent<HTMLInputElement>) => void
}

/** Four numbers with dots between them. The dots stay `span`s: typing jumps over them. */
function AddressRow({ label, name, required, onChange }: AddressRowProps) {
	return (
		<div className="flex items-center justify-between gap-3">
			<span className="text-xs font-medium text-muted">
				{label}
				{required && <span className="ms-1 text-error">*</span>}
			</span>

			<div dir="ltr" className="flex items-center gap-1.5">
				{[0, 1, 2, 3].map((index) => (
					<Fragment key={index}>
						<input
							type="text"
							inputMode="numeric"
							aria-label={`${label} ${index + 1}`}
							className={`${name} input field h-10 w-12 p-0 text-center text-sm outline-none! transition-colors duration-150 focus:border-primary`}
							maxLength={3}
							onChange={onChange}
						/>
						{index < 3 && <span className="text-muted">.</span>}
					</Fragment>
				))}
			</div>
		</div>
	)
}
