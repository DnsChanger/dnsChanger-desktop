import { useState } from 'react'
import { TbSitemap } from 'react-icons/tb'

import { useI18nContext } from '../../../i18n/i18n-react'
import { NetworkOptionsModalComponent } from '../modals/network-options.component'
import { HomeToolButton } from './home-tool-btn.component'

export function InterfacesDialogButtonComponent() {
	const { LL } = useI18nContext()
	const [isOpenModal, setIsOpenModal] = useState<boolean>(false)

	function toggleOpenModal() {
		setIsOpenModal(!isOpenModal)
	}

	return (
		<div>
			<HomeToolButton label={LL.home.switchNetwork()} onClick={toggleOpenModal}>
				<TbSitemap size={17} />
			</HomeToolButton>

			<NetworkOptionsModalComponent
				isOpen={isOpenModal}
				setIsOpen={setIsOpenModal}
			/>
		</div>
	)
}
