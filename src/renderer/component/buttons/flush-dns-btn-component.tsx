import { useState } from 'react'
import { FaBroom } from 'react-icons/fa'

import { useI18nContext } from '../../../i18n/i18n-react'
import { appNotif } from '../../notifications/appNotif'
import { HomeToolButton } from './home-tool-btn.component'

export function FlushDNS_BtnComponent() {
	const { LL } = useI18nContext()
	const [loading, setLoading] = useState<boolean>(false)

	async function handleClick() {
		if (loading) return
		setLoading(true)
		const result = await window.ipc.flushDns()
		setLoading(false)
		if (result.success) {
			appNotif('Success', LL.dialogs.flush_successful(), 'SUCCESS')
		} else {
			appNotif('Failed', LL.dialogs.flush_failure(), 'ERROR')
		}
	}

	return (
		<HomeToolButton
			label={LL.home.flushDns()}
			onClick={handleClick}
			disabled={loading}
		>
			<FaBroom className={loading ? 'animate-pulse' : ''} size={14} />
		</HomeToolButton>
	)
}
