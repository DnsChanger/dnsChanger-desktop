import { useState } from 'react'
import { TbGauge } from 'react-icons/tb'

import { useI18nContext } from '../../../i18n/i18n-react'
import type { Server } from '../../../shared/interfaces/server.interface'
import { DnsBenchmarkModalComponent } from '../modals/dns-benchmark.component'
import { HomeToolButton } from './home-tool-btn.component'

interface Props {
	servers: Server[]
}

export function BenchmarkDnsButtonComponent({ servers }: Props) {
	const { LL } = useI18nContext()
	const [isOpenModal, setIsOpenModal] = useState<boolean>(false)

	return (
		<div>
			<HomeToolButton
				label={LL.home.findBest()}
				onClick={() => setIsOpenModal(true)}
			>
				<TbGauge size={17} />
			</HomeToolButton>

			<DnsBenchmarkModalComponent
				isOpen={isOpenModal}
				setIsOpen={setIsOpenModal}
				servers={servers}
			/>
		</div>
	)
}
