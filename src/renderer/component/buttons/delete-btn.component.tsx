import { useContext, useState } from 'react'
import { TbTrash } from 'react-icons/tb'

import { useI18nContext } from '../../../i18n/i18n-react'
import { serversContext } from '../../context/servers.context'
import type { ServersContext } from '../../interfaces/servers-context.interface'
import { appNotif } from '../../notifications/appNotif'
import { ConfirmationModal } from '../modals/confirmation-modal'

export function DeleteButtonComponent() {
	const { LL } = useI18nContext()
	const [open, setOpen] = useState(false)
	const serversStateContext = useContext<ServersContext>(serversContext)
	const server = serversStateContext.selected
	const handleOpen = () => setOpen(!open)

	const handleDelete = async () => {
		if (!server) return
		if (server?.key === serversStateContext.currentActive?.key) {
			setOpen(false)
			appNotif('Error', 'cannot delete the active server')
			return
		}

		const response = await window.ipc.deleteDns(server)
		setOpen(false)
		appNotif('Success', `${server.name} Deleted!`, 'SUCCESS')
		serversStateContext.setSelected(null)
		serversStateContext.setServers(response.servers)
		if (serversStateContext.currentActive) {
			serversStateContext.setSelected(serversStateContext.currentActive)
		}
	}

	if (!server) return null

	return (
		<>
			<button
				type="button"
				data-action="delete"
				aria-label={LL.home.deleteServer()}
				title={LL.home.deleteServer()}
				className="icon-btn hover:text-error!"
				onClick={handleOpen}
			>
				<TbTrash size={16} />
			</button>
			<ConfirmationModal
				isOpen={open}
				onClose={handleOpen}
				onConfirm={handleDelete}
				title={LL.modals.deleteTitle({ name: server.name })}
				message={LL.modals.deleteMessage()}
				confirmText={LL.common.remove()}
			/>
		</>
	)
}
