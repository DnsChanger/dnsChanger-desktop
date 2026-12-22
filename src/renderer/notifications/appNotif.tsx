import toast from 'react-hot-toast'
import { TbAlertCircle, TbCircleCheck } from 'react-icons/tb'

export function appNotif(
	title: string,
	msg: string,
	type: 'SUCCESS' | 'ERROR' = 'ERROR'
) {
	return toast.custom(
		(t) => (
			<div
				className={`card-surface pointer-events-auto flex w-full max-w-sm items-start gap-3 px-4 py-3 transition-opacity duration-150 ${t.visible ? 'opacity-100' : 'opacity-0'}`}
			>
				{type === 'SUCCESS' ? (
					<TbCircleCheck size={22} className="shrink-0 text-success" />
				) : (
					<TbAlertCircle size={22} className="shrink-0 text-error" />
				)}
				<div className="min-w-0">
					<p className="text-sm font-semibold">{title}</p>
					<p className="mt-0.5 text-xs text-muted">{msg}</p>
				</div>
			</div>
		),
		{
			position: 'top-center',
			duration: 2500,
		}
	)
}
