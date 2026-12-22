export type ConnectionState = 'off' | 'on' | 'other'

/** `other`: a DNS is active, but it is not the server picked in the list. */
export function connectionState(
	activeKey?: string,
	selectedKey?: string
): ConnectionState {
	if (!activeKey) return 'off'

	return activeKey === selectedKey ? 'on' : 'other'
}
