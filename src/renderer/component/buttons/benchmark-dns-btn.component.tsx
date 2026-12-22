import { useState } from 'react'
import { TbGauge } from 'react-icons/tb'

import { useI18nContext } from '../../../i18n/i18n-react'
import type { Server } from '../../../shared/interfaces/server.interface'
import { DnsBenchmarkModalComponent } from '../modals/dns-benchmark.component'
import { HomeToolButton } from './home-tool-btn.component'

interface Props {
	servers: Server[]
	tooltip?: 'left' | 'bottom'
}

export function BenchmarkDnsButtonComponent({ servers, tooltip }: Props) {
	const { LL } = useI18nContext()
	const [isOpenModal, setIsOpenModal] = useState<boolean>(false)

	return (
		<div>
			<HomeToolButton
				label={LL.home.findBest()}
				onClick={() => setIsOpenModal(true)}
				tooltip={tooltip}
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
