import { useContext, useState } from 'react'
import { TbShieldPlus } from 'react-icons/tb'

import { useI18nContext } from '../../../i18n/i18n-react'
import { serversContext } from '../../context/servers.context'
import { AddDnsModalComponent } from '../modals/add-dns.component'
import { HomeToolButton } from './home-tool-btn.component'

export function AddCustomDnsButton() {
	const { LL } = useI18nContext()
	const [isOpenModal, setIsOpenModal] = useState<boolean>(false)
	const serversStateContext = useContext(serversContext)

	function toggleOpenModal() {
		setIsOpenModal(!isOpenModal)
	}

	return (
		<div>
			<HomeToolButton label={LL.home.addServer()} onClick={toggleOpenModal}>
				<TbShieldPlus size={17} />
			</HomeToolButton>

			<AddDnsModalComponent
				isOpen={isOpenModal}
				setIsOpen={setIsOpenModal}
				cb={(va) => {
					serversStateContext.servers.push(va)
					serversStateContext.setServers([...serversStateContext.servers])
				}}
			/>
		</div>
	)
}
