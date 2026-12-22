/**
 * The file the 2.3.x updater reads from a GitHub release.
 * Usage: node latest-yml.mjs <installer.exe> <version> [staging percentage]
 */
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { basename, dirname, join } from 'node:path'
import { pathToFileURL } from 'node:url'

export function latestYml({ name, bytes, version, date, staging }) {
	if (/\s/.test(name)) throw new Error('GitHub turns spaces in asset names into dots')

	if (staging !== undefined && !(staging >= 1 && staging <= 100))
		throw new Error('The staging percentage is between 1 and 100')

	const sha512 = createHash('sha512').update(bytes).digest('base64')

	return [
		`version: ${version}`,
		'files:',
		`  - url: ${name}`,
		`    sha512: ${sha512}`,
		`    size: ${bytes.length}`,
		`path: ${name}`,
		`sha512: ${sha512}`,
		...(staging === undefined ? [] : [`stagingPercentage: ${staging}`]),
		`releaseDate: '${date.toISOString()}'`,
		'',
	].join('\n')
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
	const [file, version, staging] = process.argv.slice(2)

	const yml = latestYml({
		name: basename(file),
		bytes: readFileSync(file),
		version,
		date: new Date(),
		staging: staging === undefined ? undefined : Number(staging),
	})

	writeFileSync(join(dirname(file), 'latest.yml'), yml)
}
