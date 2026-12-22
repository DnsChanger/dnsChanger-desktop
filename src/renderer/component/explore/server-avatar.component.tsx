import { cn } from '../../utils/cn'

export function ServerAvatar({
	avatar,
	className,
}: {
	avatar: string
	className: string
}) {
	return (
		<img
			src={`./servers-icon/${avatar}`}
			alt=""
			className={cn('shrink-0 object-cover', className)}
			onError={({ currentTarget }) => {
				currentTarget.onerror = null
				currentTarget.src = './servers-icon/def.png'
			}}
		/>
	)
}
