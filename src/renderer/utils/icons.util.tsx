import type { JSX } from 'react'
import {
	MdOutlineSignalCellularAlt,
	MdOutlineSignalCellularAlt1Bar,
	MdOutlineSignalCellularAlt2Bar,
} from 'react-icons/md'

export function getPingIcon(ping: number): JSX.Element {
	if (ping !== -1 && ping <= 100) {
		return <MdOutlineSignalCellularAlt className="text-success" />
	}

	if (ping !== -1 && ping <= 180) {
		return <MdOutlineSignalCellularAlt2Bar className="text-warning" />
	}

	return <MdOutlineSignalCellularAlt1Bar className="text-error" />
}
