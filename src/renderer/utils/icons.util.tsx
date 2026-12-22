import type { JSX } from 'react'
import {
	MdOutlineSignalCellularAlt,
	MdOutlineSignalCellularAlt1Bar,
	MdOutlineSignalCellularAlt2Bar,
} from 'react-icons/md'

/** Same limits as the icon below. */
export function pingColor(ping: number): string {
	if (ping !== -1 && ping <= 100) return 'text-success'
	if (ping !== -1 && ping <= 180) return 'text-warning'

	return 'text-error'
}

export function getPingIcon(ping: number): JSX.Element {
	if (ping !== -1 && ping <= 100) {
		return <MdOutlineSignalCellularAlt className="text-success" />
	}

	if (ping !== -1 && ping <= 180) {
		return <MdOutlineSignalCellularAlt2Bar className="text-warning" />
	}

	return <MdOutlineSignalCellularAlt1Bar className="text-error" />
}
