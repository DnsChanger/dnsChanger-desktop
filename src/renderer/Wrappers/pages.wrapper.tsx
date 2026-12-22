import React, { type JSX, useState } from 'react'

import { useI18nContext } from '../../i18n/i18n-react'

interface Props {
	children: JSX.Element
}

export function PageWrapper(prop: Props) {
	const [currentPage] = useState('/')
	const { locale } = useI18nContext()
	return (
		<div className="min-h-0 flex-1" dir={locale === 'fa' ? 'rtl' : 'ltr'}>
			{React.cloneElement(prop.children, { currentPage })}
		</div>
	)
}
